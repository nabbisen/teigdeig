//! What the SQL port promises.
//!
//! The use cases rest on four things. A value comes back as it went in, or
//! is refused: never changed. Every statement says how many rows it
//! changed, also inside a batch: that number is how a use case learns
//! whether a statement that was bound to what it had read still found it.
//! A batch takes effect completely or not at all. And a constraint that
//! refused is told apart from a statement that cannot run, because a use
//! case answers the first as a conflict of two requests.
//!
//! The port takes statements of the catalogue only, and a catalogue cannot
//! ask for all of this. So the promises are asked for one level below, of
//! what runs SQL that is given as text ([`SqlText`]): in both adapters the
//! two calls of the port are that level and nothing more, one statement or
//! many.
//!
//! The tables of the contract are made like the tables of the product:
//! strict, with a key of more than one column and a foreign key.

use std::collections::BTreeMap;

use teigdeig_app::ports::{MAX_INTEGER, Outcome, Row, SqlError, SqlValue};

use crate::report::Report;

/// A database that runs SQL which is given as text.
pub trait SqlText {
    /// Runs the texts with their values, in order, in one transaction:
    /// either all of them take effect or none does. Returns one outcome
    /// for each. This is what `SqlExecutor::batch` promises, and
    /// `SqlExecutor::run` for one statement.
    fn run_texts(
        &self,
        statements: &[(&str, &[SqlValue])],
    ) -> impl Future<Output = Result<Vec<Outcome>, SqlError>>;
}

/// As many bytes as the fields of an entry may have.
const LARGEST_TEXT: usize = 256 * 1024;

const NO_VALUES: &[SqlValue] = &[];

const TABLES: [&str; 2] = [
    "CREATE TABLE IF NOT EXISTS contract_things (
         id TEXT NOT NULL PRIMARY KEY,
         label TEXT NOT NULL,
         amount INTEGER NOT NULL CHECK (amount >= 0),
         number INTEGER,
         note TEXT
     ) STRICT",
    "CREATE TABLE IF NOT EXISTS contract_parts (
         thing_id TEXT NOT NULL,
         number INTEGER NOT NULL,
         PRIMARY KEY (thing_id, number),
         FOREIGN KEY (thing_id) REFERENCES contract_things (id)
     ) STRICT",
];

const EMPTY: [&str; 2] = ["DELETE FROM contract_parts", "DELETE FROM contract_things"];

/// Statements with the number of rows that each changes, when they run in
/// this order on empty tables. A statement that changes nothing follows one
/// that changed something, in every way in which the product has one: a
/// condition that finds no row, a key that is taken, a selection that is
/// empty.
const STEPS: [(&str, u64); 8] = [
    (
        "INSERT INTO contract_things (id, label, amount) VALUES ('c1', 'one', 1)",
        1,
    ),
    (
        "INSERT INTO contract_things (id, label, amount) VALUES ('c2', 'two', 2), ('c3', 'three', 3)",
        2,
    ),
    (
        "UPDATE contract_things SET label = 'nobody' WHERE id = 'nobody'",
        0,
    ),
    (
        "UPDATE contract_things SET amount = amount + 10 WHERE id IN ('c1', 'c2')",
        2,
    ),
    ("SELECT id FROM contract_things ORDER BY id", 0),
    (
        "INSERT INTO contract_things (id, label, amount) VALUES ('c1', 'again', 1)
         ON CONFLICT (id) DO NOTHING",
        0,
    ),
    (
        "INSERT INTO contract_things (id, label, amount)
         SELECT 'c4', 'never', 4 WHERE EXISTS (SELECT 1 FROM contract_things WHERE id = 'nobody')",
        0,
    ),
    ("DELETE FROM contract_things WHERE id = 'c3'", 1),
];

