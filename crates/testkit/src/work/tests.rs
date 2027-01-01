//! Every statement of the catalogue, in two worlds.
//!
//! The second world has ten times as many rows in every table as the first,
//! other tenants and other sites included. In both there are more rows than
//! every limit of a list. What a statement is meant to read is the same in
//! both: as many entries marked ready, as many inputs of a publication. A
//! case that marks every entry ready, or makes every member an owner, is one
//! where a statement is meant to stop long before the end of them.
//!
//! No use case makes such a world — a tenant has one site today — so the rows
//! are written here. Each case is the one in which its statement reads most.
//! It is checked for what it returned or changed, so that what was measured
//! is the case that it names, and it is undone, so that every case starts
//! from the same world.
//!
//! What is counted is the steps that SQLite reports for a statement, on the
//! SQLite that these tests are built with. What the platform counts as rows
//! read is another number, and is not measured here.

use std::collections::BTreeSet;
use std::rc::Rc;

use teigdeig_app::list::MAX_LISTED;
use teigdeig_app::ports::{Outcome, SqlValue};
use teigdeig_app::statements::{self, Scope, Sql};
use teigdeig_core::release::MAX_DOCUMENTS;

use crate::faults::Faults;
use crate::sqlite::SqliteDatabase;

/// The rows of one kind in the smaller world: more than a list holds.
const ROWS: u64 = 250;
/// The entries of the measured tenant that are marked ready, and the inputs
/// of the measured publication, in both worlds: fewer than a release takes,
/// so that the freezing of inputs cannot stop early.
const READY: u64 = 150;

/// The limit that a list binds.
const LIMIT: usize = MAX_LISTED + 1;

struct World {
    registry: SqliteDatabase,
    tenant_data: SqliteDatabase,
    /// One or ten.
    scale: u64,
}

impl World {
    fn database(&self, scope: Scope) -> &SqliteDatabase {
        match scope {
            Scope::Registry => &self.registry,
            Scope::TenantData => &self.tenant_data,
        }
    }

    /// The rows of one kind in this world.
    const fn rows(&self) -> u64 {
        ROWS * self.scale
    }
}

/// Writes one row for each `n` from 0 to `count - 1`.
fn fill(database: &SqliteDatabase, count: u64, insert: &str, select: &str) {
    let sql = format!(
        "WITH RECURSIVE numbers (n) AS (SELECT 0 UNION ALL SELECT n + 1 FROM numbers WHERE n + 1 < {count}) \
         INSERT INTO {insert} SELECT {select} FROM numbers"
    );
    database
        .raw(&sql)
        .unwrap_or_else(|error| panic!("{error}: {sql}"));
}

