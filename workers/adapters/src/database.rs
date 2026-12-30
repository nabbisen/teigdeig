//! The SQL port on D1.
//!
//! The adapter talks to D1 through the bindings of the runtime themselves,
//! not through the wrapper that the `worker` crate puts around them. The
//! wrapper reads the whole report of a statement into a fixed type and
//! fails when one number of it does not fit — the size of a database of
//! more than 4 GiB does not fit into the 32 bits of this module's `usize` —
//! which would turn a statement that took effect into an error. It also
//! stops the Worker where the runtime throws. Here nothing of a report is
//! read that is not needed, and nothing can stop the Worker.
//!
//! Every call is a batch, also a single statement. D1 runs a batch as one
//! transaction, and one way of calling is one way to get right.
//!
//! D1 exchanges numbers as JavaScript numbers, which keep integers of up to
//! 53 bits: a larger integer is refused here, on its way in and on its way
//! out, and never rounded.
//!
//! What the port promises is written as checks in `teigdeig-port-contracts`.
//! The probe Worker asks this adapter for all of it in the local runtime;
//! what it found is recorded on the validation page of the documentation.

use teigdeig_app::ports::{MAX_INTEGER, Outcome, Row, SqlError, SqlExecutor, SqlValue, Statement};
use worker::Env;
use worker::js_sys::{Array, Error as JsError, Number, Object, Reflect};
use worker::wasm_bindgen::{JsCast, JsValue};
use worker::wasm_bindgen_futures::JsFuture;
use worker::worker_sys::{D1Database, D1PreparedStatement, D1Result};

/// How many causes of an error are read: an error can name its cause, and
/// that cause its own.
const MAX_CAUSES: usize = 4;

/// What D1 says when a statement cannot run, whatever is stored: a defect
/// of the statement, of its values or of the schema.
const NEVER_RUNS: [&str; 7] = [
    "SQLITE_ERROR",
    "SQLITE_MISMATCH",
    "SQLITE_RANGE",
    "SQLITE_TOOBIG",
    "D1_TYPE_ERROR",
    "D1_COLUMN_NOTFOUND",
    "Wrong number of parameter bindings",
];

/// A D1 database.
pub struct Database(D1Database);

/// What an error of D1 is for a caller, by what it says. D1 has no other
/// way of saying it: an error is text, which ends with the name of the
/// result of SQLite where SQLite refused.
///
/// Text that is not known here is taken for a database that failed, which
/// a caller may try again: every use case can be repeated, and a defect
/// that is tried again is still found, in the log.
#[must_use]
pub fn classified(text: String) -> SqlError {
    if text.contains("SQLITE_CONSTRAINT") {
        SqlError::Constraint(text)
    } else if NEVER_RUNS.iter().any(|sign| text.contains(sign)) {
        SqlError::Broken(text)
    } else {
        SqlError::Unavailable(text)
    }
}

/// What the runtime says about an error, with what the error names as its
/// cause: D1 puts what SQLite said there.
fn described(error: &JsValue) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut current = error.clone();
    for _ in 0..MAX_CAUSES {
        let (said, cause) = match current.dyn_ref::<JsError>() {
            Some(error) => (Some(String::from(error.message())), Some(error.cause())),
            None => (current.as_string(), None),
        };
        // An error often repeats what its cause says: once is enough.
        if let Some(said) = said
            && !parts.iter().any(|part| part.contains(&said))
        {
            parts.push(said);
        }
        match cause {
            Some(cause) => current = cause,
            None => break,
        }
    }
    if parts.is_empty() {
        "the runtime threw something that says nothing".to_owned()
    } else {
        parts.join(": ")
    }
}

fn refused(error: &JsValue) -> SqlError {
    classified(described(error))
}

/// The database answered with something that the port has no word for.
fn unusable(what: &str) -> SqlError {
    SqlError::Broken(format!("the database answered with {what}"))
}

/// A value on its way in.
fn bound(value: &SqlValue) -> Result<JsValue, SqlError> {
    match value {
        SqlValue::Null => Ok(JsValue::NULL),
        SqlValue::Text(text) => Ok(JsValue::from_str(text)),
        SqlValue::Integer(number) if number.unsigned_abs() <= MAX_INTEGER.unsigned_abs() => {
            // Exact: the integer has at most 53 bits.
            Ok(JsValue::from_f64(*number as f64))
        }
        SqlValue::Integer(_) => Err(SqlError::Broken(
            "an integer of more than 53 bits cannot be given to the database".to_owned(),
        )),
    }
}

/// A value on its way out.
fn read(column: &str, found: &JsValue) -> Result<SqlValue, SqlError> {
    if found.is_null() {
        return Ok(SqlValue::Null);
    }
    if let Some(text) = found.as_string() {
        return Ok(SqlValue::Text(text));
    }
    match found.as_f64() {
        // Exact: a safe integer has at most 53 bits.
        Some(number) if Number::is_safe_integer(found) => Ok(SqlValue::Integer(number as i64)),
        Some(_) => Err(unusable(&format!(
            "a number in the column {column} that is no integer of at most 53 bits"
        ))),
        None => Err(unusable(&format!(
            "a value in the column {column} that is neither text, nor a number, nor null"
        ))),
    }
}

