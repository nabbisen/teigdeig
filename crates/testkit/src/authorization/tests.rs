use std::collections::BTreeSet;

use teigdeig_app::authoring::{self, NewEntry};
use teigdeig_app::control;
use teigdeig_app::error::{AppError, Conflict};
use teigdeig_app::publishing::{self, PublicationRequest};
use teigdeig_app::tenant_data::TenantSession;
use teigdeig_core::authz::{Permission, Refusal, Role, authorize_operator};
use teigdeig_core::id::{EntryId, PublicationId};

use crate::faults::FaultMode;
use crate::fixture::{Parcel, Stage, article_fields, key, slug};
use crate::run;

/// Every use case that a member can call, with the permission that it is
/// documented to need.
const USE_CASES: [(&str, Permission); 13] = [
    ("overview", Permission::TenantRead),
    ("members", Permission::MembersRead),
    ("set member", Permission::MembersManage),
    ("list entries", Permission::ContentRead),
    ("read entry", Permission::ContentRead),
    ("create entry", Permission::ContentWrite),
    ("save revision", Permission::ContentWrite),
    ("mark ready", Permission::ContentMarkReady),
    ("request publication", Permission::PublicationRequest),
    ("abandon publication", Permission::PublicationRequest),
    ("read publication", Permission::PublicationRead),
    ("list publications", Permission::PublicationRead),
    ("list releases", Permission::PublicationRead),
];

/// What a use case needs to be called with valid input.
struct Prepared {
    parcel: Parcel,
    entry: EntryId,
    publication: PublicationId,
}

fn prepare(stage: &Stage) -> Prepared {
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    let entry = stage.ready_article(&owner, "bread", "Bread");
    let publication = stage.publish(&owner, &parcel, "first").id;
    Prepared {
        parcel,
        entry,
        publication,
    }
}

/// The same, for one use case. Giving up needs a publication that can be
/// given up: one that stopped before its activation.
fn prepare_for(stage: &Stage, name: &str) -> Prepared {
    let mut prepared = prepare(stage);
    if name == "abandon publication" {
        let owner = stage.owner(&prepared.parcel);
        stage
            .world
            .faults
            .arm_named("bucket.create", FaultMode::Before);
        assert!(
            stage
                .try_publish(&owner, &prepared.parcel, "stuck")
                .is_err()
        );
        assert!(stage.world.faults.disarm());
        prepared.publication = run(publishing::publications(
            &*stage.world,
            &owner,
            prepared.parcel.site.id,
        ))
        .unwrap()
        .items
        .remove(0)
        .id;
    }
    prepared
}

/// Calls a use case by its name, with input that is valid for a member who
/// has the permission.
fn call(
    stage: &Stage,
    prepared: &Prepared,
    session: &TenantSession,
    name: &str,
) -> Result<(), AppError> {
    let world = &*stage.world;
    let Prepared {
        parcel,
        entry,
        publication,
    } = prepared;
    let site = parcel.site.id;
    match name {
        "overview" => run(control::overview(world, session)).map(drop),
        "members" => run(control::members(world, session)).map(drop),
        "set member" => {
            let principal = stage.principal("A newcomer");
            run(control::set_tenant_member(
                world,
                session,
                principal,
                Role::Viewer,
            ))
            .map(drop)
        }
        "list entries" => run(authoring::entries(world, session)).map(drop),
        "read entry" => run(authoring::entry(world, session, *entry, None)).map(drop),
        "create entry" => run(authoring::create_entry(
            world,
            session,
            NewEntry {
                schema: "article".into(),
                slug: slug("rolls"),
                fields: article_fields("Rolls"),
            },
        ))
        .map(drop),
        "save revision" => run(authoring::save_revision(
            world,
            session,
            *entry,
            1,
            &article_fields("Rye"),
        ))
        .map(drop),
        "mark ready" => run(authoring::mark_ready(world, session, *entry, None)).map(drop),
        "request publication" => run(publishing::request(
            world,
            session,
            site,
            PublicationRequest::Publish,
            key("next"),
        ))
        .map(drop),
        "abandon publication" => run(publishing::abandon(world, session, *publication)).map(drop),
        "read publication" => run(publishing::publication(world, session, *publication)).map(drop),
        "list publications" => run(publishing::publications(world, session, site)).map(drop),
        "list releases" => run(publishing::releases(world, session, site)).map(drop),
        other => panic!("no such use case: {other}"),
    }
}

#[test]
fn the_table_of_use_cases_asks_for_every_permission() {
    let asked: BTreeSet<&str> = USE_CASES
        .iter()
        .map(|(_, permission)| permission.name())
        .collect();
    let all: BTreeSet<&str> = Permission::ALL
        .iter()
        .map(|permission| permission.name())
        .collect();
    assert_eq!(asked, all);
}

#[test]
fn every_use_case_asks_for_exactly_its_permission() {
    for role in Role::ALL {
        for (name, permission) in USE_CASES {
            // A new world for every call: no call sees what another did.
            let stage = Stage::new();
            let prepared = prepare_for(&stage, name);
            let session = stage.member(&prepared.parcel, role);
            let before = (
                stage.world.tenant_data.dump().unwrap(),
                stage.world.bucket.snapshot(),
            );

            let result = call(&stage, &prepared, &session, name);
            if role.allows(permission) {
                assert_eq!(result, Ok(()), "{role} may {name}");
            } else {
                assert_eq!(
                    result,
                    Err(AppError::Refused(Refusal::Forbidden(permission))),
                    "{role} may not {name}"
                );
                // A refusal comes before anything is written.
                let after = (
                    stage.world.tenant_data.dump().unwrap(),
                    stage.world.bucket.snapshot(),
                );
                assert_eq!(before, after, "{role} changed something with {name}");
            }
        }
    }
}

