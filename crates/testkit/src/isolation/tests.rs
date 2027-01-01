use std::collections::BTreeMap;

use teigdeig_app::authoring;
use teigdeig_app::control::{self, ReservedHostnames};
use teigdeig_app::error::{AppError, Conflict};
use teigdeig_app::ports::SqlValue;
use teigdeig_app::publishing::{self, PublicationRequest};
use teigdeig_app::registry::HostRecord;
use teigdeig_core::authz::{Refusal, Role};
use teigdeig_core::hostname::Hostname;
use teigdeig_core::id::TenantId;
use teigdeig_core::time::Timestamp;

use crate::faults::FaultMode;
use crate::fixture::{Parcel, Stage, article_fields, key};
use crate::run;
use crate::sqlite::{Executed, SqliteDatabase};

const NOT_FOUND: AppError = AppError::Refused(Refusal::NotFound);

/// Two tenants that both wrote and published.
fn two_parcels(stage: &Stage) -> (Parcel, Parcel) {
    let north = stage.parcel("north");
    let south = stage.parcel("south");
    for (parcel, title) in [
        (&north, "Bread of the north"),
        (&south, "Bread of the south"),
    ] {
        let owner = stage.owner(parcel);
        stage.ready_article(&owner, "bread", title);
        stage.publish(&owner, parcel, "first");
    }
    (north, south)
}

/// One more round of everything that a tenant does.
fn work(stage: &Stage, parcel: &Parcel, round: &str) {
    let owner = stage.owner(parcel);
    stage.member(parcel, Role::Editor);
    let entry = stage.ready_article(&owner, &format!("news-{round}"), &format!("News {round}"));
    let second = stage.revise(&owner, entry, 1, &format!("More news {round}"));
    stage.ready(&owner, entry, Some(second));
    let published = stage.publish(&owner, parcel, &format!("work-{round}"));
    stage
        .request(
            &owner,
            parcel,
            PublicationRequest::Reactivate(published.release),
            &format!("again-{round}"),
        )
        .unwrap();
    run(authoring::entries(&owner)).unwrap();
    run(authoring::entry(&owner, entry, Some(1))).unwrap();
    run(publishing::releases(&owner, parcel.site.id)).unwrap();
    run(publishing::publications(&owner, parcel.site.id)).unwrap();
    run(publishing::publication(&owner, published.id)).unwrap();
    run(control::overview(&owner)).unwrap();
    run(control::members(&owner)).unwrap();
}

#[test]
fn a_member_of_one_tenant_has_no_session_for_another() {
    let stage = Stage::new();
    let (north, south) = two_parcels(&stage);
    assert_eq!(
        stage.try_session(north.owner, south.tenant.id).unwrap_err(),
        NOT_FOUND
    );
    // The answer is the one for a tenant that does not exist at all.
    let nowhere = TenantId::from_parts(Timestamp::EPOCH, 77);
    assert_eq!(
        stage.try_session(north.owner, nowhere).unwrap_err(),
        NOT_FOUND
    );
    // And it costs the same: one statement, the same one, whichever of
    // the two is true. What a caller cannot read in the answer cannot be
    // read in the work that the answer took either.
    let asked = |tenant: TenantId| {
        stage.world.registry.take_executed();
        stage.world.faults.take_log();
        assert_eq!(
            stage.try_session(north.owner, tenant).unwrap_err(),
            NOT_FOUND
        );
        let names: Vec<&str> = stage
            .world
            .registry
            .take_executed()
            .iter()
            .map(|executed| executed.name)
            .collect();
        (names, stage.world.faults.take_log())
    };
    let foreign = asked(south.tenant.id);
    assert_eq!(foreign, asked(nowhere));
    assert_eq!(foreign.0, ["SESSION"]);
    // A member is found with that one statement too.
    stage.world.registry.take_executed();
    stage.session(north.owner, north.tenant.id);
    let names: Vec<&str> = stage
        .world
        .registry
        .take_executed()
        .iter()
        .map(|executed| executed.name)
        .collect();
    assert_eq!(names, ["SESSION"]);
    // An operator is no member of any tenant.
    assert_eq!(
        stage
            .try_session(stage.operator().principal(), north.tenant.id)
            .unwrap_err(),
        NOT_FOUND
    );
}