/// The rows of a result, and how many rows its statement changed.
fn outcome(result: &JsValue) -> Result<Outcome, SqlError> {
    if !result.is_object() {
        return Err(unusable("a result that is no object"));
    }
    let result: &D1Result = result.unchecked_ref();
    match result.success() {
        Ok(true) => {}
        Ok(false) => {
            let said = result.error().ok().flatten();
            return Err(classified(
                said.unwrap_or_else(|| "a statement did not succeed".to_owned()),
            ));
        }
        Err(error) => return Err(refused(&error)),
    }

    let mut rows = Vec::new();
    let found = result.results().map_err(|error| refused(&error))?;
    for found in found.iter().flat_map(Array::iter) {
        if !found.is_object() {
            return Err(unusable("a row that is no object"));
        }
        let mut row = Row::default();
        for pair in Object::entries(found.unchecked_ref()).iter() {
            let pair: Array = pair.unchecked_into();
            let column = pair
                .get(0)
                .as_string()
                .ok_or_else(|| unusable("a column without a name"))?;
            let value = read(&column, &pair.get(1))?;
            row.0.insert(column, value);
        }
        rows.push(row);
    }

    // Only the one number of the report that the port promises is read,
    // and it is read as what it is. Without it nobody can say whether a
    // conditional statement did anything, so nothing is assumed.
    let changes = result
        .meta()
        .ok()
        .and_then(|meta| Reflect::get(&meta, &JsValue::from_str("changes")).ok())
        .filter(Number::is_safe_integer)
        .and_then(|changes| changes.as_f64())
        .filter(|changes| *changes >= 0.0)
        // Exact: a safe integer that is not negative.
        .map(|changes| changes as u64)
        .ok_or_else(|| unusable("a result that does not say how many rows changed"))?;
    Ok(Outcome { rows, changes })
}

impl Database {
    /// Finds the database that is bound under a name. `None` when the
    /// Worker has no such binding.
    #[must_use]
    pub fn bound(env: &Env, binding: &str) -> Option<Self> {
        let database = env.d1(binding).ok()?;
        Some(Self(JsValue::from(database).unchecked_into()))
    }

    fn prepared(&self, text: &str, values: &[SqlValue]) -> Result<D1PreparedStatement, SqlError> {
        let given = Array::new();
        for value in values {
            given.push(&bound(value)?);
        }
        self.0
            .prepare(text)
            .and_then(|statement| statement.bind(given))
            .map_err(|error| refused(&error))
    }

    /// Runs SQL texts with their values, in order, in one transaction:
    /// either all of them take effect or none does. Returns one outcome for
    /// each.
    ///
    /// This is the adapter below the port: the two calls of the port are
    /// this and nothing more. The studio never calls it: it runs statements
    /// of the catalogue, through the port, and a policy check holds it to
    /// that. The probe Worker calls it, to ask the adapter for what the
    /// port promises with SQL that no catalogue has.
    ///
    /// # Errors
    ///
    /// See [`SqlError`]: a constraint that refused, a statement that cannot
    /// run or an answer that cannot be used, or a database that failed.
    pub async fn execute_text(
        &self,
        statements: &[(&str, &[SqlValue])],
    ) -> Result<Vec<Outcome>, SqlError> {
        if statements.is_empty() {
            return Ok(Vec::new());
        }
        let prepared = Array::new();
        for (text, values) in statements {
            prepared.push(self.prepared(text, values)?.as_ref());
        }
        let asked = self.0.batch(prepared).map_err(|error| refused(&error))?;
        let answered = JsFuture::from(asked)
            .await
            .map_err(|error| refused(&error))?;
        if !Array::is_array(&answered) {
            return Err(unusable("something that is no list of results"));
        }
        let results: Array = answered.unchecked_into();
        if u32::try_from(statements.len()).ok() != Some(results.length()) {
            return Err(unusable("another number of results than statements"));
        }
        results.iter().map(|result| outcome(&result)).collect()
    }
}

impl SqlExecutor for Database {
    async fn run(&self, statement: Statement) -> Result<Outcome, SqlError> {
        let mut outcomes = self
            .execute_text(&[(statement.sql().text(), statement.values())])
            .await?;
        match (outcomes.pop(), outcomes.is_empty()) {
            (Some(outcome), true) => Ok(outcome),
            _ => Err(unusable("another number of results than statements")),
        }
    }

    async fn batch(&self, statements: Vec<Statement>) -> Result<Vec<Outcome>, SqlError> {
        let texts: Vec<(&str, &[SqlValue])> = statements
            .iter()
            .map(|statement| (statement.sql().text(), statement.values()))
            .collect();
        self.execute_text(&texts).await
    }
}
