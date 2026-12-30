use std::collections::BTreeSet;

use teigdeig_app::control::{self, NewTenant, ReservedHostnames};
use teigdeig_app::error::{AppError, Conflict};
use teigdeig_app::registry::HostRecord;
use teigdeig_core::hostname::Hostname;
use teigdeig_core::id::PrincipalId;
use teigdeig_core::release::SitePointer;

use crate::faults::FaultMode;
use crate::fixture::{Stage, slug};
use crate::run;

const INDEX: &str = "/content/v0/index.json";

fn north(owner: PrincipalId) -> NewTenant {
    NewTenant {
        slug: slug("north"),
        name: "The north bakery".into(),
        owner,
    }
}

/// The keys of the pointers in the bucket.
fn pointers(stage: &Stage) -> BTreeSet<String> {
    stage
        .world
        .bucket
        .snapshot()
        .into_keys()
        .filter(|key| key.ends_with("/pointer.json"))
        .collect()
}

/// What must hold at every moment: a site that the registry knows has its
/// pointer in the bucket, and the pointer is the site's own.
fn every_site_has_its_pointer(stage: &Stage) {
    let sites = stage.world.registry.dump().unwrap();
    let objects = stage.world.bucket.snapshot();
    let mut found = 0;
    for row in sites.iter().filter(|row| row.starts_with("sites |")) {
        let columns: Vec<&str> = row.split(" | ").collect();
        let (tenant, site) = (columns[1], columns[2]);
        let key = format!("v1/tenants/{tenant}/sites/{site}/pointer.json");
        let pointer = objects
            .get(&key)
            .unwrap_or_else(|| panic!("the site {site} has no pointer"));
        let pointer = SitePointer::from_bytes(pointer).unwrap();
        assert_eq!(
            (pointer.tenant.to_string(), pointer.site.to_string()),
            (tenant.to_owned(), site.to_owned())
        );
        found += 1;
    }
    assert_eq!(
        found,
        stage
            .world
            .registry
            .number("SELECT COUNT(*) FROM sites")
            .unwrap()
    );
}

// ------------------------------------------------- tenants

#[test]
fn a_slug_that_is_taken_costs_nothing_and_names_its_tenant() {
    let stage = Stage::new();
    let owner = stage.principal("Ada");
    let other = stage.principal("Ben");
    let first = run(control::create_tenant(
        &*stage.world,
        &stage.operator,
        north(owner),
    ))
    .unwrap();
    let before = (
        stage.world.registry.dump().unwrap(),
        stage.world.bucket.snapshot(),
    );

    // The request again — because its answer was lost, perhaps — is told
    // which tenant has the slug: the operator finds what was made.
    for owner in [owner, other] {
        let again = run(control::create_tenant(
            &*stage.world,
            &stage.operator,
            north(owner),
        ));
        assert_eq!(
            again.unwrap_err(),
            AppError::Conflict(Conflict::TenantSlugTaken {
                tenant: first.tenant.id
            })
        );
    }
    // Nothing was written for it: no pointer of a site that will never be.
    assert_eq!(
        before,
        (
            stage.world.registry.dump().unwrap(),
            stage.world.bucket.snapshot()
        )
    );
    assert_eq!(pointers(&stage).len(), 1);
}