/// Statements that a constraint of the schema refuses, by what they break.
const REFUSED: [(&str, &str); 5] = [
    (
        "a key that is taken",
        "INSERT INTO contract_things (id, label, amount) VALUES ('r1', 'again', 1)",
    ),
    (
        "a value that must be there",
        "INSERT INTO contract_things (id, label, amount) VALUES ('r2', NULL, 1)",
    ),
    (
        "a value that a check of the table refuses",
        "INSERT INTO contract_things (id, label, amount) VALUES ('r3', 'three', -1)",
    ),
    (
        "a row that belongs to a row which is not there",
        "INSERT INTO contract_parts (thing_id, number) VALUES ('nobody', 1)",
    ),
    (
        "a value of a kind that its column does not take",
        "INSERT INTO contract_things (id, label, amount) VALUES ('r4', 'four', 'many')",
    ),
];

/// Statements that cannot run, whatever is stored.
const CANNOT_RUN: [(&str, &str); 3] = [
    (
        "a table that is not there",
        "SELECT * FROM contract_nothing",
    ),
    (
        "a column that is not there",
        "SELECT missing FROM contract_things",
    ),
    ("a text that is no statement", "SELEKT 1"),
];

/// Numbers that the port has no value for, as a database can answer them.
const NO_VALUE_FOR: [(&str, &str); 4] = [
    ("a number that is no integer", "SELECT 1.5 AS n"),
    (
        "an integer of more than 53 bits",
        "SELECT 9007199254740993 AS n",
    ),
    (
        "the first integer that cannot be told from its neighbour",
        "SELECT 9007199254740992 AS n",
    ),
    (
        "a value that is neither text, nor a number, nor null",
        "SELECT x'00ff' AS n",
    ),
];

/// What a call ended as: `done`, or the name of one of the three errors.
#[must_use]
pub fn kind<T>(result: &Result<T, SqlError>) -> &'static str {
    match result {
        Ok(_) => "done",
        Err(SqlError::Constraint(_)) => "constraint",
        Err(SqlError::Broken(_)) => "broken",
        Err(SqlError::Unavailable(_)) => "unavailable",
    }
}

/// Records whether a call ended as the port promises: `done`, or as one of
/// the three errors.
fn ended<T: core::fmt::Debug>(
    report: &mut Report,
    name: &str,
    result: &Result<T, SqlError>,
    promised: &str,
) {
    report.check(name, kind(result) == promised, result);
}

async fn all<D: SqlText>(database: &D, texts: &[&str]) -> Result<Vec<Outcome>, SqlError> {
    let asked: Vec<(&str, &[SqlValue])> = texts.iter().map(|text| (*text, NO_VALUES)).collect();
    database.run_texts(&asked).await
}

async fn one<D: SqlText>(
    database: &D,
    text: &str,
    values: &[SqlValue],
) -> Result<Outcome, SqlError> {
    let mut outcomes = database.run_texts(&[(text, values)]).await?;
    match (outcomes.pop(), outcomes.is_empty()) {
        (Some(outcome), true) => Ok(outcome),
        _ => Err(SqlError::Broken(
            "one statement did not have one outcome".to_owned(),
        )),
    }
}

/// The number in the column `n` of the only row of a statement.
async fn number<D: SqlText>(database: &D, text: &str, values: &[SqlValue]) -> Option<i64> {
    let outcome = one(database, text, values).await.ok()?;
    match (outcome.rows.first()?.0.get("n")?, outcome.rows.len()) {
        (SqlValue::Integer(number), 1) => Some(*number),
        _ => None,
    }
}

/// How many things have an identifier.
async fn things<D: SqlText>(database: &D, id: &str) -> Option<i64> {
    number(
        database,
        "SELECT count(*) AS n FROM contract_things WHERE id = ?1",
        &[SqlValue::Text(id.to_owned())],
    )
    .await
}

fn changes(outcomes: &Result<Vec<Outcome>, SqlError>) -> Result<Vec<u64>, SqlError> {
    outcomes
        .as_ref()
        .map(|outcomes| outcomes.iter().map(|outcome| outcome.changes).collect())
        .map_err(Clone::clone)
}

/// Empties the tables of the contract. `false` when that failed, which the
/// report then says.
async fn emptied<D: SqlText>(database: &D, report: &mut Report) -> bool {
    let done = all(database, &EMPTY).await;
    if done.is_err() {
        report.check("the tables of the contract can be emptied", false, &done);
    }
    done.is_ok()
}