#[test]
fn a_suspended_tenant_can_be_read_and_cannot_be_changed() {
    for role in Role::ALL {
        for (name, permission) in USE_CASES {
            let stage = Stage::new();
            let prepared = prepare_for(&stage, name);
            let member = stage.member(&prepared.parcel, role).principal();
            stage
                .world
                .registry
                .raw("UPDATE tenants SET state = 'suspended'")
                .unwrap();
            let session = stage.session(member, prepared.parcel.tenant.id);
            let before = (
                stage.world.tenant_data.dump().unwrap(),
                stage.world.bucket.snapshot(),
            );

            let result = call(&stage, &prepared, &session, name);
            let expected = if !role.allows(permission) {
                Err(AppError::Refused(Refusal::Forbidden(permission)))
            } else if permission.changes_state() {
                Err(AppError::Refused(Refusal::Suspended))
            } else {
                Ok(())
            };
            assert_eq!(result, expected, "{role}, {name}");
            let after = (
                stage.world.tenant_data.dump().unwrap(),
                stage.world.bucket.snapshot(),
            );
            assert_eq!(
                before, after,
                "{role} changed a suspended tenant with {name}"
            );
        }
    }
}

/// A member is told what they can do, and what they are told is what the
/// use cases do: a permission that is listed is one that is not refused,
/// and one that is not listed is refused — also while the tenant is
/// suspended, when a role allows more than can be used.
#[test]
fn the_permissions_that_a_member_is_shown_are_the_ones_that_work() {
    for suspended in [false, true] {
        for role in Role::ALL {
            let stage = Stage::new();
            let prepared = prepare(&stage);
            let member = stage.member(&prepared.parcel, role).principal();
            if suspended {
                stage
                    .world
                    .registry
                    .raw("UPDATE tenants SET state = 'suspended'")
                    .unwrap();
            }
            let session = stage.session(member, prepared.parcel.tenant.id);
            let shown: BTreeSet<&str> = match run(control::overview(&*stage.world, &session)) {
                Ok(overview) => {
                    assert_eq!(overview.role, role);
                    overview
                        .permissions
                        .iter()
                        .map(|permission| permission.name())
                        .collect()
                }
                // Who may not read the tenant is shown nothing.
                Err(error) => {
                    assert_eq!(
                        error,
                        AppError::Refused(Refusal::Forbidden(Permission::TenantRead))
                    );
                    continue;
                }
            };
            for (name, permission) in USE_CASES {
                // A new world for every call: no call sees what another did.
                let stage = Stage::new();
                let prepared = prepare_for(&stage, name);
                let member = stage.member(&prepared.parcel, role).principal();
                if suspended {
                    stage
                        .world
                        .registry
                        .raw("UPDATE tenants SET state = 'suspended'")
                        .unwrap();
                }
                let session = stage.session(member, prepared.parcel.tenant.id);
                let result = call(&stage, &prepared, &session, name);
                let context = format!("{role}, suspended: {suspended}, {name}: {result:?}");
                if shown.contains(permission.name()) {
                    assert_eq!(result, Ok(()), "{context}");
                } else {
                    assert!(matches!(result, Err(AppError::Refused(_))), "{context}");
                }
            }
        }
    }
}

#[test]
fn a_role_changes_with_the_next_session() {
    let stage = Stage::new();
    let prepared = prepare(&stage);
    let owner = stage.owner(&prepared.parcel);
    let viewer = stage.member(&prepared.parcel, Role::Viewer);
    assert!(call(&stage, &prepared, &viewer, "save revision").is_err());

    run(control::set_tenant_member(
        &*stage.world,
        &owner,
        viewer.principal(),
        Role::Editor,
    ))
    .unwrap();
    let editor = stage.session(viewer.principal(), prepared.parcel.tenant.id);
    assert_eq!(call(&stage, &prepared, &editor, "save revision"), Ok(()));
}

#[test]
fn a_tenant_keeps_an_owner() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let world = &*stage.world;
    let owner = stage.owner(&parcel);

    // The only owner cannot stop being one.
    let alone = run(control::set_tenant_member(
        world,
        &owner,
        parcel.owner,
        Role::Editor,
    ));
    assert_eq!(alone.unwrap_err(), AppError::Conflict(Conflict::LastOwner));
    assert_eq!(stage.owner(&parcel).access().role(), Role::Owner);

    // With a second owner, the first can.
    let second = stage.member(&parcel, Role::Owner);
    run(control::set_tenant_member(
        world,
        &owner,
        parcel.owner,
        Role::Editor,
    ))
    .unwrap();
    assert_eq!(
        stage
            .session(parcel.owner, parcel.tenant.id)
            .access()
            .role(),
        Role::Editor
    );
    // And now the second is the only one.
    let alone = run(control::set_tenant_member(
        world,
        &second,
        second.principal(),
        Role::Viewer,
    ));
    assert_eq!(alone.unwrap_err(), AppError::Conflict(Conflict::LastOwner));
}

#[test]
fn a_member_must_be_a_principal_that_exists() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    let nobody =
        teigdeig_core::id::PrincipalId::from_parts(teigdeig_core::time::Timestamp::EPOCH, 99);
    let refused = run(control::set_tenant_member(
        &*stage.world,
        &owner,
        nobody,
        Role::Viewer,
    ));
    assert!(matches!(refused, Err(AppError::Invalid(_))), "{refused:?}");
}

#[test]
fn only_the_configured_principal_is_the_operator() {
    let stage = Stage::new();
    let somebody = stage.principal("Somebody");
    assert!(authorize_operator(somebody, None).is_err());
    assert!(authorize_operator(somebody, Some(stage.operator.principal())).is_err());
    assert!(authorize_operator(somebody, Some(somebody)).is_ok());
}