/// A world. The measured tenant is `t-00000`, its measured site `s-00000`,
/// its one owner `p-00000`. Identifiers are written so that what is measured
/// does not come first by chance: the publications of the other sites are
/// newer than those of the measured site, and the hostnames of other sites
/// come before its own in the order of the alphabet.
fn world(scale: u64) -> World {
    let faults = Rc::new(Faults::default());
    let world = World {
        registry: SqliteDatabase::new(Scope::Registry, Rc::clone(&faults)).unwrap(),
        tenant_data: SqliteDatabase::new(Scope::TenantData, faults).unwrap(),
        scale,
    };
    let rows = world.rows();

    let registry = &world.registry;
    fill(
        registry,
        rows,
        "principals (id, display_name, created_at_ms)",
        "printf('p-%05d', n), 'A principal', 0",
    );
    fill(
        registry,
        rows,
        "tenants (id, slug, name, state, placement, created_at_ms)",
        "printf('t-%05d', n), printf('slug-%05d', n), 'A tenant', 'active', 'shared', 0",
    );
    // The sites of the measured tenant, and one site of every other tenant.
    let site = "tenant_id, id, slug, name, created_at_ms";
    fill(
        registry,
        rows,
        &format!("sites ({site})"),
        "'t-00000', printf('s-%05d', n), printf('site-%05d', n), 'A site', 0",
    );
    fill(
        registry,
        rows - 1,
        &format!("sites ({site})"),
        "printf('t-%05d', n + 1), 's-00000', 'main', 'A site', 0",
    );
    // The members of the measured tenant, of whom one owns it; and the other
    // tenants, which that owner is a member of.
    let membership = "tenant_id, principal_id, role, created_at_ms";
    fill(
        registry,
        rows,
        &format!("memberships ({membership})"),
        "'t-00000', printf('p-%05d', n), CASE n WHEN 0 THEN 'owner' ELSE 'viewer' END, 0",
    );
    fill(
        registry,
        rows - 1,
        &format!("memberships ({membership})"),
        "printf('t-%05d', n + 1), 'p-00000', 'owner', 0",
    );
    let hostname = "hostname, tenant_id, site_id, created_at_ms";
    fill(
        registry,
        rows,
        &format!("hostnames ({hostname})"),
        "printf('own-%05d.example', n), 't-00000', 's-00000', 0",
    );
    fill(
        registry,
        rows,
        &format!("hostnames ({hostname})"),
        "printf('other-%05d.example', n), 't-00000', printf('s-%05d', 1 + n % 7), 0",
    );
    fill(
        registry,
        rows,
        &format!("hostnames ({hostname})"),
        "printf('far-%05d.example', n), printf('t-%05d', 1 + n % 7), 's-00000', 0",
    );

    let data = &world.tenant_data;
    // The entries of the measured tenant, of which `READY` are marked ready
    // in either world; and those of other tenants.
    let entry =
        "tenant_id, id, schema, slug, head_revision, ready_revision, created_at_ms, updated_at_ms";
    fill(
        data,
        rows,
        &format!("entries ({entry})"),
        &format!(
            "'t-00000', printf('e-%05d', n), 'article', printf('entry-%05d', n), 1, \
             CASE WHEN n < {READY} THEN 1 END, 0, 0"
        ),
    );
    fill(
        data,
        rows,
        &format!("entries ({entry})"),
        "printf('t-%05d', 1 + n % 7), printf('e-%05d', n), 'article', printf('entry-%05d', n), 1, 1, 0, 0",
    );
    data.raw(
        "INSERT INTO revisions (tenant_id, entry_id, number, schema_version, fields, author_id, created_at_ms) \
         SELECT tenant_id, id, 1, 1, '{}', 'p-00000', 0 FROM entries",
    )
    .unwrap();
    // The entry that the cases ask for has as many revisions as there are
    // rows of a kind.
    fill(
        data,
        rows - 1,
        "revisions (tenant_id, entry_id, number, schema_version, fields, author_id, created_at_ms)",
        "'t-00000', 'e-00000', n + 2, 1, '{}', 'p-00000', 0",
    );
    data.raw(&format!(
        "UPDATE entries SET head_revision = {rows} WHERE tenant_id = 't-00000' AND id = 'e-00000'"
    ))
    .unwrap();
    // Finished publications: of the measured site, then newer ones of other
    // sites of the tenant, and of other tenants.
    let publication = "tenant_id, id, site_id, kind, state, idempotency_key, release_id, manifest_sha256, \
                       manifest_bytes, requested_by, requested_at_ms, updated_at_ms";
    for (id, tenant, site) in [
        ("a", "'t-00000'", "'s-00000'"),
        ("b", "'t-00000'", "printf('s-%05d', 1 + n % 7)"),
        ("c", "printf('t-%05d', 1 + n % 7)", "'s-00000'"),
    ] {
        let key = format!("printf('{id}-%05d', n)");
        fill(
            data,
            rows,
            &format!("publications ({publication})"),
            &format!(
                "{tenant}, {key}, {site}, 'publish', 'published', {key}, printf('rel-{id}-%05d', n), 'x', 1, \
                 'p-00000', 0, 0"
            ),
        );
    }
    // The measured publication has `READY` inputs in either world. The other
    // inputs are of publications of other sites, and with them the inputs are
    // ten times as many in the larger world.
    let input = "tenant_id, publication_id, entry_id, revision, schema, slug";
    fill(
        data,
        READY,
        &format!("publication_inputs ({input})"),
        "'t-00000', 'a-00000', printf('e-%05d', n), 1, 'article', printf('entry-%05d', n)",
    );
    fill(
        data,
        (ROWS + READY) * scale - READY,
        &format!("publication_inputs ({input})"),
        &format!(
            "'t-00000', printf('b-%05d', n % {rows}), printf('e-%05d', n / {rows}), 1, 'article', \
             printf('entry-%05d', n / {rows})"
        ),
    );
    fill(
        data,
        rows,
        &format!("publication_inputs ({input})"),
        "printf('t-%05d', 1 + n % 7), printf('c-%05d', n), printf('e-%05d', n), 1, 'article', \
         printf('entry-%05d', n)",
    );
    // The releases of the measured site, of another one, and of other
    // tenants.
    let release = "tenant_id, id, site_id, publication_id, manifest_sha256, manifest_bytes, documents, \
                   created_at_ms";
    fill(
        data,
        rows,
        &format!("releases ({release})"),
        "'t-00000', printf('rel-a-%05d', n), 's-00000', printf('a-%05d', n), 'x', 1, 1, 0",
    );
    fill(
        data,
        rows,
        &format!("releases ({release})"),
        "'t-00000', printf('rel-b-%05d', n), 's-00001', printf('b-%05d', n), 'x', 1, 1, 0",
    );
    fill(
        data,
        rows,
        &format!("releases ({release})"),
        "printf('t-%05d', 1 + n % 7), printf('rel-c-%05d', n), 's-00000', printf('c-%05d', n), 'x', 1, 1, 0",
    );
    world
}