#[test]
fn the_identifiers_of_another_tenant_find_nothing() {
    let stage = Stage::new();
    let (north, south) = two_parcels(&stage);
    let world = &*stage.world;
    let theirs = stage.owner(&south);
    let their_entry = run(authoring::entries(&theirs)).unwrap().items.remove(0);
    let their_publication = run(publishing::publications(&theirs, south.site.id))
        .unwrap()
        .items
        .remove(0);
    let their_release = run(publishing::releases(&theirs, south.site.id))
        .unwrap()
        .items
        .remove(0);

    let before = (world.tenant_data.dump().unwrap(), world.bucket.snapshot());
    let me = stage.owner(&north);

    assert_eq!(
        run(authoring::entry(&me, their_entry.id, None)).unwrap_err(),
        NOT_FOUND
    );
    assert_eq!(
        run(authoring::save_revision(
            &me,
            their_entry.id,
            1,
            &article_fields("Mine now")
        ))
        .unwrap_err(),
        NOT_FOUND
    );
    assert_eq!(
        run(authoring::mark_ready(&me, their_entry.id, None)).unwrap_err(),
        NOT_FOUND
    );
    assert_eq!(
        run(authoring::mark_ready(&me, their_entry.id, Some(1))).unwrap_err(),
        NOT_FOUND
    );
    assert_eq!(
        run(publishing::publication(&me, their_publication.id)).unwrap_err(),
        NOT_FOUND
    );
    assert_eq!(
        run(publishing::abandon(&me, their_publication.id)).unwrap_err(),
        NOT_FOUND
    );
    assert_eq!(
        run(publishing::releases(&me, south.site.id)).unwrap_err(),
        NOT_FOUND
    );
    assert_eq!(
        run(publishing::publications(&me, south.site.id)).unwrap_err(),
        NOT_FOUND
    );
    assert_eq!(
        run(publishing::request(
            &me,
            south.site.id,
            PublicationRequest::Publish,
            key("raid")
        ))
        .unwrap_err(),
        NOT_FOUND
    );
    // A release of another tenant cannot be served on one's own site.
    let borrowed = run(publishing::request(
        &me,
        north.site.id,
        PublicationRequest::Reactivate(their_release.id),
        key("borrow"),
    ))
    .unwrap_err();
    assert!(matches!(borrowed, AppError::Invalid(_)), "{borrowed:?}");

    // And none of it changed anything.
    assert_eq!(
        before,
        (world.tenant_data.dump().unwrap(), world.bucket.snapshot())
    );
}

#[test]
fn the_same_slug_in_two_tenants_is_two_entries() {
    let stage = Stage::new();
    let (north, south) = two_parcels(&stage);
    let path = "/content/v0/entries/article/bread.json";
    let northern = stage.get(north.host.as_str(), path).unwrap();
    let southern = stage.get(south.host.as_str(), path).unwrap();
    assert!(northern.contains("Bread of the north"), "{northern}");
    assert!(southern.contains("Bread of the south"), "{southern}");
    assert!(!northern.contains("south") && !southern.contains("north"));
}

#[test]
fn every_statement_on_tenant_data_carries_the_tenant_of_its_session() {
    let stage = Stage::new();
    let (north, south) = two_parcels(&stage);
    stage.world.tenant_data.take_executed();
    for parcel in [&north, &south, &north] {
        work(
            &stage,
            parcel,
            &format!("r{}", stage.pointer(parcel).generation),
        );
        let executed = stage.world.tenant_data.take_executed();
        assert!(
            executed.len() > 20,
            "the round ran {} statements",
            executed.len()
        );
        let tenant = SqlValue::Text(parcel.tenant.id.to_string());
        for statement in executed {
            assert_eq!(
                statement.values.first(),
                Some(&tenant),
                "{}",
                statement.name
            );
        }
    }
}

#[test]
fn the_work_of_one_tenant_changes_nothing_of_another() {
    let stage = Stage::new();
    let (north, south) = two_parcels(&stage);
    let northern = north.tenant.id.to_string();
    let rows_of_north = |stage: &Stage| -> Vec<String> {
        let world = &stage.world;
        let mut rows = world.registry.dump().unwrap();
        rows.extend(world.tenant_data.dump().unwrap());
        rows.retain(|row| row.contains(&northern));
        rows
    };
    let objects_of_north = |stage: &Stage| {
        let mut objects = stage.world.bucket.snapshot();
        objects.retain(|key, body| {
            key.contains(&northern) || String::from_utf8_lossy(body).contains(&northern)
        });
        objects
    };

    let before = (
        rows_of_north(&stage),
        objects_of_north(&stage),
        stage.public(&north),
    );
    assert!(!before.0.is_empty() && !before.1.is_empty() && !before.2.is_empty());
    work(&stage, &south, "one");
    work(&stage, &south, "two");
    assert_eq!(
        before,
        (
            rows_of_north(&stage),
            objects_of_north(&stage),
            stage.public(&north)
        )
    );
}

