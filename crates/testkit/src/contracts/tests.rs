use std::rc::Rc;

use teigdeig_app::ports::{
    Bucket, BucketError, Created, NewObject, ObjectInfo, Outcome, Replaced, SqlError, SqlValue,
    StoredObject,
};
use teigdeig_app::statements::Scope;
use teigdeig_core::digest::Sha256;
use teigdeig_port_contracts::report::Report;
use teigdeig_port_contracts::sql::SqlText;
use teigdeig_port_contracts::{bucket, sql};

use crate::bucket::MemoryBucket;
use crate::faults::Faults;
use crate::run;
use crate::sqlite::SqliteDatabase;

fn database() -> SqliteDatabase {
    SqliteDatabase::new(Scope::TenantData, Rc::new(Faults::default())).expect("a database")
}

fn memory() -> MemoryBucket {
    MemoryBucket::new(Rc::new(Faults::default()))
}

/// The promises that did not hold, with what was found.
fn broken(report: &Report) -> Vec<String> {
    report
        .broken()
        .iter()
        .map(|check| format!("{}: {} ({})", check.port, check.name, check.found))
        .collect()
}

/// The names of the promises that did not hold.
fn names(report: &Report) -> Vec<&str> {
    report
        .broken()
        .iter()
        .map(|check| check.name.as_str())
        .collect()
}

#[test]
fn the_database_in_memory_keeps_what_the_sql_port_promises() {
    let database = database();
    let mut report = Report::new();
    run(sql::check(&database, &mut report));
    assert_eq!(broken(&report), Vec::<String>::new());
    assert!(report.checks.len() > 30, "{}", report.checks.len());

    // The contract leaves nothing behind, and can be asked again.
    let mut again = Report::new();
    run(sql::check(&database, &mut again));
    assert_eq!(broken(&again), Vec::<String>::new());
    assert_eq!(again.checks.len(), report.checks.len());
    assert_eq!(
        database.number("SELECT count(*) FROM contract_things"),
        Ok(0)
    );
}

#[test]
fn the_bucket_in_memory_keeps_what_the_bucket_port_promises() {
    let memory = memory();
    let mut report = Report::new();
    run(bucket::check(&memory, &memory, "contract", &mut report));
    assert_eq!(broken(&report), Vec::<String>::new());
    assert!(report.checks.len() > 15, "{}", report.checks.len());
    assert!(
        memory.snapshot().is_empty(),
        "the contract removes what it wrote"
    );
}

// ------------------------------------------------------- broken on purpose

/// One way in which a database breaks a promise of the SQL port.
#[derive(Debug, Clone, Copy)]
enum SqlDefect {
    /// Runs the statements of a batch one by one: what ran before a
    /// refusal stays.
    NotAtomic,
    /// Says, for a statement that changed nothing, what the statement
    /// before it changed: what SQLite's own counter says when it is read
    /// carelessly.
    StaleCount,
    /// Takes a constraint that refused for a statement that cannot run.
    NoConstraint,
    /// Takes a statement that cannot run for a database that failed.
    AlwaysTryAgain,
    /// Gives an empty text back as no value.
    EmptyIsNull,
    /// Gives the rows back in another order.
    Reordered,
    /// Counts a row for an update that its condition held back, as a count
    /// of the rows that were looked at would.
    CountsHeldBack,
}

struct BrokenDatabase<'a> {
    database: &'a SqliteDatabase,
    defect: SqlDefect,
    /// What the statement before changed, across calls.
    last: core::cell::Cell<u64>,
}