/// Asks a database for everything that the SQL port promises.
pub async fn check<D: SqlText>(database: &D, report: &mut Report) {
    report.about("sql");
    let made = all(database, &TABLES).await;
    ended(report, "the tables of the contract are made", &made, "done");
    if made.is_err() {
        return;
    }
    values(database, report).await;
    numbers(database, report).await;
    counted(database, report).await;
    atomic(database, report).await;
    told_apart(database, report).await;

    report.same(
        "a batch of no statements does nothing",
        &database.run_texts(&[]).await,
        &Ok(Vec::new()),
    );
    // The tables are left empty: the contract can be asked again.
    emptied(database, report).await;
}

async fn values<D: SqlText>(database: &D, report: &mut Report) {
    if !emptied(database, report).await {
        return;
    }
    let text = "æøå — 日本語 — 'single' \"double\" \\ %_ \n second line";
    let given = [
        ("v1", SqlValue::Integer(0), SqlValue::Null),
        ("v2", SqlValue::Integer(1), SqlValue::Text(String::new())),
        ("v3", SqlValue::Integer(-1), SqlValue::Text(text.to_owned())),
        (
            "v4",
            SqlValue::Integer(MAX_INTEGER),
            SqlValue::Text("0".to_owned()),
        ),
        (
            "v5",
            SqlValue::Integer(-MAX_INTEGER),
            SqlValue::Text("null".to_owned()),
        ),
        ("v6", SqlValue::Null, SqlValue::Text(" spaces ".to_owned())),
    ];
    let mut stored = Ok(());
    let mut promised = Vec::new();
    for (id, number, note) in &given {
        let id = SqlValue::Text((*id).to_owned());
        if let Err(error) = one(
            database,
            "INSERT INTO contract_things (id, label, amount, number, note) VALUES (?1, 'value', 0, ?2, ?3)",
            &[id.clone(), number.clone(), note.clone()],
        )
        .await
        {
            stored = Err(error);
        }
        promised.push(Row(BTreeMap::from([
            ("id".to_owned(), id),
            ("number".to_owned(), number.clone()),
            ("called".to_owned(), note.clone()),
        ])));
    }
    ended(report, "values are taken", &stored, "done");
    let found = one(
        database,
        "SELECT id, number, note AS called FROM contract_things ORDER BY id",
        NO_VALUES,
    )
    .await
    .map(|outcome| outcome.rows);
    report.same(
        "values come back as they went in, by the names of their columns",
        &found,
        &Ok(promised),
    );
    let backwards = one(
        database,
        "SELECT id FROM contract_things ORDER BY id DESC",
        NO_VALUES,
    )
    .await
    .map(|outcome| {
        outcome
            .rows
            .iter()
            .map(|row| row.text("id").unwrap_or("?").to_owned())
            .collect::<Vec<String>>()
    });
    report.same(
        "rows come in the order of their statement",
        &backwards,
        &Ok(["v6", "v5", "v4", "v3", "v2", "v1"]
            .map(str::to_owned)
            .to_vec()),
    );
    let kinds = one(
        database,
        "SELECT typeof(number) AS number, typeof(note) AS note FROM contract_things WHERE id = 'v4'",
        NO_VALUES,
    )
    .await
    .map(|outcome| outcome.rows);
    report.same(
        "a number is stored as an integer, and a text of digits as text",
        &kinds,
        &Ok(vec![Row(BTreeMap::from([
            ("number".to_owned(), SqlValue::Text("integer".to_owned())),
            ("note".to_owned(), SqlValue::Text("text".to_owned())),
        ]))]),
    );

    let largest = "teigdeig".repeat(LARGEST_TEXT / 8);
    let kept = one(
        database,
        "INSERT INTO contract_things (id, label, amount, note) VALUES ('large', 'value', 0, ?1)",
        &[SqlValue::Text(largest.clone())],
    )
    .await;
    let back = one(
        database,
        "SELECT note FROM contract_things WHERE id = 'large'",
        NO_VALUES,
    )
    .await;
    let whole = matches!(
        &back,
        Ok(outcome) if outcome.rows.first().and_then(|row| row.text("note").ok()) == Some(&largest)
    );
    report.check(
        "a text as large as the fields of an entry may be comes back whole",
        kept.is_ok() && whole && largest.len() == LARGEST_TEXT,
        &(kind(&kept), kind(&back), largest.len()),
    );
}