#[test]
fn everything_in_the_bucket_lies_under_a_tenant_or_is_a_binding() {
    let stage = Stage::new();
    let (north, south) = two_parcels(&stage);
    work(&stage, &north, "one");
    work(&stage, &south, "one");
    let tenants = [north.tenant.id.to_string(), south.tenant.id.to_string()];
    for (key, body) in stage.world.bucket.snapshot() {
        let text = String::from_utf8_lossy(&body).into_owned();
        if key.starts_with("v1/hosts/") {
            continue;
        }
        let owner: Vec<_> = tenants
            .iter()
            .filter(|tenant| key.starts_with(&format!("v1/tenants/{tenant}/")))
            .collect();
        assert_eq!(owner.len(), 1, "{key} lies under no tenant");
        // An object of one tenant never names the other.
        let other = tenants
            .iter()
            .find(|tenant| !owner.contains(tenant))
            .unwrap();
        assert!(
            !text.contains(other.as_str()) && !key.contains(other.as_str()),
            "{key}"
        );
    }
}

#[test]
fn a_hostname_serves_the_site_that_it_is_bound_to_and_no_other() {
    let stage = Stage::new();
    let (north, south) = two_parcels(&stage);
    work(&stage, &south, "one");

    // What only the south has is not on the north's hostname.
    let path = "/content/v0/entries/article/news-one.json";
    assert!(stage.get(south.host.as_str(), path).is_some());
    assert_eq!(stage.get(north.host.as_str(), path), None);
    assert_eq!(
        stage.get("www.nobody.example", "/content/v0/index.json"),
        None
    );

    // A hostname that is held cannot be bound to the site of another.
    let taken = run(control::bind_hostname(
        &stage.operator(),
        &ReservedHostnames::default(),
        HostRecord {
            hostname: north.host.clone(),
            tenant: south.tenant.id,
            site: south.site.id,
        },
    ))
    .unwrap_err();
    assert_eq!(taken, AppError::Conflict(Conflict::HostnameTaken));
    assert!(
        stage
            .get(
                north.host.as_str(),
                "/content/v0/entries/article/bread.json"
            )
            .unwrap()
            .contains("north")
    );

    // A site is named by its tenant and its identifier together.
    let fresh = Hostname::parse("fresh.example").unwrap();
    let crossed = run(control::bind_hostname(
        &stage.operator(),
        &ReservedHostnames::default(),
        HostRecord {
            hostname: fresh.clone(),
            tenant: north.tenant.id,
            site: south.site.id,
        },
    ))
    .unwrap_err();
    assert!(
        matches!(&crossed, AppError::Invalid(problems) if problems.contains_key("site")),
        "{crossed:?}"
    );
    assert_eq!(stage.get(fresh.as_str(), "/content/v0/index.json"), None);
}

#[test]
fn a_reserved_hostname_cannot_be_bound() {
    let stage = Stage::new();
    let north = stage.parcel("north");
    let reserved = ReservedHostnames {
        exact: vec![Hostname::parse("studio.teigdeig.example").unwrap()],
        suffixes: vec![Hostname::parse("sites.teigdeig.example").unwrap()],
    };
    for name in [
        "studio.teigdeig.example",
        "north.sites.teigdeig.example",
        "a.b.sites.teigdeig.example",
    ] {
        let refused = run(control::bind_hostname(
            &stage.operator(),
            &reserved,
            HostRecord {
                hostname: Hostname::parse(name).unwrap(),
                tenant: north.tenant.id,
                site: north.site.id,
            },
        ))
        .unwrap_err();
        assert!(
            matches!(refused, AppError::Invalid(_)),
            "{name}: {refused:?}"
        );
    }
    // A name that only looks alike is free.
    run(control::bind_hostname(
        &stage.operator(),
        &reserved,
        HostRecord {
            hostname: Hostname::parse("notsites.teigdeig.example").unwrap(),
            tenant: north.tenant.id,
            site: north.site.id,
        },
    ))
    .unwrap();
}