impl SqlText for BrokenDatabase<'_> {
    async fn run_texts(
        &self,
        statements: &[(&str, &[SqlValue])],
    ) -> Result<Vec<Outcome>, SqlError> {
        let done = match self.defect {
            SqlDefect::NotAtomic => {
                let mut outcomes = Vec::new();
                for statement in statements {
                    outcomes.extend(self.database.run_texts(&[*statement]).await?);
                }
                Ok(outcomes)
            }
            _ => self.database.run_texts(statements).await,
        };
        match (self.defect, done) {
            (SqlDefect::StaleCount, Ok(mut outcomes)) => {
                for ((text, _), outcome) in statements.iter().zip(&mut outcomes) {
                    let writes = !text.trim_start().starts_with("SELECT");
                    if writes && outcome.changes == 0 {
                        outcome.changes = self.last.get();
                    }
                    if writes {
                        self.last.set(outcome.changes);
                    }
                }
                Ok(outcomes)
            }
            (SqlDefect::EmptyIsNull, Ok(mut outcomes)) => {
                for value in outcomes
                    .iter_mut()
                    .flat_map(|outcome| outcome.rows.iter_mut())
                    .flat_map(|row| row.0.values_mut())
                {
                    if *value == SqlValue::Text(String::new()) {
                        *value = SqlValue::Null;
                    }
                }
                Ok(outcomes)
            }
            (SqlDefect::Reordered, Ok(mut outcomes)) => {
                for outcome in &mut outcomes {
                    outcome.rows.reverse();
                }
                Ok(outcomes)
            }
            (SqlDefect::CountsHeldBack, Ok(mut outcomes)) => {
                for ((text, _), outcome) in statements.iter().zip(&mut outcomes) {
                    if text.contains("DO UPDATE") && outcome.changes == 0 {
                        outcome.changes = 1;
                    }
                }
                Ok(outcomes)
            }
            (SqlDefect::NoConstraint, Err(SqlError::Constraint(said))) => {
                Err(SqlError::Broken(said))
            }
            (SqlDefect::AlwaysTryAgain, Err(SqlError::Broken(said))) => {
                Err(SqlError::Unavailable(said))
            }
            (_, done) => done,
        }
    }
}

#[test]
fn a_database_that_breaks_a_promise_of_the_sql_port_is_found() {
    for (defect, found_by) in [
        (
            SqlDefect::NotAtomic,
            "nothing is there of a batch that a constraint ended",
        ),
        (
            SqlDefect::StaleCount,
            "every statement of a batch says how many rows it changed, and no other statement's number",
        ),
        (
            SqlDefect::StaleCount,
            "every statement that runs alone says how many rows it changed",
        ),
        (
            SqlDefect::StaleCount,
            "a statement that names what was read changes a row once, and says so both times",
        ),
        (
            SqlDefect::CountsHeldBack,
            "an insert that becomes an update says that it changed nothing where its condition holds the update back",
        ),
        (
            SqlDefect::NoConstraint,
            "a key that is taken is a constraint that refused",
        ),
        (
            SqlDefect::NoConstraint,
            "a batch ends at a statement that a constraint refuses",
        ),
        (
            SqlDefect::AlwaysTryAgain,
            "a table that is not there is a statement that cannot run",
        ),
        (
            SqlDefect::AlwaysTryAgain,
            "an integer of more than 53 bits is refused on its way in",
        ),
        (
            SqlDefect::AlwaysTryAgain,
            "a number that is no integer is refused on its way out, and not changed",
        ),
        (
            SqlDefect::EmptyIsNull,
            "values come back as they went in, by the names of their columns",
        ),
        (
            SqlDefect::Reordered,
            "rows come in the order of their statement",
        ),
    ] {
        let database = database();
        let mut report = Report::new();
        run(sql::check(
            &BrokenDatabase {
                database: &database,
                defect,
                last: core::cell::Cell::new(0),
            },
            &mut report,
        ));
        assert!(
            names(&report).contains(&found_by),
            "{defect:?} is not found by {found_by:?}; it is found by: {:?}",
            names(&report)
        );
    }
}

/// One way in which a bucket breaks a promise of the bucket port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BucketDefect {
    /// Writes an object where there is one.
    Overwrites,
    /// Replaces an object whatever version it has.
    IgnoresVersion,
    /// Replaces where there is nothing to replace.
    CreatesOnReplace,
    /// Takes the digest that it is given for the digest of the bytes.
    TrustsDigest,
    /// Says that an object has a digest that it was not written with.
    InventsDigest,
    /// Reads an object however large it is.
    ReadsAnything,
}

struct BrokenBucket<'a> {
    memory: &'a MemoryBucket,
    defect: BucketDefect,
}