/// Fails unless a statement returned or changed what its case says.
type Answered = Box<dyn Fn(&Outcome, &SqliteDatabase)>;

/// One statement in the case in which it reads most.
struct Case {
    statement: &'static Sql,
    case: &'static str,
    /// What is written before, and undone with the case.
    before: Vec<String>,
    values: Vec<SqlValue>,
    answered: Answered,
}

fn changed(count: u64) -> Answered {
    Box::new(move |outcome, _| assert_eq!(outcome.changes, count, "changes"))
}

/// One statement changed one row, and then a query finds what it says.
fn changed_one_and(query: String, found: i64) -> Answered {
    Box::new(move |outcome, database| {
        assert_eq!(outcome.changes, 1, "changes");
        assert_eq!(database.number(&query).unwrap(), found, "{query}");
    })
}

/// So many rows, of which the first and the last hold these in a column.
fn returned(count: usize, column: &'static str, first: String, last: String) -> Answered {
    Box::new(move |outcome, _| {
        assert_eq!(outcome.rows.len(), count, "rows");
        let held = |at: usize| outcome.rows[at].text(column).unwrap().to_owned();
        assert_eq!((held(0), held(count - 1)), (first.clone(), last.clone()));
    })
}

fn one(column: &'static str, value: &str) -> Answered {
    returned(1, column, value.to_owned(), value.to_owned())
}

fn nothing() -> Answered {
    Box::new(|outcome, _| assert_eq!(outcome.rows.len(), 0, "rows"))
}

fn text(values: &[&str]) -> Vec<SqlValue> {
    values.iter().map(|value| (*value).into()).collect()
}

/// A publication of a site of the measured tenant, as a case needs it before
/// it begins.
fn publication(id: &str, site: &str, kind: &str, state: &str) -> String {
    format!(
        "INSERT INTO publications (tenant_id, id, site_id, kind, state, idempotency_key, release_id, \
         manifest_sha256, manifest_bytes, requested_by, requested_at_ms, updated_at_ms) \
         VALUES ('t-00000', '{id}', '{site}', '{kind}', '{state}', '{id}', 'rel-{id}', 'x', 1, 'p-00000', 0, 0)"
    )
}