// -------------------------------------------------------- the foreign keys

/// What the tries of the foreign keys refer to: rows of one tenant, of
/// another, and rows that are made for a try.
struct Rows {
    tenant: String,
    site: String,
    other_site: String,
    bread: String,
    other_bread: String,
    publication: String,
    other_publication: String,
    /// Entries that no publication has as an input yet.
    rolls: String,
    cake: String,
    member: String,
    newcomer: String,
}

/// One foreign key as its migration makes it, with its try. A key is written
/// here with the insert that tries it, so that a key that a migration adds
/// cannot be listed and not tried.
struct Key {
    /// A table and its columns, and the table and columns that they refer to.
    written: &'static str,
    /// An insert into that table which refers to what it is given.
    insert: fn(&Rows, &str) -> String,
    /// A reference that must be refused: a row of the other tenant, which
    /// exists, or a row that is not there.
    elsewhere: fn(&Rows) -> &str,
    /// The same kind of reference, to a row that it may name.
    here: fn(&Rows) -> &str,
}

// A key of one column refers to a row by its identifier alone, so there is no
// second column that could name another tenant: a site belongs to the tenant
// that it names, and a membership is what makes a principal a member of a
// tenant, because a principal belongs to none. What can be wrong is a row
// that is not there.
const REGISTRY_KEYS: [Key; 4] = [
    Key {
        written: "hostnames (tenant_id, site_id) -> sites (tenant_id, id)",
        insert: |rows, site| {
            format!(
                "INSERT INTO hostnames (hostname, tenant_id, site_id, created_at_ms) \
                 VALUES ('more.north.example', '{}', '{site}', 0)",
                rows.tenant
            )
        },
        elsewhere: |rows| &rows.other_site,
        here: |rows| &rows.site,
    },
    Key {
        written: "memberships (principal_id) -> principals (id)",
        insert: |rows, principal| {
            format!(
                "INSERT INTO memberships (tenant_id, principal_id, role, created_at_ms) \
                 VALUES ('{}', '{principal}', 'viewer', 0)",
                rows.tenant
            )
        },
        elsewhere: |_| "pri_nobody",
        here: |rows| &rows.newcomer,
    },
    Key {
        written: "memberships (tenant_id) -> tenants (id)",
        insert: |rows, tenant| {
            format!(
                "INSERT INTO memberships (tenant_id, principal_id, role, created_at_ms) \
                 VALUES ('{tenant}', '{}', 'viewer', 0)",
                rows.member
            )
        },
        elsewhere: |_| "ten_nobody",
        here: |rows| &rows.tenant,
    },
    Key {
        written: "sites (tenant_id) -> tenants (id)",
        insert: |_, tenant| {
            format!(
                "INSERT INTO sites (tenant_id, id, slug, name, created_at_ms) \
                 VALUES ('{tenant}', 'sit_x', 'second', 'Second', 0)"
            )
        },
        elsewhere: |_| "ten_nobody",
        here: |rows| &rows.tenant,
    },
];

// A key that carries the tenant: the reference crosses to the other tenant's
// row, which exists.
const TENANT_DATA_KEYS: [Key; 4] = [
    Key {
        written: "publication_inputs (tenant_id, entry_id, revision) -> revisions (tenant_id, entry_id, number)",
        insert: |rows, entry| {
            format!(
                "INSERT INTO publication_inputs (tenant_id, publication_id, entry_id, revision, \
                 schema, slug) VALUES ('{}', '{}', '{entry}', 1, 'article', 'other')",
                rows.tenant, rows.publication
            )
        },
        elsewhere: |rows| &rows.other_bread,
        here: |rows| &rows.cake,
    },
    Key {
        written: "publication_inputs (tenant_id, publication_id) -> publications (tenant_id, id)",
        insert: |rows, publication| {
            format!(
                "INSERT INTO publication_inputs (tenant_id, publication_id, entry_id, revision, \
                 schema, slug) VALUES ('{}', '{publication}', '{}', 1, 'article', 'rolls')",
                rows.tenant, rows.rolls
            )
        },
        elsewhere: |rows| &rows.other_publication,
        here: |rows| &rows.publication,
    },
    Key {
        written: "releases (tenant_id, publication_id) -> publications (tenant_id, id)",
        insert: |rows, publication| {
            format!(
                "INSERT INTO releases (tenant_id, id, site_id, publication_id, manifest_sha256, \
                 manifest_bytes, documents, created_at_ms) VALUES ('{}', 'rel_x', '{}', \
                 '{publication}', 'x', 1, 1, 0)",
                rows.tenant, rows.site
            )
        },
        elsewhere: |rows| &rows.other_publication,
        here: |rows| &rows.publication,
    },
    Key {
        written: "revisions (tenant_id, entry_id) -> entries (tenant_id, id)",
        insert: |rows, entry| {
            format!(
                "INSERT INTO revisions (tenant_id, entry_id, number, schema_version, fields, \
                 author_id, created_at_ms) VALUES ('{}', '{entry}', 2, 1, '{{}}', 'x', 0)",
                rows.tenant
            )
        },
        elsewhere: |rows| &rows.other_bread,
        here: |rows| &rows.bread,
    },
];

