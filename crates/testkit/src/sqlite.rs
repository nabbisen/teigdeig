//! The SQL port on SQLite in memory.
//!
//! The database is made from the project's own migrations, with foreign
//! keys enforced as D1 enforces them. A batch is one transaction, as it is
//! on D1. An integer of more than 53 bits is refused, as it is on D1, where
//! it could not be exchanged without loss.
//!
//! This stand-in is held to the promises of the port, which the adapter to
//! D1 is held to as well: see the module `contracts`.

use std::cell::RefCell;
use std::rc::Rc;

use rusqlite::types::{Value, ValueRef};
use rusqlite::{Connection, ErrorCode, StatementStatus};
use teigdeig_app::ports::{MAX_INTEGER, Outcome, Row, SqlError, SqlExecutor, SqlValue, Statement};
use teigdeig_app::statements::Scope;
use teigdeig_port_contracts::sql::SqlText;

use crate::faults::{Decision, Faults};

/// Something that a test runs in the middle of a call.
type Hook = Box<dyn FnOnce()>;

/// The migrations of the registry, in order.
pub const REGISTRY_MIGRATIONS: &[&str] = &[
    include_str!("../../../migrations/registry/0001_registry.sql"),
    include_str!("../../../migrations/registry/0002_bounded_work.sql"),
];

/// The migrations of the tenant data, in order.
pub const TENANT_DATA_MIGRATIONS: &[&str] = &[
    include_str!("../../../migrations/tenant-data/0001_content.sql"),
    include_str!("../../../migrations/tenant-data/0002_bounded_work.sql"),
];

/// One statement that a database was asked to run: its name in the
/// catalogue and the values that were bound to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Executed {
    pub name: &'static str,
    pub values: Vec<SqlValue>,
}

/// A SQLite database in memory.
pub struct SqliteDatabase {
    connection: RefCell<Connection>,
    scope: Scope,
    faults: Rc<Faults>,
    executed: RefCell<Vec<Executed>>,
    hooks: RefCell<Vec<(String, Hook)>>,
}

/// What SQLite's refusal is for a caller. Nothing that SQLite in memory
/// says is a reason to try again, so everything that is not a constraint is
/// a statement that cannot run: a defect of the statement, of the schema or
/// of the values, and the tests should see it as that.
fn refused(error: &rusqlite::Error) -> SqlError {
    match error {
        rusqlite::Error::SqliteFailure(failure, _)
            if failure.code == ErrorCode::ConstraintViolation =>
        {
            SqlError::Constraint(error.to_string())
        }
        _ => SqlError::Broken(error.to_string()),
    }
}

fn failed(call: &str) -> SqlError {
    SqlError::Unavailable(format!("{call}: a failure that the test asked for"))
}

/// What a run answered, and the number of steps of its virtual machine that
/// SQLite reports for it.
fn execute(
    connection: &Connection,
    text: &str,
    values: &[SqlValue],
) -> Result<(Outcome, u64), rusqlite::Error> {
    let mut prepared = connection.prepare(text)?;
    // SQLite binds NULL to a parameter that got no value. A statement that
    // is given too few values would run, and mean something else.
    if prepared.parameter_count() != values.len() {
        return Err(rusqlite::Error::InvalidParameterCount(
            values.len(),
            prepared.parameter_count(),
        ));
    }
    for (index, value) in values.iter().enumerate() {
        let value = match value {
            SqlValue::Null => Value::Null,
            SqlValue::Integer(number) if number.unsigned_abs() > MAX_INTEGER.unsigned_abs() => {
                return Err(rusqlite::Error::IntegralValueOutOfRange(index, *number));
            }
            SqlValue::Integer(number) => Value::Integer(*number),
            SqlValue::Text(text) => Value::Text(text.clone()),
        };
        prepared.raw_bind_parameter(index + 1, value)?;
    }
    if prepared.column_count() == 0 {
        let changes = prepared.raw_execute()?;
        let outcome = Outcome {
            rows: Vec::new(),
            changes: u64::try_from(changes).unwrap_or(u64::MAX),
        };
        return Ok((outcome, steps(&prepared)));
    }
    let names: Vec<String> = prepared.column_names().map(str::to_owned).collect();
    let mut rows = Vec::new();
    let mut cursor = prepared.raw_query();
    while let Some(found) = cursor.next()? {
        let mut row = Row::default();
        for (index, name) in names.iter().enumerate() {
            let value = match found.get_ref(index)? {
                ValueRef::Null => SqlValue::Null,
                ValueRef::Integer(number) if number.unsigned_abs() > MAX_INTEGER.unsigned_abs() => {
                    return Err(rusqlite::Error::IntegralValueOutOfRange(index, number));
                }
                ValueRef::Integer(number) => SqlValue::Integer(number),
                ValueRef::Text(text) => SqlValue::Text(String::from_utf8_lossy(text).into_owned()),
                ValueRef::Real(_) | ValueRef::Blob(_) => {
                    return Err(rusqlite::Error::InvalidColumnType(
                        index,
                        name.clone(),
                        found.get_ref(index)?.data_type(),
                    ));
                }
            };
            row.0.insert(name.clone(), value);
        }
        rows.push(row);
    }
    drop(cursor);
    Ok((Outcome { rows, changes: 0 }, steps(&prepared)))
}