fn cases(world: &World) -> Vec<Case> {
    use statements as sql;

    let rows = world.rows();
    let last = rows - 1;
    let last_principal = format!("p-{last:05}");
    // The number of the newest revision of the entry `e-00000`.
    let head = i64::try_from(rows).unwrap();
    let t = "t-00000";
    let s = "s-00000";
    let p = "p-00000";
    // The list of the newest and of the first of a kind.
    let newest = |kind: &str| {
        (
            format!("{kind}{last:05}"),
            format!("{kind}{:05}", rows - LIMIT as u64),
        )
    };
    let oldest = |kind: &str| (format!("{kind}{:05}", 0), format!("{kind}{:05}", LIMIT - 1));
    let list = |column, (first, last): (String, String)| returned(LIMIT, column, first, last);
    let with_limit = |values: &[&str]| {
        let mut values = text(values);
        values.push(LIMIT.into());
        values
    };
    let open = |site: &str, state: &str| vec![publication("z-open", site, "publish", state)];
    let state_of = |id: &str| {
        format!(
            "SELECT COUNT(*) FROM publications WHERE tenant_id = 't-00000' AND id = '{id}' AND state = "
        )
    };
    let every_entry_ready = "UPDATE entries SET ready_revision = 1 WHERE tenant_id = 't-00000'";
    let role_of_the_owner = "SELECT COUNT(*) FROM memberships WHERE tenant_id = 't-00000' AND principal_id = 'p-00000' AND role = ";

    let case = |statement, case, before, values, answered| Case {
        statement,
        case,
        before,
        values,
        answered,
    };
    let none = Vec::new;

    vec![
        // ------------------------------------------------------- the registry
        case(&sql::INSERT_PRINCIPAL, "a new principal", none(), vec!["p-new".into(), "New".into(), 0_i64.into()], changed(1)),
        case(&sql::PRINCIPAL, "the last principal", none(), text(&[&last_principal]), one("id", &last_principal)),
        case(&sql::TENANT_BY_SLUG, "a slug that is taken", none(), text(&["slug-00000"]), one("id", t)),
        case(
            &sql::INSERT_TENANT,
            "a free slug",
            none(),
            vec!["t-new".into(), "new".into(), "New".into(), "shared".into(), 0_i64.into()],
            changed(1),
        ),
        case(
            &sql::INSERT_SITE,
            "a free slug in a tenant with many sites",
            none(),
            vec![t.into(), "s-new".into(), "new".into(), "New".into(), 0_i64.into()],
            changed(1),
        ),
        case(
            &sql::INSERT_OWNER,
            "a new owner of a tenant with many members",
            vec!["INSERT INTO principals (id, display_name, created_at_ms) VALUES ('p-new', 'New', 0)".into()],
            vec![t.into(), "p-new".into(), 0_i64.into()],
            changed(1),
        ),
        case(&sql::TENANT, "the measured tenant", none(), text(&[t]), one("id", t)),
        case(&sql::SESSION, "the owner", none(), text(&[t, p]), one("role", "owner")),
        case(&sql::SITES, "more sites than a list holds", none(), with_limit(&[t]), list("id", oldest("s-"))),
        case(&sql::SITE, "the measured site", none(), text(&[t, s]), one("id", s)),
        case(&sql::MEMBERS, "more members than a list holds", none(), with_limit(&[t]), list("principal_id", oldest("p-"))),
        case(
            &sql::TENANTS_OF_PRINCIPAL,
            "a member of more tenants than a list holds",
            none(),
            with_limit(&[p]),
            list("tenant_id", oldest("t-")),
        ),
        case(
            &sql::SET_MEMBER,
            "the only owner made an editor, among members who are not owners",
            none(),
            vec![t.into(), p.into(), "editor".into(), 0_i64.into()],
            Box::new(move |outcome, database| {
                assert_eq!(outcome.changes, 0, "changes");
                assert_eq!(database.number(&format!("{role_of_the_owner}'owner'")).unwrap(), 1);
            }),
        ),
        case(
            &sql::SET_MEMBER,
            "an owner made an editor, when the last of the members owns too",
            vec![format!("UPDATE memberships SET role = 'owner' WHERE tenant_id = 't-00000' AND principal_id = '{last_principal}'")],
            vec![t.into(), p.into(), "editor".into(), 0_i64.into()],
            changed_one_and(format!("{role_of_the_owner}'editor'"), 1),
        ),
        case(
            &sql::SET_MEMBER,
            "an owner made an editor, when every member owns",
            vec!["UPDATE memberships SET role = 'owner' WHERE tenant_id = 't-00000'".into()],
            vec![t.into(), p.into(), "editor".into(), 0_i64.into()],
            changed_one_and(format!("{role_of_the_owner}'editor'"), 1),
        ),
        case(
            &sql::HOSTNAME,
            "a bound hostname",
            none(),
            text(&["own-00000.example"]),
            one("site_id", s),
        ),
        case(
            &sql::INSERT_HOSTNAME,
            "a free hostname for a site with many",
            none(),
            vec!["new.example".into(), t.into(), s.into(), 0_i64.into()],
            changed(1),
        ),
        case(
            &sql::HOSTNAMES_OF_SITE,
            "more hostnames than a list holds, after those of other sites",
            none(),
            with_limit(&[t, s]),
            returned(LIMIT, "hostname", "own-00000.example".into(), format!("own-{:05}.example", LIMIT - 1)),
        ),
        // ---------------------------------------------------- the tenant data
        case(
            &sql::INSERT_ENTRY,
            "a free slug",
            none(),
            vec![t.into(), "e-new".into(), "article".into(), "new".into(), 0_i64.into()],
            changed(1),
        ),
        case(
            &sql::INSERT_FIRST_REVISION,
            "of an entry that was inserted",
            vec!["INSERT INTO entries (tenant_id, id, schema, slug, head_revision, created_at_ms, updated_at_ms) \
                  VALUES ('t-00000', 'e-new', 'article', 'new', 1, 0, 0)"
                .into()],
            vec![t.into(), "e-new".into(), 1_i64.into(), "{}".into(), p.into(), 0_i64.into()],
            changed(1),
        ),
        case(&sql::ENTRY, "an entry", none(), text(&[t, "e-00000"]), one("id", "e-00000")),
        case(&sql::ENTRIES, "more entries than a list holds", none(), with_limit(&[t]), list("id", newest("e-"))),
        case(
            &sql::REVISION,
            "the newest revision of an entry with many",
            none(),
            vec![t.into(), "e-00000".into(), head.into()],
            Box::new(|outcome, _| assert_eq!(outcome.rows.len(), 1, "rows")),
        ),
        case(
            &sql::APPEND_REVISION,
            "on the newest revision of an entry with many",
            none(),
            vec![t.into(), "e-00000".into(), head.into(), 1_i64.into(), "{}".into(), p.into(), 0_i64.into()],
            changed(1),
        ),
        case(
            &sql::ADVANCE_HEAD,
            "from the newest revision",
            none(),
            vec![t.into(), "e-00000".into(), head.into(), 7_i64.into()],
            changed_one_and(
                "SELECT head_revision FROM entries WHERE tenant_id = 't-00000' AND id = 'e-00000'".into(),
                head + 1,
            ),
        ),
        case(
            &sql::MARK_READY,
            "the newest revision of an entry with many",
            none(),
            vec![t.into(), "e-00000".into(), head.into(), 7_i64.into()],
            changed(1),
        ),
        case(&sql::WITHDRAW, "an entry that is ready", none(), vec![t.into(), "e-00000".into(), 7_i64.into()], changed(1)),
        case(&sql::PUBLICATION, "a publication", none(), text(&[t, "a-00000"]), one("id", "a-00000")),
        case(
            &sql::PUBLICATION_BY_KEY,
            "a key of a site with many publications",
            none(),
            text(&[t, s, "a-00000"]),
            one("id", "a-00000"),
        ),
        case(&sql::OPEN_PUBLICATION, "a site with many publications and none open", none(), text(&[t, s]), nothing()),
        case(
            &sql::OPEN_PUBLICATION,
            "a site with many publications and one open",
            open(s, "building"),
            text(&[t, s]),
            one("id", "z-open"),
        ),
        case(
            &sql::PUBLICATIONS,
            "more publications than a list holds, older than those of other sites",
            none(),
            with_limit(&[t, s]),
            list("id", newest("a-")),
        ),
        case(
            &sql::INSERT_PUBLICATION,
            "a new key for a site with many publications and none open",
            none(),
            vec![
                t.into(),
                "z-new".into(),
                s.into(),
                "publish".into(),
                "a-new-key".into(),
                "rel-new".into(),
                p.into(),
                0_i64.into(),
                SqlValue::Null,
                SqlValue::Null,
            ],
            changed(1),
        ),
        case(
            &sql::FREEZE_INPUTS,
            "of a publication, with fewer entries ready than a release takes",
            open(s, "requested"),
            vec![t.into(), "z-open".into(), MAX_DOCUMENTS.into()],
            changed(READY),
        ),
        case(
            &sql::FREEZE_INPUTS,
            "of a going back, which freezes nothing",
            vec![publication("z-open", s, "reactivate", "requested")],
            vec![t.into(), "z-open".into(), MAX_DOCUMENTS.into()],
            changed(0),
        ),
        case(
            &sql::FREEZE_INPUTS,
            "of a publication, when every entry is ready",
            vec![publication("z-open", s, "publish", "requested"), every_entry_ready.into()],
            vec![t.into(), "z-open".into(), MAX_DOCUMENTS.into()],
            changed(u64::try_from(MAX_DOCUMENTS).unwrap()),
        ),
        case(
            &sql::FREEZE_INPUTS,
            "of a going back, when every entry is ready",
            vec![publication("z-open", s, "reactivate", "requested"), every_entry_ready.into()],
            vec![t.into(), "z-open".into(), MAX_DOCUMENTS.into()],
            changed(0),
        ),
        case(
            &sql::INPUT_TOTALS,
            "of the measured publication",
            none(),
            text(&[t, "a-00000"]),
            Box::new(|outcome, _| assert_eq!(outcome.rows[0].integer("inputs").unwrap(), 150)),
        ),
        case(
            &sql::INPUTS,
            "of the measured publication",
            none(),
            vec![t.into(), "a-00000".into(), MAX_DOCUMENTS.into()],
            returned(150, "slug", "entry-00000".into(), "entry-00149".into()),
        ),
        case(
            &sql::SET_STATE,
            "from the state that it is in",
            open(s, "requested"),
            vec![t.into(), "z-open".into(), "requested".into(), "validating".into(), 7_i64.into()],
            changed_one_and(format!("{}'validating'", state_of("z-open")), 1),
        ),
        case(
            &sql::SET_BUILT,
            "of a publication that is building",
            open(s, "building"),
            vec![t.into(), "z-open".into(), "y".into(), 2_i64.into(), 7_i64.into()],
            changed_one_and(format!("{}'uploading'", state_of("z-open")), 1),
        ),
        case(
            &sql::FAIL,
            "of a publication that is verifying",
            open(s, "verifying"),
            vec![t.into(), "z-open".into(), "verifying".into(), "code".into(), "detail".into(), 7_i64.into()],
            changed_one_and(format!("{}'failed'", state_of("z-open")), 1),
        ),
        case(
            &sql::ABANDON,
            "of a publication that has not reached activation",
            open(s, "uploading"),
            vec![t.into(), "z-open".into(), "detail".into(), 7_i64.into()],
            changed_one_and(format!("{}'failed'", state_of("z-open")), 1),
        ),
        case(
            &sql::INSERT_RELEASE,
            "of the measured publication, whose release is not recorded yet",
            vec![
                "DELETE FROM releases WHERE tenant_id = 't-00000' AND id = 'rel-a-00000'".into(),
                "UPDATE publications SET state = 'activating' WHERE tenant_id = 't-00000' AND id = 'a-00000'".into(),
            ],
            vec![t.into(), "a-00000".into(), 7_i64.into()],
            changed_one_and(
                "SELECT documents FROM releases WHERE tenant_id = 't-00000' AND publication_id = 'a-00000'".into(),
                151,
            ),
        ),
        case(
            &sql::SET_PUBLISHED,
            "of a publication that is activating",
            open(s, "activating"),
            vec![t.into(), "z-open".into(), 7_i64.into()],
            changed_one_and(format!("{}'published'", state_of("z-open")), 1),
        ),
        case(&sql::RELEASE, "a release", none(), text(&[t, "rel-a-00000"]), one("id", "rel-a-00000")),
        case(&sql::RELEASES, "more releases than a list holds", none(), with_limit(&[t, s]), list("id", newest("rel-a-"))),
    ]
}