/// The foreign keys that a database has, as it says itself: each with the
/// table that it is of and its number there.
fn foreign_keys(database: &SqliteDatabase) -> BTreeMap<(String, i64), String> {
    let found = database
        .run_text(
            "SELECT t.name AS child, k.id AS id, k.\"table\" AS parent, \
             k.\"from\" AS taken, k.\"to\" AS referred \
             FROM sqlite_master t, pragma_foreign_key_list(t.name) k \
             WHERE t.type = 'table' ORDER BY t.name, k.id, k.seq",
            &[],
        )
        .unwrap();
    // A key of several columns is one row for each column.
    let mut keys = BTreeMap::<(String, i64), (String, Vec<String>, Vec<String>)>::new();
    for row in &found.rows {
        let text = |column| row.text(column).unwrap().to_owned();
        let key = keys
            .entry((text("child"), row.integer("id").unwrap()))
            .or_insert_with(|| (text("parent"), Vec::new(), Vec::new()));
        key.1.push(text("taken"));
        key.2.push(text("referred"));
    }
    keys.into_iter()
        .map(|((child, id), (parent, taken, referred))| {
            let written = format!(
                "{child} ({}) -> {parent} ({})",
                taken.join(", "),
                referred.join(", ")
            );
            ((child, id), written)
        })
        .collect()
}

/// The foreign keys that an insert breaks, as the database names them. The
/// insert is undone.
fn broken_by(database: &SqliteDatabase, insert: &str) -> Vec<String> {
    database
        .raw("SAVEPOINT tried; PRAGMA defer_foreign_keys = ON;")
        .unwrap();
    database.raw(insert).unwrap();
    let keys = foreign_keys(database);
    let broken = database
        .run_text(
            "SELECT \"table\" AS child, fkid FROM pragma_foreign_key_check",
            &[],
        )
        .unwrap()
        .rows
        .iter()
        .map(|row| {
            let child = row.text("child").unwrap().to_owned();
            keys[&(child, row.integer("fkid").unwrap())].clone()
        })
        .collect();
    database.raw("ROLLBACK TO tried; RELEASE tried;").unwrap();
    broken
}

#[test]
fn the_foreign_keys_are_the_ones_written_here() {
    let stage = Stage::new();
    for (database, listed) in [
        (&stage.world.registry, &REGISTRY_KEYS),
        (&stage.world.tenant_data, &TENANT_DATA_KEYS),
    ] {
        let mut found: Vec<String> = foreign_keys(database).into_values().collect();
        found.sort_unstable();
        let written: Vec<&str> = listed.iter().map(|key| key.written).collect();
        assert_eq!(found, written);
    }
}