/// The steps that a statement took since it was prepared.
fn steps(prepared: &rusqlite::Statement<'_>) -> u64 {
    u64::try_from(prepared.get_status(StatementStatus::VmStep)).unwrap_or(u64::MAX)
}

impl SqliteDatabase {
    /// A new database of the given kind, with its migrations applied.
    ///
    /// # Errors
    ///
    /// Fails when a migration does not apply, which is a defect of the
    /// migration.
    pub fn new(scope: Scope, faults: Rc<Faults>) -> Result<Self, rusqlite::Error> {
        let connection = Connection::open_in_memory()?;
        connection.execute_batch("PRAGMA foreign_keys = ON;")?;
        let migrations = match scope {
            Scope::Registry => REGISTRY_MIGRATIONS,
            Scope::TenantData => TENANT_DATA_MIGRATIONS,
        };
        for migration in migrations {
            connection.execute_batch(migration)?;
        }
        Ok(Self {
            connection: RefCell::new(connection),
            scope,
            faults,
            executed: RefCell::default(),
            hooks: RefCell::default(),
        })
    }

    /// The kind of the database.
    #[must_use]
    pub const fn scope(&self) -> Scope {
        self.scope
    }

    /// Runs SQL that is not in the catalogue: for tests that look at the
    /// database from outside, or damage it on purpose.
    ///
    /// # Errors
    ///
    /// Fails when SQLite refuses the SQL.
    pub fn raw(&self, sql: &str) -> Result<(), rusqlite::Error> {
        self.connection.borrow().execute_batch(sql)
    }

    /// The single integer that a query returns, such as a count.
    ///
    /// # Errors
    ///
    /// Fails when SQLite refuses the SQL or the result is not one integer.
    pub fn number(&self, sql: &str) -> Result<i64, rusqlite::Error> {
        self.connection
            .borrow()
            .query_row(sql, [], |row| row.get(0))
    }

    /// Whether SQLite accepts a statement for this database's schema.
    ///
    /// # Errors
    ///
    /// Returns what SQLite says about a statement that it refuses.
    pub fn accepts(&self, sql: &str) -> Result<usize, rusqlite::Error> {
        self.connection
            .borrow()
            .prepare(sql)
            .map(|prepared| prepared.parameter_count())
    }

    /// The names of the tables, in the order of the alphabet.
    ///
    /// # Errors
    ///
    /// Fails when SQLite cannot read its own catalogue.
    pub fn tables(&self) -> Result<Vec<String>, rusqlite::Error> {
        let connection = self.connection.borrow();
        let mut tables = connection
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")?;
        tables.query_map([], |row| row.get(0))?.collect()
    }

    /// Every row of every table, as text, in a fixed order: for tests that
    /// compare the database before and after.
    ///
    /// # Errors
    ///
    /// Fails when SQLite cannot read its own tables.
    pub fn dump(&self) -> Result<Vec<String>, rusqlite::Error> {
        let names = self.tables()?;
        let connection = self.connection.borrow();
        let mut lines = Vec::new();
        for name in names {
            let mut select =
                connection.prepare(&format!("SELECT * FROM \"{name}\" ORDER BY 1, 2, 3"))?;
            let columns = select.column_count();
            let mut rows = select.raw_query();
            while let Some(row) = rows.next()? {
                let mut line = name.clone();
                for index in 0..columns {
                    let text = match row.get_ref(index)? {
                        ValueRef::Null => "NULL".to_owned(),
                        ValueRef::Integer(number) => number.to_string(),
                        ValueRef::Real(number) => number.to_string(),
                        ValueRef::Text(text) | ValueRef::Blob(text) => {
                            String::from_utf8_lossy(text).into_owned()
                        }
                    };
                    line.push_str(" | ");
                    line.push_str(&text);
                }
                lines.push(line);
            }
        }
        Ok(lines)
    }

    /// The statements that were run since the list was last taken.
    pub fn take_executed(&self) -> Vec<Executed> {
        core::mem::take(&mut self.executed.borrow_mut())
    }