/// The steps of a case in a world. The world is afterwards as it was.
fn measure(world: &World, case: &Case) -> u64 {
    let database = world.database(case.statement.scope());
    database.raw("SAVEPOINT measured").unwrap();
    for sql in &case.before {
        database
            .raw(sql)
            .unwrap_or_else(|error| panic!("{error}: {sql}"));
    }
    let (outcome, steps) = database
        .run_counted(case.statement.text(), &case.values)
        .unwrap_or_else(|error| panic!("{}: {error}", case.statement.name()));
    (case.answered)(&outcome, database);
    database
        .raw("ROLLBACK TO measured; RELEASE measured")
        .unwrap();
    steps
}

fn count(database: &SqliteDatabase, table: &str) -> i64 {
    database
        .number(&format!("SELECT COUNT(*) FROM \"{table}\""))
        .unwrap()
}

#[test]
fn the_larger_world_has_ten_times_as_many_rows_in_every_table() {
    let (smaller, larger) = (world(1), world(10));
    for scope in [Scope::Registry, Scope::TenantData] {
        let (small, large) = (smaller.database(scope), larger.database(scope));
        for table in small.tables().unwrap() {
            let (few, many) = (count(small, &table), count(large, &table));
            assert!(few > 0 && many >= 10 * few, "{table}: {few} and {many}");
        }
    }
}