#[test]
fn two_requests_for_one_slug_make_one_tenant() {
    let stage = Stage::new();
    let (ada, ben) = (stage.principal("Ada"), stage.principal("Ben"));

    // Both pass the lookup of the slug; Ben's is recorded first.
    let other = stage.clone();
    let theirs = std::rc::Rc::new(std::cell::Cell::new(None));
    let made = theirs.clone();
    stage
        .world
        .registry
        .before_next("batch:INSERT_OWNER", move || {
            let created = run(control::create_tenant(
                &*other.world,
                &other.operator,
                north(ben),
            ))
            .unwrap();
            made.set(Some(created.tenant.id));
        });
    let refused = run(control::create_tenant(
        &*stage.world,
        &stage.operator,
        north(ada),
    ));
    let winner = theirs.get().expect("the other request ran");
    assert_eq!(
        refused.unwrap_err(),
        AppError::Conflict(Conflict::TenantSlugTaken { tenant: winner })
    );

    // One tenant, with one owner and one site.
    let registry = &stage.world.registry;
    assert_eq!(registry.number("SELECT COUNT(*) FROM tenants").unwrap(), 1);
    assert_eq!(registry.number("SELECT COUNT(*) FROM sites").unwrap(), 1);
    assert_eq!(
        registry.number("SELECT COUNT(*) FROM memberships").unwrap(),
        1
    );
    assert!(stage.try_session(ben, winner).is_ok());
    assert!(stage.try_session(ada, winner).is_err());
    every_site_has_its_pointer(&stage);
    // The request that lost left a pointer behind, as the design says it
    // can: under identifiers that no row has and that are never made
    // again. Nothing refers to it.
    assert_eq!(pointers(&stage).len(), 2);
}

#[test]
fn a_tenant_that_stops_anywhere_is_there_completely_or_not_at_all() {
    let clean = Stage::new();
    let owner = clean.principal("Ada");
    clean.world.faults.take_log();
    run(control::create_tenant(
        &*clean.world,
        &clean.operator,
        north(owner),
    ))
    .unwrap();
    let calls = clean.world.faults.take_log();
    assert!(calls.len() >= 4, "{calls:?}");
    let complete = (
        clean.world.registry.dump().unwrap().len(),
        pointers(&clean).len(),
    );

    for (at, name) in calls.iter().enumerate() {
        for mode in [FaultMode::Before, FaultMode::After] {
            let stage = Stage::new();
            let owner = stage.principal("Ada");
            let context = format!("call {at} ({name}), {mode:?}");
            let empty = stage.world.registry.dump().unwrap().len();

            stage.world.faults.arm(at, mode);
            let stopped = run(control::create_tenant(
                &*stage.world,
                &stage.operator,
                north(owner),
            ));
            assert!(stage.world.faults.disarm(), "{context}: not reached");
            assert!(
                matches!(stopped, Err(AppError::Unavailable(_))),
                "{context}: {stopped:?}"
            );
            // The tenant, its site and its owner are recorded together or
            // not at all, and a site never lacks its pointer.
            let rows = stage.world.registry.dump().unwrap().len();
            assert!(rows == empty || rows == complete.0, "{context}");
            every_site_has_its_pointer(&stage);

            // The request again makes the tenant, or finds it made.
            let tenant = match run(control::create_tenant(
                &*stage.world,
                &stage.operator,
                north(owner),
            )) {
                Ok(created) => {
                    assert_eq!(rows, empty, "{context}");
                    created.tenant.id
                }
                Err(AppError::Conflict(Conflict::TenantSlugTaken { tenant })) => {
                    assert_eq!(rows, complete.0, "{context}");
                    tenant
                }
                other => panic!("{context}: {other:?}"),
            };
            assert_eq!(stage.world.registry.dump().unwrap().len(), complete.0);
            every_site_has_its_pointer(&stage);
            // Either way the owner has the tenant, and it works.
            let session = stage.session(owner, tenant);
            let overview = run(control::overview(&*stage.world, &session)).unwrap();
            assert_eq!(overview.sites.items.len(), 1, "{context}");
            assert_eq!(overview.sites.items[0].generation, 0, "{context}");
            // At most one pointer was left behind without a site.
            assert!(pointers(&stage).len() <= complete.1 + 1, "{context}");
        }
    }
}

// ------------------------------------------------- hostnames