/// Each key is tried with two inserts that differ only in what they refer to:
/// the one that refers elsewhere is refused as a foreign key, and breaks that
/// key and no other; the one that refers here is accepted. The refused one
/// comes first, so that it cannot be refused for colliding with the accepted
/// one.
#[test]
fn a_row_of_one_tenant_cannot_reference_a_row_of_another() {
    let stage = Stage::new();
    let (north, south) = two_parcels(&stage);
    let entry_of = |parcel: &Parcel| {
        run(authoring::entries(&stage.owner(parcel))).unwrap().items[0]
            .id
            .to_string()
    };
    let publication_of = |parcel: &Parcel| {
        run(publishing::publications(
            &stage.owner(parcel),
            parcel.site.id,
        ))
        .unwrap()
        .items[0]
            .id
            .to_string()
    };
    let (bread, other_bread) = (entry_of(&north), entry_of(&south));
    let (publication, other_publication) = (publication_of(&north), publication_of(&south));
    let owner = stage.owner(&north);
    let rows = Rows {
        tenant: north.tenant.id.to_string(),
        site: north.site.id.to_string(),
        other_site: south.site.id.to_string(),
        bread,
        other_bread,
        publication,
        other_publication,
        rolls: stage.article(&owner, "rolls", "Rolls").entry.id.to_string(),
        cake: stage.article(&owner, "cake", "Cake").entry.id.to_string(),
        member: stage.principal("A member").to_string(),
        newcomer: stage.principal("A newcomer").to_string(),
    };

    for (database, listed) in [
        (&stage.world.registry, &REGISTRY_KEYS),
        (&stage.world.tenant_data, &TENANT_DATA_KEYS),
    ] {
        for key in listed {
            let refused = (key.insert)(&rows, (key.elsewhere)(&rows));
            let error = database
                .raw(&refused)
                .expect_err(&format!("{}: accepted: {refused}", key.written));
            assert!(
                error.to_string().contains("FOREIGN KEY constraint failed"),
                "{}: {error}: {refused}",
                key.written
            );
            assert_eq!(broken_by(database, &refused), [key.written], "{refused}");
            let accepted = (key.insert)(&rows, (key.here)(&rows));
            database
                .raw(&accepted)
                .unwrap_or_else(|error| panic!("{}: {error}: {accepted}", key.written));
        }
    }
}

// ------------------------------------------------- one tenant, whatever else is stored

/// The text of a statement of the catalogue.
fn text_of(name: &str) -> String {
    teigdeig_app::statements::ALL
        .iter()
        .find(|statement| statement.name() == name)
        .unwrap_or_else(|| panic!("{name} is not in the catalogue"))
        .text()
        .to_owned()
}

/// What a statement answered: its rows and how many rows it changed, or
/// that the database refused it. What a refusal says may name the row that
/// was in the way; that it was refused is what the statement's caller sees.
type Answered = Result<(Vec<teigdeig_app::ports::Row>, u64), String>;

fn answer_of(world: &crate::world::World, text: &str, values: &[SqlValue]) -> Answered {
    world
        .tenant_data
        .run_text(text, values)
        .map(|outcome| (outcome.rows, outcome.changes))
        .map_err(|_| "refused".to_owned())
}

/// The values of a recorded statement, for another tenant.
fn for_tenant(executed: &Executed, from: &str, to: &str) -> Vec<SqlValue> {
    let mut values = executed.values.clone();
    assert_eq!(
        values.first(),
        Some(&SqlValue::Text(from.to_owned())),
        "{} does not bind its tenant first",
        executed.name
    );
    values[0] = SqlValue::Text(to.to_owned());
    values
}

/// The rows of one tenant, with the tenant's identifier taken out, so that
/// the rows of two tenants can be compared.
fn rows_of(world: &crate::world::World, tenant: &str) -> Vec<String> {
    let mut rows = world.tenant_data.dump().unwrap();
    rows.retain(|row| row.contains(tenant));
    rows.iter()
        .map(|row| row.replace(tenant, "<tenant>"))
        .collect()
}

/// A round of everything that a tenant does to its data, recorded: every
/// statement that ran, with its values, in order.
fn recorded_journey() -> (String, Vec<Executed>) {
    let stage = Stage::new();
    let north = stage.parcel("north");
    stage.world.tenant_data.take_executed();
    work(&stage, &north, "one");
    let owner = stage.owner(&north);
    // A withdrawal, a conflict and a publication that is given up belong
    // to a round too.
    let extra = stage.ready_article(&owner, "extra", "Extra");
    stage.ready(&owner, extra, None);
    assert!(
        run(authoring::save_revision(
            &owner,
            extra,
            1,
            &article_fields("Extra, again")
        ))
        .is_ok()
    );
    stage.ready(&owner, extra, Some(2));
    stage
        .world
        .faults
        .arm_named("bucket.create", FaultMode::Before);
    assert!(stage.try_publish(&owner, &north, "stuck").is_err());
    assert!(stage.world.faults.disarm());
    // Another request meets the publication that stopped.
    assert!(matches!(
        stage.try_publish(&owner, &north, "blocked"),
        Err(AppError::Conflict(Conflict::PublicationInProgress { .. }))
    ));
    let mut all = run(publishing::publications(&owner, north.site.id))
        .unwrap()
        .items;
    let stuck = all.remove(0);
    run(publishing::abandon(&owner, stuck.id)).unwrap();
    // And a publication fails: the release that it is to serve again is
    // damaged.
    let published = all
        .iter()
        .find(|publication| publication.manifest.is_some())
        .expect("a publication that made a release");
    let manifest =
        teigdeig_core::release::keys::manifest(north.tenant.id, north.site.id, published.release);
    stage.world.bucket.tamper(&manifest, Some(b"{}".to_vec()));
    let failed = stage
        .request(
            &owner,
            &north,
            PublicationRequest::Reactivate(published.release),
            "damaged",
        )
        .unwrap();
    assert!(failed.publication.failure.is_some());
    (
        north.tenant.id.to_string(),
        stage.world.tenant_data.take_executed(),
    )
}