    /// Runs SQL with values that the test chose, as nothing in the product
    /// can: for tests of the statements themselves, which run the text of a
    /// statement of the catalogue, or a text that is wrong on purpose. The
    /// run is not counted and cannot be made to fail.
    ///
    /// # Errors
    ///
    /// Returns what SQLite says when it refuses the statement.
    pub fn run_text(&self, text: &str, values: &[SqlValue]) -> Result<Outcome, rusqlite::Error> {
        self.run_counted(text, values).map(|(outcome, _)| outcome)
    }

    /// Runs SQL as [`SqliteDatabase::run_text`] does, and says in how many
    /// steps of its virtual machine SQLite did it. The number grows with the
    /// rows that the statement visits; it is not what a platform counts as
    /// rows read.
    ///
    /// # Errors
    ///
    /// Returns what SQLite says when it refuses the statement.
    pub fn run_counted(
        &self,
        text: &str,
        values: &[SqlValue],
    ) -> Result<(Outcome, u64), rusqlite::Error> {
        execute(&self.connection.borrow(), text, values)
    }

    /// Runs `hook` inside the next call with this name, after the caller
    /// made the call and before the database acts on it. This is how a test
    /// lets something happen between two statements of one use case.
    ///
    /// The names are those of [`Faults::arm_named`]: a statement by its
    /// name in the catalogue, a batch by `batch:` and the name of its last
    /// statement.
    pub fn before_next(&self, name: &str, hook: impl FnOnce() + 'static) {
        self.hooks
            .borrow_mut()
            .push((name.to_owned(), Box::new(hook)));
    }

    fn hold(&self, name: &str) {
        let found = {
            let mut hooks = self.hooks.borrow_mut();
            hooks
                .iter()
                .position(|(held, _)| held == name)
                .map(|index| hooks.remove(index))
        };
        // The hook runs with nothing borrowed: it may use the database.
        if let Some((_, hook)) = found {
            hook();
        }
    }

    fn note(&self, statement: &Statement) {
        self.executed.borrow_mut().push(Executed {
            name: statement.sql().name(),
            values: statement.values().to_vec(),
        });
    }

    /// Runs texts with their values in one transaction. `before` is told
    /// the place of each text before it runs.
    fn transact(
        &self,
        statements: &[(&str, &[SqlValue])],
        mut before: impl FnMut(usize),
    ) -> Result<Vec<Outcome>, SqlError> {
        let mut connection = self.connection.borrow_mut();
        let transaction = connection.transaction().map_err(|error| refused(&error))?;
        let mut outcomes = Vec::with_capacity(statements.len());
        for (index, (text, values)) in statements.iter().enumerate() {
            before(index);
            // An error drops the transaction, which rolls it back.
            let (outcome, _) =
                execute(&transaction, text, values).map_err(|error| refused(&error))?;
            outcomes.push(outcome);
        }
        transaction.commit().map_err(|error| refused(&error))?;
        Ok(outcomes)
    }
}

/// The level below the port, at which the promises of the port are asked
/// for: the two calls of the port are this and nothing more. A run through
/// here is not counted and cannot be made to fail.
impl SqlText for SqliteDatabase {
    async fn run_texts(
        &self,
        statements: &[(&str, &[SqlValue])],
    ) -> Result<Vec<Outcome>, SqlError> {
        self.transact(statements, |_| {})
    }
}

impl SqlExecutor for SqliteDatabase {
    async fn run(&self, statement: Statement) -> Result<Outcome, SqlError> {
        let name = statement.sql().name();
        let decision = self.faults.enter(name);
        if decision == Decision::FailBefore {
            return Err(failed(name));
        }
        self.hold(name);
        let mut outcomes =
            self.transact(&[(statement.sql().text(), statement.values())], |_| {
                self.note(&statement);
            })?;
        let outcome = outcomes
            .pop()
            .ok_or_else(|| SqlError::Broken("a statement had no outcome".into()))?;
        if decision == Decision::FailAfter {
            Err(failed(name))
        } else {
            Ok(outcome)
        }
    }

    async fn batch(&self, statements: Vec<Statement>) -> Result<Vec<Outcome>, SqlError> {
        // A batch is named after its last statement: `batch:SET_PUBLISHED`.
        let name = format!(
            "batch:{}",
            statements.last().map_or("", |last| last.sql().name())
        );
        let decision = self.faults.enter(&name);
        if decision == Decision::FailBefore {
            return Err(failed(&name));
        }
        self.hold(&name);
        let texts: Vec<(&str, &[SqlValue])> = statements
            .iter()
            .map(|statement| (statement.sql().text(), statement.values()))
            .collect();
        let outcomes = self.transact(&texts, |index| {
            if let Some(statement) = statements.get(index) {
                self.note(statement);
            }
        })?;
        if decision == Decision::FailAfter {
            Err(failed(&name))
        } else {
            Ok(outcomes)
        }
    }
}
