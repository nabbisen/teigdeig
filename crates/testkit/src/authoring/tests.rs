use teigdeig_app::authoring;
use teigdeig_app::control::{self, NewTenant, ReservedHostnames};
use teigdeig_app::error::{AppError, Conflict};
use teigdeig_app::list::MAX_LISTED;
use teigdeig_app::publishing;
use teigdeig_app::registry::HostRecord;
use teigdeig_core::authz::Role;
use teigdeig_core::hostname::Hostname;

use crate::fixture::{Stage, article_fields, slug};
use crate::run;

// ------------------------------------------------- what a save answers

#[test]
fn a_save_answers_with_the_revision_that_it_wrote() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let ada = stage.owner(&parcel);
    let ben = stage.member(&parcel, Role::Editor);
    let entry = stage.article(&ada, "bread", "Bread").entry.id;

    // Ben saves right after Ada's revision is stored, before Ada's answer
    // is read: the hook is set when Ada writes, for her next reading.
    let other = stage.clone();
    stage
        .world
        .tenant_data
        .before_next("batch:ADVANCE_HEAD", move || {
            let later = other.clone();
            other.world.tenant_data.before_next("ENTRY", move || {
                assert_eq!(later.revise(&ben, entry, 2, "The bread of Ben"), 3);
            });
        });
    let saved = run(authoring::save_revision(
        &*stage.world,
        &ada,
        entry,
        1,
        &article_fields("The bread of Ada"),
    ))
    .unwrap();

    // The answer is Ada's revision, and does not pass Ben's off as hers…
    assert_eq!(saved.revision.number, 2);
    assert_eq!(saved.revision.author, ada.principal());
    assert!(saved.revision.fields.contains("The bread of Ada"));
    // …while the entry is where it is now.
    assert_eq!(saved.entry.head_revision, 3);
    // So what Ada would send next is refused, and tells her why.
    let next = run(authoring::save_revision(
        &*stage.world,
        &ada,
        entry,
        saved.revision.number,
        &article_fields("More of Ada"),
    ));
    assert_eq!(
        next.unwrap_err(),
        AppError::Conflict(Conflict::RevisionMoved { head: 3 })
    );
}

#[test]
fn two_authors_who_start_from_the_same_revision_cannot_both_save() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let ada = stage.owner(&parcel);
    let ben = stage.member(&parcel, Role::Editor);
    let entry = stage.article(&ada, "bread", "Bread").entry.id;

    // Both read revision 1. Ben's save arrives between Ada's reading and
    // her writing.
    let other = stage.clone();
    stage
        .world
        .tenant_data
        .before_next("batch:ADVANCE_HEAD", move || {
            assert_eq!(other.revise(&ben, entry, 1, "The bread of Ben"), 2);
        });
    let refused = run(authoring::save_revision(
        &*stage.world,
        &ada,
        entry,
        1,
        &article_fields("The bread of Ada"),
    ));
    assert_eq!(
        refused.unwrap_err(),
        AppError::Conflict(Conflict::RevisionMoved { head: 2 })
    );

    // Nothing of Ada's was stored, and nothing of Ben's was lost.
    let now = run(authoring::entry(&*stage.world, &ada, entry, None)).unwrap();
    assert_eq!(now.entry.head_revision, 2);
    assert_eq!(now.revision.author, ben.principal());
    assert!(now.revision.fields.contains("The bread of Ben"));
    assert_eq!(
        stage
            .world
            .tenant_data
            .number("SELECT COUNT(*) FROM revisions")
            .unwrap(),
        2
    );
}