impl BrokenBucket<'_> {
    fn exists(&self, key: &str) -> bool {
        self.memory.peek(key).is_some()
    }

    /// Writes with no condition, and with the digest of the bytes.
    fn write(&self, key: &str, object: NewObject<'_>) {
        self.memory.tamper(key, Some(object.body.to_vec()));
    }
}

impl Bucket for BrokenBucket<'_> {
    async fn head(&self, key: &str) -> Result<Option<ObjectInfo>, BucketError> {
        let mut known = self.memory.head(key).await?;
        if self.defect == BucketDefect::InventsDigest
            && let (Some(info), Some(body)) = (&mut known, self.memory.peek(key))
        {
            info.sha256 = Some(Sha256::of(&body));
        }
        Ok(known)
    }

    async fn get(&self, key: &str) -> Result<Option<StoredObject>, BucketError> {
        if self.defect == BucketDefect::ReadsAnything
            && let (Some(info), Some(body)) = (self.memory.head(key).await?, self.memory.peek(key))
        {
            return Ok(Some(StoredObject { info, body }));
        }
        self.memory.get(key).await
    }

    async fn create(&self, key: &str, object: NewObject<'_>) -> Result<Created, BucketError> {
        match self.defect {
            BucketDefect::Overwrites if self.exists(key) => {
                self.write(key, object);
                Ok(Created::Stored)
            }
            BucketDefect::TrustsDigest if !self.exists(key) => {
                self.write(key, object);
                Ok(Created::Stored)
            }
            _ => self.memory.create(key, object).await,
        }
    }

    async fn replace(
        &self,
        key: &str,
        expected_etag: &str,
        object: NewObject<'_>,
    ) -> Result<Replaced, BucketError> {
        let version = self.memory.head(key).await?.map(|info| info.etag);
        match self.defect {
            BucketDefect::IgnoresVersion if version.is_some() => {
                self.write(key, object);
                Ok(Replaced::Stored)
            }
            BucketDefect::CreatesOnReplace if version.is_none() => {
                self.write(key, object);
                Ok(Replaced::Stored)
            }
            BucketDefect::TrustsDigest if version.as_deref() == Some(expected_etag) => {
                self.write(key, object);
                Ok(Replaced::Stored)
            }
            _ => self.memory.replace(key, expected_etag, object).await,
        }
    }
}

#[test]
fn a_bucket_that_breaks_a_promise_of_the_bucket_port_is_found() {
    for (defect, found_by) in [
        (
            BucketDefect::Overwrites,
            "an object that is there is not written a second time",
        ),
        (
            BucketDefect::Overwrites,
            "an object that was not written a second time is untouched",
        ),
        (
            BucketDefect::IgnoresVersion,
            "an object that has moved on is not replaced",
        ),
        (
            BucketDefect::IgnoresVersion,
            "an object that was not replaced is untouched",
        ),
        (
            BucketDefect::CreatesOnReplace,
            "nothing is replaced where there is no object",
        ),
        (
            BucketDefect::CreatesOnReplace,
            "what is not there is not known",
        ),
        (
            BucketDefect::TrustsDigest,
            "bytes that do not match their digest are not written",
        ),
        (
            BucketDefect::TrustsDigest,
            "nothing is there after bytes were refused",
        ),
        (
            BucketDefect::TrustsDigest,
            "bytes that do not match their digest do not replace an object",
        ),
        (
            BucketDefect::TrustsDigest,
            "an object is untouched after bytes were refused",
        ),
        (
            BucketDefect::InventsDigest,
            "an object that was written without a digest has none",
        ),
        (
            BucketDefect::ReadsAnything,
            "an object that is too large to read is refused, and not cut",
        ),
    ] {
        let memory = memory();
        let mut report = Report::new();
        run(bucket::check(
            &BrokenBucket {
                memory: &memory,
                defect,
            },
            &memory,
            "contract",
            &mut report,
        ));
        assert!(
            names(&report).contains(&found_by),
            "{defect:?} is not found by {found_by:?}; it is found by: {:?}",
            names(&report)
        );
    }
}