/// Runs a recorded journey of one tenant twice — once in a database where
/// the tenant is alone, once in a database where it has neighbours — and
/// returns everything in which the two runs differ. `text` gives the SQL of
/// a statement by its name.
///
/// The neighbours are twins of the tenant: they hold rows with the *same*
/// identifiers and the same content, under their own tenant identifier. A
/// statement that finds or changes a row for any other reason than the
/// tenant that it was given finds or changes a twin's row as well. There
/// are three, because a statement can tell tenants apart in more than one
/// way:
///
/// - One **keeps step**: every statement is run for it right after it was
///   run for the tenant. Whenever a statement of the tenant runs, this twin
///   is in the state that the tenant was in just before: a statement
///   without the tenant in its condition changes two rows, or reads two.
/// - One is **finished**: it made the whole journey before the tenant
///   began. Its rows are those that the tenant will have at the end.
/// - One is **in the middle**: it made the journey up to the publication
///   that stopped, and has a publication that is not finished. A condition
///   such as "the site has no publication in progress" that forgot the
///   tenant is false because of it.
///
/// The identifiers of the first two sort before and after the tenant's, so
/// that a comparison of tenants in either direction includes one of them.
fn differences(
    northern: &str,
    recorded: &[Executed],
    text: &dyn Fn(&str) -> String,
) -> Vec<String> {
    // "ten_0…" sorts before every identifier that the clock of a world
    // makes, and "ten_7…" after.
    let finished = TenantId::from_parts(Timestamp::EPOCH, 4242).to_string();
    let in_step = "ten_7zzzzzzzzzzzzzzzzzzzzzzzzz".to_owned();
    assert!(TenantId::parse(&in_step).is_ok());
    let in_the_middle = TenantId::from_parts(Timestamp::EPOCH, 4243).to_string();
    assert!(finished.as_str() < northern && northern < in_step.as_str());

    let alone = crate::world::World::new().unwrap();
    let beside = crate::world::World::new().unwrap();
    // The statements of the catalogue, as they are, make the neighbours.
    let middle = recorded
        .iter()
        .position(|executed| executed.name == "ABANDON")
        .expect("the journey gives a publication up");
    for (neighbour, part) in [(&finished, recorded), (&in_the_middle, &recorded[..middle])] {
        for executed in part {
            let values = for_tenant(executed, northern, neighbour);
            answer_of(&beside, &text_of(executed.name), &values)
                .unwrap_or_else(|_| panic!("{} is refused for a neighbour", executed.name));
        }
    }
    let neighbours_before = (
        rows_of(&beside, &finished),
        rows_of(&beside, &in_the_middle),
    );
    assert!(!neighbours_before.0.is_empty() && !neighbours_before.1.is_empty());

    let mut found = Vec::new();
    for (at, executed) in recorded.iter().enumerate() {
        let sql = text(executed.name);
        let one = answer_of(&alone, &sql, &executed.values);
        let other = answer_of(&beside, &sql, &executed.values);
        if one != other {
            found.push(format!(
                "statement {at} ({}) answers differently beside other tenants: \
                 {one:?} and {other:?}",
                executed.name
            ));
        }
        // The twin that keeps step follows, with the statement as it is in
        // the catalogue: it is the neighbour, not what is being tested.
        let values = for_tenant(executed, northern, &in_step);
        if answer_of(&beside, &text_of(executed.name), &values).is_err() {
            found.push(format!(
                "statement {at} ({}) is refused for the twin that keeps step",
                executed.name
            ));
        }
    }
    if rows_of(&alone, northern) != rows_of(&beside, northern) {
        found.push("the tenant ends with other rows beside other tenants".to_owned());
    }
    if rows_of(&beside, &in_step) != rows_of(&alone, northern) {
        found.push("the twin that keeps step ends with other rows than the tenant".to_owned());
    }
    if neighbours_before
        != (
            rows_of(&beside, &finished),
            rows_of(&beside, &in_the_middle),
        )
    {
        found.push("the rows of a neighbour changed".to_owned());
    }
    found
}