async fn numbers<D: SqlText>(database: &D, report: &mut Report) {
    if !emptied(database, report).await {
        return;
    }
    for (name, beyond) in [
        (
            "an integer of more than 53 bits is refused on its way in",
            MAX_INTEGER + 1,
        ),
        (
            "the smallest integer there is is refused on its way in",
            i64::MIN,
        ),
    ] {
        let refused = database
            .run_texts(&[
                (
                    "INSERT INTO contract_things (id, label, amount) VALUES ('before', 'value', 0)",
                    NO_VALUES,
                ),
                ("SELECT ?1 AS n", &[SqlValue::Integer(beyond)]),
            ])
            .await;
        ended(report, name, &refused, "broken");
    }
    report.same(
        "nothing is sent together with a value that is refused",
        &things(database, "before").await,
        &Some(0),
    );
    for (what, text) in NO_VALUE_FOR {
        let refused = one(database, text, NO_VALUES).await;
        ended(
            report,
            &format!("{what} is refused on its way out, and not changed"),
            &refused,
            "broken",
        );
    }
    report.observe(
        "a number without a fraction, as it comes back",
        &one(database, "SELECT 2.0 AS n", NO_VALUES)
            .await
            .map(|outcome| outcome.rows),
    );
}

async fn counted<D: SqlText>(database: &D, report: &mut Report) {
    let texts: Vec<&str> = STEPS.iter().map(|(text, _)| *text).collect();
    let promised: Vec<u64> = STEPS.iter().map(|(_, changes)| *changes).collect();

    if !emptied(database, report).await {
        return;
    }
    let together = all(database, &texts).await;
    report.same(
        "every statement of a batch says how many rows it changed, and no other statement's number",
        &changes(&together),
        &Ok(promised.clone()),
    );
    report.check(
        "a statement that reads has its rows inside a batch",
        matches!(&together, Ok(outcomes) if outcomes.get(4).map(|read| read.rows.len()) == Some(3)),
        &together.as_ref().map(|outcomes| outcomes.get(4)),
    );

    if !emptied(database, report).await {
        return;
    }
    let mut alone = Vec::new();
    for text in &texts {
        alone.push(one(database, text, NO_VALUES).await);
    }
    let alone: Result<Vec<Outcome>, SqlError> = alone.into_iter().collect();
    report.same(
        "every statement that runs alone says how many rows it changed",
        &changes(&alone),
        &Ok(promised),
    );

    // The way in which a use case replaces what it read: the statement
    // names the value that was read, and changes a row only while it is
    // still that value.
    const MOVE_ON: &str = "UPDATE contract_things SET amount = ?2 WHERE id = 'c1' AND amount = ?1";
    let read = number(
        database,
        "SELECT amount AS n FROM contract_things WHERE id = 'c1'",
        NO_VALUES,
    )
    .await
    .unwrap_or(-1);
    let bound = [SqlValue::Integer(read), SqlValue::Integer(read + 1)];
    let first = one(database, MOVE_ON, &bound).await;
    let second = one(database, MOVE_ON, &bound).await;
    report.same(
        "a statement that names what was read changes a row once, and says so both times",
        &(
            first.map(|outcome| outcome.changes),
            second.map(|outcome| outcome.changes),
        ),
        &(Ok(1), Ok(0)),
    );

    held_back(database, report).await;
}

