use std::collections::BTreeSet;

use teigdeig_app::authoring;
use teigdeig_app::control::{self, ReservedHostnames};
use teigdeig_app::error::{AppError, Conflict};
use teigdeig_app::publishing::{self, PublicationRequest};
use teigdeig_app::registry::HostRecord;
use teigdeig_app::statements::{self, Scope};
use teigdeig_core::authz::Role;
use teigdeig_core::publication::PublicationState;
use teigdeig_core::release::keys;

use crate::faults::FaultMode;
use crate::fixture::Stage;
use crate::run;
use crate::world::World;

/// What D1 is documented to take in one statement: so many values, and a
/// text of so many bytes. The local runtime enforces neither, so no run
/// there would show a statement that is too large. The catalogue is held
/// to both here; that the numbers are the platform's is on the list of
/// what a later release observes there (the validation page).
const MOST_VALUES: usize = 100;
const LONGEST_STATEMENT_BYTES: usize = 100_000;

#[test]
fn every_statement_is_one_that_the_platform_is_documented_to_take() {
    let world = World::new().unwrap();
    let mut most = 0;
    for statement in statements::ALL {
        let database = match statement.scope() {
            Scope::Registry => &world.registry,
            Scope::TenantData => &world.tenant_data,
        };
        let values = database.accepts(statement.text()).unwrap();
        most = most.max(values);
        assert!(
            values <= MOST_VALUES,
            "{} binds {values} values",
            statement.name()
        );
        assert!(
            statement.text().len() <= LONGEST_STATEMENT_BYTES,
            "{} is {} bytes long",
            statement.name(),
            statement.text().len()
        );
        // The catalogue keeps to what both adapters answer alike: a
        // statement either reads rows or says how many it changed.
        assert!(
            !statement.text().to_uppercase().contains("RETURNING"),
            "{} writes and reads in one statement",
            statement.name()
        );
    }
    // Far from the limit: a statement that came near it would be worth a
    // look for other reasons.
    assert!(most <= MOST_VALUES / 4, "{most}");
}

#[test]
fn every_statement_is_accepted_by_its_own_database_and_refused_by_the_other() {
    let world = World::new().unwrap();
    for statement in statements::ALL {
        let (own, other) = match statement.scope() {
            Scope::Registry => (&world.registry, &world.tenant_data),
            Scope::TenantData => (&world.tenant_data, &world.registry),
        };
        assert_eq!(own.scope(), statement.scope());
        let parameters = own.accepts(statement.text()).unwrap_or_else(|error| {
            panic!("{} is refused by its database: {error}", statement.name())
        });
        assert!(parameters >= 1, "{} binds nothing", statement.name());
        assert!(
            other.accepts(statement.text()).is_err(),
            "{} runs on the database that it does not belong to",
            statement.name()
        );
    }
}

#[test]
fn the_two_databases_share_no_table() {
    let world = World::new().unwrap();
    let registry: BTreeSet<String> = world.registry.tables().unwrap().into_iter().collect();
    let tenant_data: BTreeSet<String> = world.tenant_data.tables().unwrap().into_iter().collect();
    assert!(!registry.is_empty() && !tenant_data.is_empty());
    assert!(
        registry.is_disjoint(&tenant_data),
        "{registry:?} {tenant_data:?}"
    );
}

/// One journey through every use case runs every statement of the
/// catalogue, each with as many values as it has parameters: the double
/// refuses any other number. A statement that this test does not reach is
/// one that nothing uses, or one that nothing tests.
#[test]
fn one_journey_runs_every_statement() {
    let stage = Stage::new();
    let world = &*stage.world;
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    stage.member(&parcel, Role::Editor);
    run(control::members(world, &owner)).unwrap();
    run(control::tenants_of(world, parcel.owner)).unwrap();
    run(control::overview(world, &owner)).unwrap();
    // The same binding again finds the hostname held, by the same site.
    run(control::bind_hostname(
        world,
        &stage.operator,
        &ReservedHostnames::default(),
        HostRecord {
            hostname: parcel.host.clone(),
            tenant: parcel.tenant.id,
            site: parcel.site.id,
        },
    ))
    .unwrap();

    let entry = stage.article(&owner, "welcome", "Welcome").entry.id;
    stage.revise(&owner, entry, 1, "Welcome again");
    stage.ready(&owner, entry, Some(2));
    stage.ready(&owner, entry, None);
    stage.ready(&owner, entry, Some(2));
    run(authoring::entries(world, &owner)).unwrap();
    run(authoring::entry(world, &owner, entry, None)).unwrap();

    let first = stage.publish(&owner, &parcel, "first");
    run(publishing::publication(world, &owner, first.id)).unwrap();
    run(publishing::publications(world, &owner, parcel.site.id)).unwrap();
    run(publishing::releases(world, &owner, parcel.site.id)).unwrap();

    // A publication that stops and is given up.
    stage
        .world
        .faults
        .arm_named("bucket.create", FaultMode::Before);
    assert!(stage.try_publish(&owner, &parcel, "stuck").is_err());
    assert!(stage.world.faults.disarm());
    let blocked = stage.try_publish(&owner, &parcel, "blocked").unwrap_err();
    let AppError::Conflict(Conflict::PublicationInProgress { publication: stuck }) = blocked else {
        panic!("{blocked:?}");
    };
    run(publishing::abandon(world, &owner, stuck)).unwrap();

    // A reactivation that fails: the manifest of the release is damaged.
    let manifest = keys::manifest(parcel.tenant.id, parcel.site.id, first.release);
    let intact = stage.world.bucket.peek(&manifest).unwrap();
    stage.world.bucket.tamper(&manifest, Some(b"{}".to_vec()));
    let failed = stage
        .request(
            &owner,
            &parcel,
            PublicationRequest::Reactivate(first.release),
            "damaged",
        )
        .unwrap();
    assert_eq!(failed.publication.state, PublicationState::Failed);
    stage.world.bucket.tamper(&manifest, Some(intact));

    let mut run_names = BTreeSet::new();
    for executed in world
        .registry
        .take_executed()
        .into_iter()
        .chain(world.tenant_data.take_executed())
    {
        run_names.insert(executed.name);
    }
    let all: BTreeSet<&str> = statements::ALL
        .iter()
        .map(|statement| statement.name())
        .collect();
    let never: Vec<_> = all.difference(&run_names).collect();
    assert!(
        never.is_empty(),
        "statements that the journey never ran: {never:?}"
    );
}