/// The second half of the catalogue's rule of the tenant, as behaviour and
/// not as text: a statement on tenant data reads and changes the rows of
/// the tenant that it was given, whatever else is stored.
#[test]
fn a_statement_on_tenant_data_sees_one_tenant_whatever_else_is_stored() {
    let (northern, recorded) = recorded_journey();
    // The journey is worth the name: it runs nearly every statement.
    let names: std::collections::BTreeSet<&str> =
        recorded.iter().map(|executed| executed.name).collect();
    let on_tenant_data: Vec<&str> = teigdeig_app::statements::ALL
        .iter()
        .filter(|statement| statement.scope() == teigdeig_app::statements::Scope::TenantData)
        .map(|statement| statement.name())
        .collect();
    let never: Vec<&&str> = on_tenant_data
        .iter()
        .filter(|name| !names.contains(**name))
        .collect();
    assert!(
        never.is_empty(),
        "statements that the journey never ran: {never:?}"
    );

    let found = differences(&northern, &recorded, &text_of);
    assert!(found.is_empty(), "{found:#?}");
}

/// The test above is only worth something if it finds a statement that
/// breaks the rule. Here it is given statements that do, one at a time,
/// and has to find each.
#[test]
fn the_comparison_finds_a_statement_that_does_not_keep_to_its_tenant() {
    let (northern, recorded) = recorded_journey();
    // The name of a statement, a part of its text, and what the part is
    // replaced with.
    let broken: [(&str, &str, &str); 11] = [
        // A list that reads the tenants after this one, or before.
        ("ENTRIES", "WHERE tenant_id = ?1", "WHERE tenant_id >= ?1"),
        ("ENTRIES", "WHERE tenant_id = ?1", "WHERE tenant_id <= ?1"),
        // One row, found by its identifier alone.
        (
            "ENTRY",
            "WHERE tenant_id = ?1 AND id = ?2",
            "WHERE ?1 = ?1 AND id = ?2",
        ),
        ("REVISION", "WHERE tenant_id = ?1 AND", "WHERE ?1 = ?1 AND"),
        // A change that reaches the same entry of every tenant.
        (
            "ADVANCE_HEAD",
            "WHERE tenant_id = ?1 AND",
            "WHERE ?1 = ?1 AND",
        ),
        (
            "MARK_READY",
            "WHERE tenant_id = ?1 AND",
            "WHERE ?1 = ?1 AND",
        ),
        ("SET_STATE", "WHERE tenant_id = ?1 AND", "WHERE ?1 = ?1 AND"),
        // A condition inside a statement that looks at every tenant.
        (
            "INSERT_PUBLICATION",
            "WHERE tenant_id = ?1 AND site_id = ?3",
            "WHERE ?1 = ?1 AND site_id = ?3",
        ),
        // A join whose one side is not held to the tenant.
        ("INPUTS", "AND r.tenant_id = ?1", "AND ?1 = ?1"),
        // What ends a publication, of whichever tenant.
        ("FAIL", "WHERE tenant_id = ?1 AND", "WHERE ?1 = ?1 AND"),
        ("ABANDON", "WHERE tenant_id = ?1 AND", "WHERE ?1 = ?1 AND"),
    ];
    for (name, part, replacement) in broken {
        assert!(
            recorded.iter().any(|executed| executed.name == name),
            "the journey never runs {name}"
        );
        let original = text_of(name);
        assert!(original.contains(part), "{name} has no part {part:?}");
        let text = |asked: &str| {
            if asked == name {
                original.replacen(part, replacement, 1)
            } else {
                text_of(asked)
            }
        };
        let found = differences(&northern, &recorded, &text);
        assert!(
            !found.is_empty(),
            "{name} with {replacement:?} was not found to break the rule"
        );
    }
}