#[test]
fn a_revision_follows_one_that_the_entry_has() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    let entry = stage.article(&owner, "bread", "Bread").entry.id;
    stage.revise(&owner, entry, 1, "Rye bread");
    let before = stage.world.tenant_data.dump().unwrap();
    let save = |based_on: u32, fields: &serde_json::Map<String, serde_json::Value>| {
        run(authoring::save_revision(
            &*stage.world,
            &owner,
            entry,
            based_on,
            fields,
        ))
    };
    let good = article_fields("Wheat bread");

    // A revision that the entry never had is a wrong value, not a
    // conflict: nobody else saved, and reading the entry again would not
    // help.
    for never in [0, 3, 4, u32::MAX] {
        match save(never, &good) {
            Err(AppError::Invalid(problems)) => {
                assert_eq!(problems.keys().collect::<Vec<_>>(), ["based_on"], "{never}");
            }
            other => panic!("{never}: {other:?}"),
        }
    }
    // One that it had and that is not the newest is a conflict.
    assert_eq!(
        save(1, &good).unwrap_err(),
        AppError::Conflict(Conflict::RevisionMoved { head: 2 })
    );

    // Everything that is wrong is said at once, and a wrong value is said
    // before a conflict: the author corrects the input once.
    let mut bad = article_fields("");
    bad.insert("colour".into(), "red".into());
    for based_on in [0, 1, 2] {
        match save(based_on, &bad) {
            Err(AppError::Invalid(problems)) => {
                let named: Vec<&str> = problems.keys().map(String::as_str).collect();
                let expected: &[&str] = if based_on == 0 {
                    &["based_on", "fields.colour", "fields.title"]
                } else {
                    &["fields.colour", "fields.title"]
                };
                assert_eq!(named, expected, "{based_on}");
            }
            other => panic!("{based_on}: {other:?}"),
        }
    }
    assert_eq!(before, stage.world.tenant_data.dump().unwrap());
    assert_eq!(save(2, &good).unwrap().revision.number, 3);
}

// ------------------------------------------------- lists

/// A list shows at most so many, and says when there are more. Nothing is
/// a page that looks like the whole.
#[test]
fn the_entries_of_a_tenant_are_listed_newest_first_up_to_a_limit() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    let list = || run(authoring::entries(&*stage.world, &owner)).unwrap();
    assert!(list().complete && list().items.is_empty());

    for number in 1..=MAX_LISTED {
        stage.article(&owner, &format!("entry-{number}"), "An entry");
    }
    let full = list();
    assert_eq!(full.items.len(), MAX_LISTED);
    assert!(full.complete, "as many as the limit is still all of them");
    assert_eq!(full.items[0].slug, slug(&format!("entry-{MAX_LISTED}")));
    assert_eq!(full.items[MAX_LISTED - 1].slug, slug("entry-1"));

    stage.article(&owner, "one-more", "One more");
    let cut = list();
    assert_eq!(cut.items.len(), MAX_LISTED);
    assert!(!cut.complete, "the list was cut and does not say so");
    // What is cut is the oldest: what was just written is always there.
    assert_eq!(cut.items[0].slug, slug("one-more"));
    assert_eq!(cut.items[MAX_LISTED - 1].slug, slug("entry-2"));
    // What a list does not show is still there to be asked for.
    let oldest = full.items[MAX_LISTED - 1].id;
    assert_eq!(
        run(authoring::entry(&*stage.world, &owner, oldest, None))
            .unwrap()
            .entry
            .slug,
        slug("entry-1")
    );
}

#[test]
fn the_publications_and_the_releases_of_a_site_are_listed_newest_first_up_to_a_limit() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    let site = parcel.site.id;
    let publications = || run(publishing::publications(&*stage.world, &owner, site)).unwrap();
    let releases = || run(publishing::releases(&*stage.world, &owner, site)).unwrap();

    let mut made = Vec::new();
    for number in 1..=MAX_LISTED {
        made.push(stage.publish(&owner, &parcel, &format!("p{number}")));
    }
    assert!(publications().complete && releases().complete);
    assert_eq!(publications().items.len(), MAX_LISTED);

    let last = stage.publish(&owner, &parcel, "one-more");
    let (cut, cut_releases) = (publications(), releases());
    assert_eq!(cut.items.len(), MAX_LISTED);
    assert_eq!(cut_releases.items.len(), MAX_LISTED);
    assert!(!cut.complete && !cut_releases.complete);
    assert_eq!(cut.items[0], last);
    assert_eq!(cut_releases.items[0].id, last.release);
    assert_eq!(cut.items[MAX_LISTED - 1], made[1]);
    // The first publication is not listed, and is still there.
    assert_eq!(
        run(publishing::publication(&*stage.world, &owner, made[0].id)).unwrap(),
        made[0]
    );
    // And its release can still be served again.
    let back = stage
        .request(
            &owner,
            &parcel,
            publishing::PublicationRequest::Reactivate(made[0].release),
            "back",
        )
        .unwrap();
    assert!(back.made);
}