/// A statement of the catalogue takes at most a tenth more steps where there
/// is ten times as much, and there is no statement that is not measured.
#[test]
fn no_statement_takes_more_steps_where_there_is_more() {
    let (smaller, larger) = (world(1), world(10));
    let (in_smaller, in_larger) = (cases(&smaller), cases(&larger));

    let measured: BTreeSet<&str> = in_smaller
        .iter()
        .map(|case| case.statement.name())
        .collect();
    let all: BTreeSet<&str> = statements::ALL
        .iter()
        .map(|statement| statement.name())
        .collect();
    let never: Vec<_> = all.difference(&measured).collect();
    assert!(
        never.is_empty(),
        "statements that are not measured: {never:?}"
    );

    let mut grown = Vec::new();
    for (small, large) in in_smaller.iter().zip(&in_larger) {
        let (few, many) = (measure(&smaller, small), measure(&larger, large));
        println!(
            "{:24} {few:>7} {many:>7}  {}",
            small.statement.name(),
            small.case
        );
        if many * 10 > few * 11 {
            grown.push(format!(
                "{}: {few} steps, then {many}: {}",
                small.statement.name(),
                small.case
            ));
        }
    }
    assert!(
        grown.is_empty(),
        "statements that take more steps where there is more:\n{}",
        grown.join("\n")
    );
}