#[test]
fn a_binding_that_stops_anywhere_is_finished_by_the_same_request() {
    let host = Hostname::parse("shop.north.example").unwrap();
    let scenario = |stage: &Stage| {
        let parcel = stage.parcel("north");
        let south = stage.parcel("south");
        let owner = stage.owner(&parcel);
        stage.ready_article(&owner, "bread", "Bread of the north");
        stage.publish(&owner, &parcel, "first");
        let binding = HostRecord {
            hostname: host.clone(),
            tenant: parcel.tenant.id,
            site: parcel.site.id,
        };
        let theirs = HostRecord {
            hostname: host.clone(),
            tenant: south.tenant.id,
            site: south.site.id,
        };
        (binding, theirs)
    };
    let bind = |stage: &Stage, binding: &HostRecord| {
        run(control::bind_hostname(
            &*stage.world,
            &stage.operator,
            &ReservedHostnames::default(),
            binding.clone(),
        ))
    };

    let clean = Stage::new();
    let (binding, _) = scenario(&clean);
    clean.world.faults.take_log();
    bind(&clean, &binding).unwrap();
    let calls = clean.world.faults.take_log();
    assert!(calls.len() >= 3, "{calls:?}");
    let served = clean
        .get(host.as_str(), INDEX)
        .expect("the hostname serves");

    for (at, name) in calls.iter().enumerate() {
        for mode in [FaultMode::Before, FaultMode::After] {
            let stage = Stage::new();
            let (binding, theirs) = scenario(&stage);
            let context = format!("call {at} ({name}), {mode:?}");

            stage.world.faults.arm(at, mode);
            let stopped = bind(&stage, &binding);
            assert!(stage.world.faults.disarm(), "{context}: not reached");
            assert!(
                matches!(stopped, Err(AppError::Unavailable(_))),
                "{context}: {stopped:?}"
            );
            // The hostname is not served, or it serves this site. It never
            // serves anything else, and it is never served without being
            // held in the registry.
            let held = stage
                .world
                .registry
                .number("SELECT COUNT(*) FROM hostnames WHERE hostname = 'shop.north.example'")
                .unwrap();
            match stage.get(host.as_str(), INDEX) {
                None => {}
                Some(body) => {
                    assert_eq!(body, served, "{context}");
                    assert_eq!(held, 1, "{context}: served and not held");
                }
            }
            // Once it is held, nobody else gets it — served or not.
            if held == 1 {
                assert_eq!(
                    bind(&stage, &theirs).unwrap_err(),
                    AppError::Conflict(Conflict::HostnameTaken),
                    "{context}"
                );
            }

            // The same request again finishes it, as often as it is made.
            for _ in 0..2 {
                assert_eq!(bind(&stage, &binding).unwrap(), binding, "{context}");
                assert_eq!(
                    stage.get(host.as_str(), INDEX).as_deref(),
                    Some(served.as_str()),
                    "{context}"
                );
            }
            assert_eq!(
                stage
                    .world
                    .registry
                    .number("SELECT COUNT(*) FROM hostnames WHERE hostname = 'shop.north.example'")
                    .unwrap(),
                1
            );
            assert_eq!(
                bind(&stage, &theirs).unwrap_err(),
                AppError::Conflict(Conflict::HostnameTaken),
                "{context}"
            );
        }
    }
}

#[test]
fn a_copy_of_a_binding_that_the_registry_does_not_hold_stops_the_binding() {
    // Only something outside the product can put such an object there.
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let south = stage.parcel("south");
    let host = Hostname::parse("shop.north.example").unwrap();
    let forged =
        teigdeig_core::release::HostBinding::new(host.clone(), south.tenant.id, south.site.id);
    stage.world.bucket.tamper(
        &teigdeig_core::release::keys::host(&host),
        Some(forged.to_bytes()),
    );

    let refused = run(control::bind_hostname(
        &*stage.world,
        &stage.operator,
        &ReservedHostnames::default(),
        HostRecord {
            hostname: host,
            tenant: parcel.tenant.id,
            site: parcel.site.id,
        },
    ));
    // The answer is a defect to look at, and not a success that would
    // leave the hostname serving another tenant's site.
    assert!(matches!(refused, Err(AppError::Corrupt(_))), "{refused:?}");
}