#[test]
fn the_lists_of_the_registry_are_cut_at_the_same_limit() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    let world = &*stage.world;

    // Members: the owner and as many more as make one too many.
    for number in 1..MAX_LISTED {
        let principal = stage.principal(&format!("Member {number}"));
        run(control::set_tenant_member(
            world,
            &owner,
            principal,
            Role::Viewer,
        ))
        .unwrap();
    }
    let all = run(control::members(world, &owner)).unwrap();
    assert_eq!((all.items.len(), all.complete), (MAX_LISTED, true));
    let one_more = stage.principal("One more");
    run(control::set_tenant_member(
        world,
        &owner,
        one_more,
        Role::Viewer,
    ))
    .unwrap();
    let cut = run(control::members(world, &owner)).unwrap();
    assert_eq!((cut.items.len(), cut.complete), (MAX_LISTED, false));

    // Hostnames of a site: it has one, and gets as many more.
    for number in 1..MAX_LISTED {
        run(control::bind_hostname(
            world,
            &stage.operator,
            &ReservedHostnames::default(),
            HostRecord {
                hostname: Hostname::parse(&format!("h{number}.north.example")).unwrap(),
                tenant: parcel.tenant.id,
                site: parcel.site.id,
            },
        ))
        .unwrap();
    }
    let overview = run(control::overview(world, &owner)).unwrap();
    assert!(overview.sites.complete);
    let hostnames = &overview.sites.items[0].hostnames;
    assert_eq!(
        (hostnames.items.len(), hostnames.complete),
        (MAX_LISTED, true)
    );
    run(control::bind_hostname(
        world,
        &stage.operator,
        &ReservedHostnames::default(),
        HostRecord {
            hostname: Hostname::parse("one-more.north.example").unwrap(),
            tenant: parcel.tenant.id,
            site: parcel.site.id,
        },
    ))
    .unwrap();
    let overview = run(control::overview(world, &owner)).unwrap();
    let hostnames = &overview.sites.items[0].hostnames;
    assert_eq!(
        (hostnames.items.len(), hostnames.complete),
        (MAX_LISTED, false)
    );
    // A hostname that the list leaves out is served all the same. It is
    // the first one of the parcel, which sorts after every other.
    assert!(!hostnames.items.contains(&parcel.host));
    stage.ready_article(&owner, "bread", "Bread");
    stage.publish(&owner, &parcel, "first");
    let served = stage.ask(parcel.host.as_str(), "/content/v0/index.json");
    assert_eq!(served.status, 200);

    // The tenants of one principal.
    let busy = stage.principal("Busy");
    for number in 1..=MAX_LISTED {
        run(control::create_tenant(
            world,
            &stage.operator,
            NewTenant {
                slug: slug(&format!("tenant-{number}")),
                name: format!("Tenant {number}"),
                owner: busy,
            },
        ))
        .unwrap();
    }
    let all = run(control::tenants_of(world, busy)).unwrap();
    assert_eq!((all.items.len(), all.complete), (MAX_LISTED, true));
    run(control::create_tenant(
        world,
        &stage.operator,
        NewTenant {
            slug: slug("one-more"),
            name: "One more".into(),
            owner: busy,
        },
    ))
    .unwrap();
    let cut = run(control::tenants_of(world, busy)).unwrap();
    assert_eq!((cut.items.len(), cut.complete), (MAX_LISTED, false));
}