/// The way in which a use case writes only what may be written: an insert
/// that becomes an update where the row is there, and an update whose
/// condition can hold it back. The count is all that says which it was.
async fn held_back<D: SqlText>(database: &D, report: &mut Report) {
    const RAISE: &str = "INSERT INTO contract_things (id, label, amount) VALUES ('u1', 'set', ?1)
        ON CONFLICT (id) DO UPDATE SET amount = excluded.amount
        WHERE excluded.amount > contract_things.amount";
    let to = |amount| [SqlValue::Integer(amount)];
    let count = |outcome: Result<Outcome, SqlError>| outcome.map(|outcome| outcome.changes);
    let inserted = count(one(database, RAISE, &to(5)).await);
    let updated = count(one(database, RAISE, &to(7)).await);
    let held = count(one(database, RAISE, &to(6)).await);
    let together = database
        .run_texts(&[(RAISE, &to(8)), (RAISE, &to(6))])
        .await;
    let left = number(
        database,
        "SELECT amount AS n FROM contract_things WHERE id = 'u1'",
        NO_VALUES,
    )
    .await;
    report.same(
        "an insert that becomes an update says that it changed nothing where its condition holds the update back",
        &(inserted, updated, held, changes(&together), left),
        &(Ok(1), Ok(1), Ok(0), Ok(vec![1, 0]), Some(8)),
    );
}

async fn atomic<D: SqlText>(database: &D, report: &mut Report) {
    if !emptied(database, report).await {
        return;
    }
    let refused = all(
        database,
        &[
            "INSERT INTO contract_things (id, label, amount) VALUES ('a1', 'first', 1)",
            "INSERT INTO contract_parts (thing_id, number) VALUES ('a1', 1)",
            "INSERT INTO contract_things (id, label, amount) VALUES ('a1', 'again', 1)",
        ],
    )
    .await;
    ended(
        report,
        "a batch ends at a statement that a constraint refuses",
        &refused,
        "constraint",
    );
    report.same(
        "nothing is there of a batch that a constraint ended",
        &things(database, "a1").await,
        &Some(0),
    );

    let cannot = all(
        database,
        &[
            "INSERT INTO contract_things (id, label, amount) VALUES ('a2', 'first', 1)",
            "SELECT * FROM contract_nothing",
        ],
    )
    .await;
    ended(
        report,
        "a batch ends at a statement that cannot run",
        &cannot,
        "broken",
    );
    report.same(
        "nothing is there of a batch that could not run",
        &things(database, "a2").await,
        &Some(0),
    );

    let held = all(
        database,
        &[
            "INSERT INTO contract_things (id, label, amount) VALUES ('a3', 'first', 1)",
            "INSERT INTO contract_parts (thing_id, number) VALUES ('a3', 1)",
            "INSERT INTO contract_parts (thing_id, number) VALUES ('a3', 2)",
        ],
    )
    .await;
    report.same(
        "a batch that holds takes effect, statement by statement",
        &changes(&held),
        &Ok(vec![1, 1, 1]),
    );
    report.same(
        "everything is there of a batch that held",
        &number(
            database,
            "SELECT count(*) AS n FROM contract_parts WHERE thing_id = 'a3'",
            NO_VALUES,
        )
        .await,
        &Some(2),
    );
}

async fn told_apart<D: SqlText>(database: &D, report: &mut Report) {
    if !emptied(database, report).await {
        return;
    }
    let first = one(
        database,
        "INSERT INTO contract_things (id, label, amount) VALUES ('r1', 'first', 1)",
        NO_VALUES,
    )
    .await;
    ended(report, "a row is written", &first, "done");
    for (what, text) in REFUSED {
        let refused = one(database, text, NO_VALUES).await;
        ended(
            report,
            &format!("{what} is a constraint that refused"),
            &refused,
            "constraint",
        );
    }
    report.same(
        "nothing changed where constraints refused",
        &number(
            database,
            "SELECT count(*) AS n FROM contract_things",
            NO_VALUES,
        )
        .await,
        &Some(1),
    );
    for (what, text) in CANNOT_RUN {
        let refused = one(database, text, NO_VALUES).await;
        ended(
            report,
            &format!("{what} is a statement that cannot run"),
            &refused,
            "broken",
        );
    }
    let too_few = one(database, "SELECT ?1 AS a, ?2 AS b", &[SqlValue::Integer(1)]).await;
    ended(
        report,
        "a statement with fewer values than it names cannot run",
        &too_few,
        "broken",
    );
    let too_many = one(
        database,
        "SELECT ?1 AS a",
        &[SqlValue::Integer(1), SqlValue::Integer(2)],
    )
    .await;
    ended(
        report,
        "a statement with more values than it names cannot run",
        &too_many,
        "broken",
    );
}
