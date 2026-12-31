use serde_json::json;
use teigdeig_app::authoring::{self, NewEntry};
use teigdeig_app::error::{AppError, Conflict};
use teigdeig_app::publishing::{self, PublicationRequest};
use teigdeig_app::tenant_data::{PublicationRecord, TenantSession};
use teigdeig_core::publication::{FailureCode, PublicationKind, PublicationState};
use teigdeig_core::release::{MAX_DOCUMENTS, MAX_RELEASE_BYTES, Manifest, keys};
use teigdeig_core::time::Timestamp;
use teigdeig_delivery::{Method, PublicRequest, answer};

use crate::bucket::Held;
use crate::faults::FaultMode;
use crate::fixture::{Parcel, Public, Stage, slug};
use crate::run;

const INDEX: &str = "/content/v0/index.json";

fn path_of(name: &str) -> String {
    format!("/content/v0/entries/article/{name}.json")
}

fn paths(public: &Public) -> Vec<&str> {
    public.keys().map(String::as_str).collect()
}

fn request(
    stage: &Stage,
    session: &TenantSession,
    parcel: &Parcel,
    what: PublicationRequest,
    with: &str,
) -> Result<PublicationRecord, AppError> {
    stage
        .request(session, parcel, what, with)
        .map(|requested| requested.publication)
}

/// The publications of a site, newest first.
fn publications(stage: &Stage, session: &TenantSession, parcel: &Parcel) -> Vec<PublicationRecord> {
    let listed = run(publishing::publications(
        &*stage.world,
        session,
        parcel.site.id,
    ))
    .unwrap();
    assert!(listed.complete);
    listed.items
}

/// The releases of a site, newest first.
fn releases(
    stage: &Stage,
    session: &TenantSession,
    parcel: &Parcel,
) -> Vec<teigdeig_app::tenant_data::ReleaseRecord> {
    let listed = run(publishing::releases(&*stage.world, session, parcel.site.id)).unwrap();
    assert!(listed.complete);
    listed.items
}

/// What must hold whatever happened: a publication that failed did not
/// become public. "Failed" says that the site serves what it served before,
/// so the pointer never names the release of a publish that failed.
fn nothing_failed_is_public(stage: &Stage, session: &TenantSession, parcel: &Parcel) {
    let active = stage.pointer(parcel).active.map(|active| active.release);
    for publication in publications(stage, session, parcel) {
        if publication.state == PublicationState::Failed
            && publication.kind == PublicationKind::Publish
        {
            assert_ne!(
                active,
                Some(publication.release),
                "the publication {} failed and its release is public",
                publication.id
            );
        }
    }
}

/// How often a call with this name was made, in a log of calls.
fn count(log: &[String], name: &str) -> usize {
    log.iter().filter(|call| *call == name).count()
}

fn failure(publication: &PublicationRecord) -> Option<FailureCode> {
    assert_eq!(
        publication.failure.is_some(),
        publication.state == PublicationState::Failed
    );
    publication.failure.as_ref().map(|(code, _)| *code)
}

/// Everything that a test can see of a world, to prove that nothing changed.
fn everything(stage: &Stage) -> impl PartialEq + core::fmt::Debug {
    (
        stage.world.tenant_data.dump().unwrap(),
        stage.world.bucket.snapshot(),
    )
}

// ------------------------------------------------- what becomes public

#[test]
fn what_is_marked_ready_becomes_public_and_nothing_else() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    assert!(stage.public(&parcel).is_empty());

    let bread = stage.ready_article(&owner, "bread", "Bread");
    stage.article(&owner, "draft", "A draft");
    // Writing and marking change nothing that the public sees.
    assert!(stage.public(&parcel).is_empty());

    stage.publish(&owner, &parcel, "first");
    assert_eq!(
        paths(&stage.public(&parcel)),
        [path_of("bread").as_str(), INDEX]
    );
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Bread"));
    assert_eq!(stage.title(&parcel, "draft"), None);

    // A newer revision that is not marked ready stays private…
    let second = stage.revise(&owner, bread, 1, "Rye bread");
    stage.publish(&owner, &parcel, "second");
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Bread"));
    // …marking it changes nothing by itself…
    stage.ready(&owner, bread, Some(second));
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Bread"));
    // …and the next publication makes it public.
    stage.publish(&owner, &parcel, "third");
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Rye bread"));

    // An entry that was withdrawn is gone with the next release.
    stage.ready(&owner, bread, None);
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Rye bread"));
    stage.publish(&owner, &parcel, "fourth");
    assert_eq!(stage.title(&parcel, "bread"), None);
    assert_eq!(paths(&stage.public(&parcel)), [INDEX]);
}

#[test]
fn a_public_document_holds_what_its_author_published_and_no_more() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    let entry = stage.ready_article(&owner, "bread", "Bread");
    let publication = stage.publish(&owner, &parcel, "first");

    let hidden = [
        entry.to_string(),
        parcel.owner.to_string(),
        parcel.tenant.id.to_string(),
        parcel.site.id.to_string(),
        publication.id.to_string(),
        publication.release.to_string(),
    ];
    for (path, body) in stage.public(&parcel) {
        for identifier in &hidden {
            assert!(!body.contains(identifier), "{path} shows {identifier}");
        }
    }
    assert_eq!(
        stage.get(parcel.host.as_str(), &path_of("bread")).unwrap(),
        r#"{"format":"teigdeig.content-entry/0","schema":"article","schema_version":1,"slug":"bread","fields":{"body":"The body of Bread.","title":"Bread"}}"#
    );
    assert_eq!(
        stage.get(parcel.host.as_str(), INDEX).unwrap(),
        r#"{"format":"teigdeig.content-index/0","entries":[{"schema":"article","slug":"bread","path":"/content/v0/entries/article/bread.json"}]}"#
    );
}

#[test]
fn a_document_that_did_not_change_keeps_its_validator() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    stage.ready_article(&owner, "bread", "Bread");
    stage.publish(&owner, &parcel, "first");

    let validator = |stage: &Stage, path: &str| -> String {
        let answer = stage.ask(parcel.host.as_str(), path);
        assert_eq!(answer.status, 200);
        answer
            .headers
            .iter()
            .find(|(name, _)| *name == "etag")
            .unwrap()
            .1
            .clone()
    };
    let bread = validator(&stage, &path_of("bread"));
    let index = validator(&stage, INDEX);

    stage.ready_article(&owner, "rolls", "Rolls");
    stage.publish(&owner, &parcel, "second");
    // The entry is the same document in both releases; the index is not.
    assert_eq!(validator(&stage, &path_of("bread")), bread);
    assert_ne!(validator(&stage, INDEX), index);

    let revalidated = run(answer(
        &stage.world.bucket,
        &PublicRequest {
            method: Method::Get,
            host: parcel.host.as_str(),
            path: &path_of("bread"),
            if_none_match: Some(&bread),
        },
    ));
    assert_eq!(revalidated.status, 304);
}

#[test]
fn publishing_nothing_is_a_release_with_an_empty_index() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    stage.article(&owner, "draft", "A draft");
    stage.publish(&owner, &parcel, "first");
    assert_eq!(
        stage.get(parcel.host.as_str(), INDEX).unwrap(),
        r#"{"format":"teigdeig.content-index/0","entries":[]}"#
    );
    assert_eq!(paths(&stage.public(&parcel)), [INDEX]);
}

#[test]
fn the_same_journey_gives_the_same_bytes() {
    let journey = || {
        let stage = Stage::new();
        let (parcel, owner) = second_is_due(&stage);
        stage.publish(&owner, &parcel, "second");
        (
            stage.world.registry.dump().unwrap(),
            stage.world.tenant_data.dump().unwrap(),
            stage.world.bucket.snapshot(),
        )
    };
    assert_eq!(journey(), journey());
}

// ------------------------------------------------- requests and their keys

#[test]
fn a_publication_freezes_its_content_when_it_is_requested() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    let bread = stage.ready_article(&owner, "bread", "Bread");

    // The request is accepted and then cannot go on.
    stage
        .world
        .faults
        .arm_named("bucket.create", FaultMode::Before);
    assert!(matches!(
        stage.try_publish(&owner, &parcel, "first"),
        Err(AppError::Unavailable(_))
    ));
    assert!(stage.world.faults.disarm());

    // Meanwhile the content moves on.
    let second = stage.revise(&owner, bread, 1, "Rye bread");
    stage.ready(&owner, bread, Some(second));
    stage.ready_article(&owner, "rolls", "Rolls");

    // The request, made again, publishes what it froze…
    stage.publish(&owner, &parcel, "first");
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Bread"));
    assert_eq!(stage.title(&parcel, "rolls"), None);
    // …and what came later belongs to the next one.
    stage.publish(&owner, &parcel, "second");
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Rye bread"));
    assert_eq!(stage.title(&parcel, "rolls").as_deref(), Some("Rolls"));
}

#[test]
fn a_key_names_one_request() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    stage.ready_article(&owner, "bread", "Bread");
    let first = stage.publish(&owner, &parcel, "first");

    // The same key again is the same publication, and nothing happens twice.
    let before = everything(&stage);
    assert_eq!(stage.publish(&owner, &parcel, "first"), first);
    assert_eq!(before, everything(&stage));
    assert_eq!(stage.pointer(&parcel).generation, 1);

    // The same key for something else is refused.
    let other = request(
        &stage,
        &owner,
        &parcel,
        PublicationRequest::Reactivate(first.release),
        "first",
    );
    assert_eq!(
        other.unwrap_err(),
        AppError::Conflict(Conflict::IdempotencyKeyReused)
    );
    assert_eq!(before, everything(&stage));
}

#[test]
fn a_site_has_one_publication_at_a_time_and_it_can_be_given_up() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let world = &*stage.world;
    let owner = stage.owner(&parcel);
    stage.ready_article(&owner, "bread", "Bread");

    stage
        .world
        .faults
        .arm_named("bucket.create", FaultMode::Before);
    assert!(stage.try_publish(&owner, &parcel, "stuck").is_err());
    assert!(stage.world.faults.disarm());

    // Another request is told which publication is in its way.
    let blocked = stage.try_publish(&owner, &parcel, "next").unwrap_err();
    let AppError::Conflict(Conflict::PublicationInProgress { publication: stuck }) = blocked else {
        panic!("{blocked:?}");
    };
    let open = run(publishing::publication(world, &owner, stuck)).unwrap();
    assert_eq!(open.state, PublicationState::Uploading);

    // Giving it up ends it as failed, and the site is free.
    let given_up = run(publishing::abandon(world, &owner, stuck)).unwrap();
    assert_eq!(failure(&given_up), Some(FailureCode::Abandoned));
    assert!(stage.public(&parcel).is_empty());
    // Its key still names it: the request, made again, does not start over.
    assert_eq!(
        stage.try_publish(&owner, &parcel, "stuck").unwrap(),
        given_up
    );
    // Giving up twice is the same as once.
    assert_eq!(
        run(publishing::abandon(world, &owner, stuck)).unwrap(),
        given_up
    );

    stage.publish(&owner, &parcel, "next");
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Bread"));
}

#[test]
fn a_publication_that_began_to_activate_can_only_be_finished() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let world = &*stage.world;
    let owner = stage.owner(&parcel);
    stage.ready_article(&owner, "bread", "Bread");

    // The answer of the pointer's replacement is lost: nobody knows whether
    // the release is public.
    stage
        .world
        .faults
        .arm_named("bucket.replace", FaultMode::After);
    assert!(stage.try_publish(&owner, &parcel, "first").is_err());
    assert!(stage.world.faults.disarm());
    let open = publications(&stage, &owner, &parcel).remove(0);
    assert_eq!(open.state, PublicationState::Activating);
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Bread"));

    let refused = run(publishing::abandon(world, &owner, open.id)).unwrap_err();
    assert_eq!(refused, AppError::Conflict(Conflict::ActivationStarted));

    let finished = stage.publish(&owner, &parcel, "first");
    assert_eq!(finished.id, open.id);
    assert_eq!(stage.pointer(&parcel).generation, 1);
    // What is published is not given up either, and asking says so: an
    // answer that passed for "given up" would be read as "not public".
    let refused = run(publishing::abandon(world, &owner, open.id)).unwrap_err();
    assert_eq!(refused, AppError::Conflict(Conflict::AlreadyPublished));
    assert_eq!(
        run(publishing::publication(world, &owner, open.id)).unwrap(),
        finished
    );
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Bread"));
}

// ------------------------------------------------- stopping anywhere

/// A site with a first release, and changes that a second publication will
/// make public: one entry revised, one withdrawn, one new.
fn second_is_due(stage: &Stage) -> (Parcel, TenantSession) {
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    let bread = stage.ready_article(&owner, "bread", "Bread");
    let rolls = stage.ready_article(&owner, "rolls", "Rolls");
    stage.publish(&owner, &parcel, "first");
    let second = stage.revise(&owner, bread, 1, "Rye bread");
    stage.ready(&owner, bread, Some(second));
    stage.ready(&owner, rolls, None);
    stage.ready_article(&owner, "cake", "Cake");
    (parcel, owner)
}

/// What a scenario asks for, and what the site is like when it is done.
struct Due {
    parcel: Parcel,
    session: TenantSession,
    what: PublicationRequest,
    generation: u64,
    releases: usize,
    publications: usize,
}

/// Makes one call of the request fail, for every call that the request
/// makes and in both ways, each time in a new and identical world. Whatever
/// fails, the public sees the old state or the new one and never a mixture,
/// and the same request, made again, finishes the publication exactly once.
fn stopping_anywhere(scenario: impl Fn(&Stage) -> Due) {
    let clean = Stage::new();
    let due = scenario(&clean);
    let before = clean.public(&due.parcel);
    clean.world.faults.take_log();
    let done = request(&clean, &due.session, &due.parcel, due.what, "due").unwrap();
    assert_eq!(done.state, PublicationState::Published);
    let calls = clean.world.faults.take_log();
    let after = clean.public(&due.parcel);
    assert_ne!(before, after, "the scenario changes nothing");
    assert!(calls.len() >= 15, "{calls:?}");

    for (at, name) in calls.iter().enumerate() {
        for mode in [FaultMode::Before, FaultMode::After] {
            let stage = Stage::new();
            let due = scenario(&stage);
            let context = format!("call {at} ({name}), {mode:?}");

            stage.world.faults.arm(at, mode);
            let stopped = request(&stage, &due.session, &due.parcel, due.what, "due");
            assert!(stage.world.faults.disarm(), "{context}: not reached");
            assert!(
                matches!(stopped, Err(AppError::Unavailable(_))),
                "{context}: {stopped:?}"
            );
            let seen = stage.public(&due.parcel);
            assert!(
                seen == before || seen == after,
                "{context}: the public sees a mixture"
            );
            nothing_failed_is_public(&stage, &due.session, &due.parcel);

            let finished = request(&stage, &due.session, &due.parcel, due.what, "due").unwrap();
            assert_eq!(finished.state, PublicationState::Published, "{context}");
            assert_eq!(stage.public(&due.parcel), after, "{context}");
            assert_eq!(
                stage.pointer(&due.parcel).generation,
                due.generation,
                "{context}"
            );
            assert_eq!(
                stage.pointer(&due.parcel).active.unwrap().release,
                finished.release
            );
            assert_eq!(
                releases(&stage, &due.session, &due.parcel).len(),
                due.releases,
                "{context}"
            );
            let all = publications(&stage, &due.session, &due.parcel);
            assert_eq!(all.len(), due.publications, "{context}");
            assert!(all.iter().all(|publication| publication.state.is_final()));
            nothing_failed_is_public(&stage, &due.session, &due.parcel);

            // Once more changes nothing at all.
            let settled = everything(&stage);
            assert_eq!(
                request(&stage, &due.session, &due.parcel, due.what, "due").unwrap(),
                finished
            );
            assert_eq!(settled, everything(&stage), "{context}");
        }
    }
}

#[test]
fn a_first_publication_that_stops_anywhere_changes_nothing_or_everything() {
    stopping_anywhere(|stage| {
        let parcel = stage.parcel("north");
        let session = stage.owner(&parcel);
        stage.ready_article(&session, "bread", "Bread");
        stage.ready_article(&session, "rolls", "Rolls");
        Due {
            parcel,
            session,
            what: PublicationRequest::Publish,
            generation: 1,
            releases: 1,
            publications: 1,
        }
    });
}

#[test]
fn a_later_publication_that_stops_anywhere_changes_nothing_or_everything() {
    stopping_anywhere(|stage| {
        let (parcel, session) = second_is_due(stage);
        Due {
            parcel,
            session,
            what: PublicationRequest::Publish,
            generation: 2,
            releases: 2,
            publications: 2,
        }
    });
}

#[test]
fn a_reactivation_that_stops_anywhere_changes_nothing_or_everything() {
    stopping_anywhere(|stage| {
        let (parcel, session) = second_is_due(stage);
        stage.publish(&session, &parcel, "second");
        let first = releases(stage, &session, &parcel).remove(1);
        Due {
            parcel,
            session,
            what: PublicationRequest::Reactivate(first.id),
            generation: 3,
            releases: 2,
            publications: 3,
        }
    });
}

// ------------------------------------------------- going back

#[test]
fn an_earlier_release_can_be_served_again() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let old = stage.public(&parcel);
    let second = stage.publish(&owner, &parcel, "second");
    let new = stage.public(&parcel);
    let first = releases(&stage, &owner, &parcel).remove(1);
    assert_ne!(first.id, second.release);

    let back = request(
        &stage,
        &owner,
        &parcel,
        PublicationRequest::Reactivate(first.id),
        "back",
    )
    .unwrap();
    assert_eq!(back.state, PublicationState::Published);
    assert_eq!(back.release, first.id);
    // A publication says which manifest it serves, whichever kind it is.
    assert_eq!(
        back.manifest,
        Some((first.manifest_sha256, first.manifest_bytes))
    );
    assert_ne!(back.manifest, second.manifest);
    assert_eq!(stage.public(&parcel), old);
    assert_eq!(stage.pointer(&parcel).generation, 3);
    // Going back makes no release: it serves one.
    assert_eq!(releases(&stage, &owner, &parcel).len(), 2);
    // What is marked ready did not go back with the site.
    assert_eq!(stage.title(&parcel, "bread").as_deref(), Some("Bread"));

    let forth = request(
        &stage,
        &owner,
        &parcel,
        PublicationRequest::Reactivate(second.release),
        "forth",
    )
    .unwrap();
    assert_eq!(forth.state, PublicationState::Published);
    assert_eq!(stage.public(&parcel), new);
    assert_eq!(stage.pointer(&parcel).generation, 4);

    // Asking for the release that is served succeeds and changes nothing.
    let same = request(
        &stage,
        &owner,
        &parcel,
        PublicationRequest::Reactivate(second.release),
        "same",
    )
    .unwrap();
    assert_eq!(same.state, PublicationState::Published);
    assert_eq!(stage.public(&parcel), new);
    assert_eq!(stage.pointer(&parcel).generation, 4);

    // Serving what is served already is done without writing the pointer.
    request(
        &stage,
        &owner,
        &parcel,
        PublicationRequest::Reactivate(second.release),
        "same",
    )
    .unwrap();
    assert_eq!(stage.pointer(&parcel).generation, 4);
}

#[test]
fn a_release_that_is_not_one_of_the_site_cannot_be_served() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let unknown =
        teigdeig_core::id::ReleaseId::from_parts(teigdeig_core::time::Timestamp::EPOCH, 5);
    let before = everything(&stage);
    let refused = request(
        &stage,
        &owner,
        &parcel,
        PublicationRequest::Reactivate(unknown),
        "back",
    );
    assert!(matches!(refused, Err(AppError::Invalid(_))), "{refused:?}");
    assert_eq!(before, everything(&stage));
}

// ------------------------------------------------- writers that were delayed

/// The writer of a second publication is held up at one moment of its
/// activation. While it waits, the same request is made again and finishes
/// the publication, and a third publication follows. Whenever the writer
/// was held up, it must write nothing when it goes on: the site serves the
/// third release.
#[test]
fn a_writer_that_was_delayed_cannot_move_a_site_back() {
    // Held up before it reads the pointer, and after it decided to replace it.
    for moment in [Held::Get, Held::Replace] {
        let stage = Stage::new();
        let parcel = stage.parcel("north");
        let owner = stage.owner(&parcel);
        let bread = stage.ready_article(&owner, "bread", "First bread");
        stage.publish(&owner, &parcel, "first");
        let second = stage.revise(&owner, bread, 1, "Second bread");
        stage.ready(&owner, bread, Some(second));

        let (other, site) = (stage.clone(), parcel.clone());
        let pointer = keys::pointer(parcel.tenant.id, parcel.site.id);
        stage.world.bucket.before_next(moment, &pointer, move || {
            let owner = other.owner(&site);
            other.publish(&owner, &site, "second");
            let third = other.revise(&owner, bread, second, "Third bread");
            other.ready(&owner, bread, Some(third));
            other.publish(&owner, &site, "third");
            assert_eq!(other.title(&site, "bread").as_deref(), Some("Third bread"));
        });

        let late = stage.publish(&owner, &parcel, "second");
        assert_eq!(
            stage.title(&parcel, "bread").as_deref(),
            Some("Third bread"),
            "{moment:?}"
        );
        let pointer = stage.pointer(&parcel);
        assert_eq!(pointer.generation, 3, "{moment:?}");
        assert_ne!(pointer.active.unwrap().release, late.release);
        assert_eq!(releases(&stage, &owner, &parcel).len(), 3);
    }
}

#[test]
fn two_writers_of_one_publication_activate_it_once() {
    for moment in [Held::Get, Held::Replace] {
        let stage = Stage::new();
        let (parcel, owner) = second_is_due(&stage);
        let (other, site) = (stage.clone(), parcel.clone());
        let pointer = keys::pointer(parcel.tenant.id, parcel.site.id);
        stage.world.bucket.before_next(moment, &pointer, move || {
            let owner = other.owner(&site);
            other.publish(&owner, &site, "second");
        });
        let published = stage.publish(&owner, &parcel, "second");
        let pointer = stage.pointer(&parcel);
        assert_eq!(pointer.generation, 2, "{moment:?}");
        assert_eq!(pointer.active.unwrap().release, published.release);
        assert_eq!(releases(&stage, &owner, &parcel).len(), 2);
    }
}

#[test]
fn inputs_that_change_under_a_publication_fail_it() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let public = stage.public(&parcel);

    // The publication recorded what it built and stops before it writes.
    stage
        .world
        .faults
        .arm_named("bucket.create", FaultMode::Before);
    assert!(stage.try_publish(&owner, &parcel, "second").is_err());
    assert!(stage.world.faults.disarm());
    // Only something outside the product can change a stored revision.
    stage
        .world
        .tenant_data
        .raw(r#"UPDATE revisions SET fields = '{"body":"Changed.","title":"Changed"}' WHERE number = 2"#)
        .unwrap();

    stage.world.faults.take_log();
    let failed = stage.try_publish(&owner, &parcel, "second").unwrap();
    let log = stage.world.faults.take_log();
    assert_eq!(failure(&failed), Some(FailureCode::NotDeterministic));
    // What it would have written is not what it recorded, so it writes
    // nothing at all.
    assert_eq!(
        (count(&log, "bucket.create"), count(&log, "bucket.replace")),
        (0, 0),
        "{log:?}"
    );
    assert_eq!(stage.public(&parcel), public);
}

/// The statement that asks for a publication refuses a second open one by
/// its own condition, and never reaches the index. So the index is asked
/// here by a plain insert.
#[test]
fn the_database_keeps_one_open_publication_for_a_site() {
    let stage = Stage::new();
    let data = &stage.world.tenant_data;
    let insert = |id: &str, site: &str, state: PublicationState| {
        data.raw(&format!(
            "INSERT INTO publications (tenant_id, id, site_id, kind, state, idempotency_key, \
             release_id, requested_by, requested_at_ms, updated_at_ms) VALUES ('ten_a', '{id}', \
             '{site}', 'publish', '{}', '{id}', 'rel_a', 'pri_a', 0, 0)",
            state.name()
        ))
    };
    let open_states = PublicationState::ALL
        .into_iter()
        .filter(|state| !state.is_final());
    for open in open_states {
        for ended in [PublicationState::Published, PublicationState::Failed] {
            let site = format!("sit_{}_{}", open.name(), ended.name());
            let (first, second) = (format!("{site}_first"), format!("{site}_second"));
            insert(&first, &site, open).unwrap();

            let refused = insert(&second, &site, PublicationState::Requested).expect_err(&format!(
                "a second open publication beside one {}",
                open.name()
            ));
            assert!(
                refused.to_string().contains(
                    "UNIQUE constraint failed: publications.tenant_id, publications.site_id"
                ),
                "{refused}"
            );

            data.raw(&format!(
                "UPDATE publications SET state = '{}' WHERE id = '{first}'",
                ended.name()
            ))
            .unwrap();
            insert(&second, &site, PublicationState::Requested).unwrap();
        }
    }
}

// ------------------------------------------------- what does not verify

/// Starts the second publication and stops it after its objects are
/// written, before they are verified. Returns the publication.
fn stopped_before_verifying(
    stage: &Stage,
    parcel: &Parcel,
    owner: &TenantSession,
) -> PublicationRecord {
    stage
        .world
        .faults
        .arm_named("bucket.get", FaultMode::Before);
    assert!(stage.try_publish(owner, parcel, "second").is_err());
    assert!(stage.world.faults.disarm());
    let open = publications(stage, owner, parcel).remove(0);
    assert_eq!(open.state, PublicationState::Verifying);
    open
}

/// The key of the object that holds an entry's document in a release.
fn object_of(
    stage: &Stage,
    parcel: &Parcel,
    publication: &PublicationRecord,
    name: &str,
) -> String {
    let manifest = stage
        .world
        .bucket
        .peek(&keys::manifest(
            parcel.tenant.id,
            parcel.site.id,
            publication.release,
        ))
        .unwrap();
    let manifest = Manifest::from_bytes(&manifest).unwrap();
    let (_, document) = manifest
        .documents
        .iter()
        .find(|(path, _)| path.as_str() == path_of(name))
        .unwrap();
    keys::blob(parcel.tenant.id, &document.sha256)
}

#[test]
fn a_release_that_does_not_verify_is_never_served() {
    for damage in [Some(b"spoiled".to_vec()), None] {
        let stage = Stage::new();
        let (parcel, owner) = second_is_due(&stage);
        let before = stage.public(&parcel);
        let open = stopped_before_verifying(&stage, &parcel, &owner);
        let object = object_of(&stage, &parcel, &open, "cake");
        let intact = stage.world.bucket.peek(&object).unwrap();
        stage.world.bucket.tamper(&object, damage);

        let failed = stage.try_publish(&owner, &parcel, "second").unwrap();
        assert_eq!(failure(&failed), Some(FailureCode::IntegrityMismatch));
        assert_eq!(stage.public(&parcel), before);
        assert_eq!(stage.pointer(&parcel).generation, 1);
        assert_eq!(releases(&stage, &owner, &parcel).len(), 1);

        // While the object is damaged, a publication that needs it fails
        // too: an object is never overwritten. Repaired, it goes through.
        if stage.world.bucket.peek(&object).is_some() {
            let again = stage.try_publish(&owner, &parcel, "third").unwrap();
            assert_eq!(failure(&again), Some(FailureCode::IntegrityMismatch));
            assert_eq!(stage.public(&parcel), before);
        }
        stage.world.bucket.tamper(&object, Some(intact));
        stage.publish(&owner, &parcel, "fourth");
        assert_eq!(stage.title(&parcel, "cake").as_deref(), Some("Cake"));
    }
}

/// What is stored has the size of what was written and another content, and
/// a digest that is right for that content: only a comparison with the digest
/// of the manifest tells the two apart.
#[test]
fn a_document_with_another_digest_fails_verification() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let before = stage.public(&parcel);
    let open = stopped_before_verifying(&stage, &parcel, &owner);
    let object = object_of(&stage, &parcel, &open, "cake");
    let mut other = stage.world.bucket.peek(&object).unwrap();
    other[0] ^= 1;
    stage.world.bucket.tamper(&object, Some(other));

    let failed = stage.try_publish(&owner, &parcel, "second").unwrap();
    assert_eq!(
        failed.failure,
        Some((
            FailureCode::IntegrityMismatch,
            format!("the object {object} has another digest")
        ))
    );
    assert_eq!(stage.public(&parcel), before);
}

#[test]
fn a_damaged_release_cannot_be_served_again() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let world = &*stage.world;
    let second = stage.publish(&owner, &parcel, "second");
    let first = releases(&stage, &owner, &parcel).remove(1);
    let public = stage.public(&parcel);

    // One document of the first release is lost.
    let publication = run(publishing::publication(world, &owner, first.publication)).unwrap();
    stage
        .world
        .bucket
        .tamper(&object_of(&stage, &parcel, &publication, "rolls"), None);

    let back = request(
        &stage,
        &owner,
        &parcel,
        PublicationRequest::Reactivate(first.id),
        "back",
    )
    .unwrap();
    assert_eq!(failure(&back), Some(FailureCode::IntegrityMismatch));
    assert_eq!(stage.public(&parcel), public);
    assert_eq!(
        stage.pointer(&parcel).active.unwrap().release,
        second.release
    );
}

#[test]
fn stored_content_that_no_longer_fits_its_schema_fails_the_publication() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let public = stage.public(&parcel);
    // Only something outside the product can store such a revision.
    stage
        .world
        .tenant_data
        .raw(r#"UPDATE revisions SET fields = '{"title":5}' WHERE number = 2"#)
        .unwrap();
    let objects = stage.world.bucket.snapshot();

    let failed = stage.try_publish(&owner, &parcel, "second").unwrap();
    assert_eq!(failure(&failed), Some(FailureCode::InvalidContent));
    let detail = &failed.failure.as_ref().unwrap().1;
    assert!(detail.contains("article/bread"), "{detail}");
    // Nothing was written, and the site serves what it served.
    assert_eq!(objects, stage.world.bucket.snapshot());
    assert_eq!(stage.public(&parcel), public);
}

#[test]
fn a_release_has_a_largest_size() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    // One document is the index.
    for number in 1..MAX_DOCUMENTS {
        stage.ready_article(
            &owner,
            &format!("entry-{number}"),
            &format!("Entry {number}"),
        );
    }
    let full = stage.publish(&owner, &parcel, "full");
    let release = releases(&stage, &owner, &parcel).remove(0);
    assert_eq!(
        (release.id, release.documents as usize),
        (full.release, MAX_DOCUMENTS)
    );
    let public = stage.public(&parcel);
    assert_eq!(public.len(), MAX_DOCUMENTS);

    stage.ready_article(&owner, "one-more", "One more");
    let failed = stage.try_publish(&owner, &parcel, "too-many").unwrap();
    assert_eq!(failure(&failed), Some(FailureCode::TooManyDocuments));
    assert_eq!(stage.public(&parcel), public);
}

#[test]
fn a_pointer_that_cannot_be_read_is_never_overwritten() {
    for damage in [Some(b"not a pointer".to_vec()), None] {
        let stage = Stage::new();
        let (parcel, owner) = second_is_due(&stage);
        let pointer = keys::pointer(parcel.tenant.id, parcel.site.id);
        stage.world.bucket.tamper(&pointer, damage.clone());

        let refused = stage.try_publish(&owner, &parcel, "second");
        assert!(matches!(refused, Err(AppError::Corrupt(_))), "{refused:?}");
        assert_eq!(stage.world.bucket.peek(&pointer), damage);
        // The public is told that the site is unavailable, not that it is gone.
        assert_eq!(stage.ask(parcel.host.as_str(), INDEX).status, 503);
    }
}

// ------------------------------------------------- failed means not public

/// A publication fails before its activation only.
///
/// Two requests work on one publication. The first is held up while it
/// verifies. Meanwhile the second verifies, begins the activation and
/// replaces the pointer — and never learns that it did. Then the first goes
/// on and finds the release damaged. What it found is about a state that
/// the publication has left: the release is public, and the publication
/// must not say that it failed.
#[test]
fn a_publication_whose_pointer_is_written_never_ends_as_failed() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let open = stopped_before_verifying(&stage, &parcel, &owner);
    let manifest = keys::manifest(parcel.tenant.id, parcel.site.id, open.release);
    let intact = stage.world.bucket.peek(&manifest).unwrap();

    let (other, site, key) = (stage.clone(), parcel.clone(), manifest.clone());
    stage
        .world
        .bucket
        .before_next(Held::Get, &manifest, move || {
            let owner = other.owner(&site);
            other
                .world
                .faults
                .arm_named("bucket.replace", FaultMode::After);
            let lost = other.try_publish(&owner, &site, "second");
            assert!(matches!(lost, Err(AppError::Unavailable(_))), "{lost:?}");
            assert!(other.world.faults.disarm());
            // The pointer names the release, and nobody was told.
            assert_eq!(other.pointer(&site).generation, 2);
            // Now the release is damaged under the writer that is waiting.
            other.world.bucket.tamper(&key, Some(b"{}".to_vec()));
        });

    let late = stage.try_publish(&owner, &parcel, "second").unwrap();
    assert_eq!(late.id, open.id);
    assert_eq!(
        late.state,
        PublicationState::Published,
        "{:?}",
        late.failure
    );
    assert_eq!(stage.pointer(&parcel).active.unwrap().release, late.release);
    nothing_failed_is_public(&stage, &owner, &parcel);
    assert_eq!(releases(&stage, &owner, &parcel).len(), 2);

    // The damage is real, and the public path says so until it is mended.
    assert_eq!(stage.ask(parcel.host.as_str(), INDEX).status, 503);
    stage.world.bucket.tamper(&manifest, Some(intact));
    assert_eq!(stage.title(&parcel, "cake").as_deref(), Some("Cake"));
}

#[test]
fn what_was_found_in_a_state_that_a_publication_has_left_is_not_recorded() {
    // The same race, with the other request finishing the publication.
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let open = stopped_before_verifying(&stage, &parcel, &owner);
    let manifest = keys::manifest(parcel.tenant.id, parcel.site.id, open.release);
    let intact = stage.world.bucket.peek(&manifest).unwrap();

    let (other, site, key) = (stage.clone(), parcel.clone(), manifest.clone());
    stage
        .world
        .bucket
        .before_next(Held::Get, &manifest, move || {
            let owner = other.owner(&site);
            other.publish(&owner, &site, "second");
            other.world.bucket.tamper(&key, Some(b"{}".to_vec()));
        });

    let late = stage.try_publish(&owner, &parcel, "second").unwrap();
    assert_eq!(late.state, PublicationState::Published);
    assert_eq!(late.failure, None);
    assert_eq!(stage.pointer(&parcel).generation, 2);
    stage.world.bucket.tamper(&manifest, Some(intact));
    assert_eq!(stage.title(&parcel, "cake").as_deref(), Some("Cake"));
}

#[test]
fn a_publication_that_is_given_up_under_a_writer_stays_given_up() {
    // A writer verifies; meanwhile a member gives the publication up. The
    // writer must not move it on, and nothing becomes public.
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let before = stage.public(&parcel);
    let open = stopped_before_verifying(&stage, &parcel, &owner);
    let manifest = keys::manifest(parcel.tenant.id, parcel.site.id, open.release);

    let (other, site) = (stage.clone(), parcel.clone());
    stage
        .world
        .bucket
        .before_next(Held::Get, &manifest, move || {
            let owner = other.owner(&site);
            let given_up = run(publishing::abandon(&*other.world, &owner, open.id)).unwrap();
            assert_eq!(failure(&given_up), Some(FailureCode::Abandoned));
        });

    let late = stage.try_publish(&owner, &parcel, "second").unwrap();
    assert_eq!(failure(&late), Some(FailureCode::Abandoned));
    assert_eq!(stage.public(&parcel), before);
    assert_eq!(stage.pointer(&parcel).generation, 1);
    assert_eq!(releases(&stage, &owner, &parcel).len(), 1);
}

#[test]
fn a_reactivation_that_was_delayed_cannot_move_a_site_back() {
    for moment in [Held::Get, Held::Replace] {
        let stage = Stage::new();
        let (parcel, owner) = second_is_due(&stage);
        stage.publish(&owner, &parcel, "second");
        let first = releases(&stage, &owner, &parcel).remove(1);

        let (other, site) = (stage.clone(), parcel.clone());
        let pointer = keys::pointer(parcel.tenant.id, parcel.site.id);
        stage.world.bucket.before_next(moment, &pointer, move || {
            let owner = other.owner(&site);
            // The same request, made again, finishes the reactivation…
            let back = other
                .request(
                    &owner,
                    &site,
                    PublicationRequest::Reactivate(first.id),
                    "back",
                )
                .unwrap();
            assert_eq!(back.publication.state, PublicationState::Published);
            assert_eq!(other.title(&site, "bread").as_deref(), Some("Bread"));
            // …and a third release follows.
            other.ready_article(&owner, "third", "Third");
            other.publish(&owner, &site, "third");
        });

        let late = request(
            &stage,
            &owner,
            &parcel,
            PublicationRequest::Reactivate(first.id),
            "back",
        )
        .unwrap();
        assert_eq!(late.state, PublicationState::Published, "{moment:?}");
        // The site serves the third release, and not the first again.
        assert_eq!(
            stage.title(&parcel, "third").as_deref(),
            Some("Third"),
            "{moment:?}"
        );
        let pointer = stage.pointer(&parcel);
        assert_eq!(pointer.generation, 4, "{moment:?}");
        assert_ne!(pointer.active.unwrap().release, first.id);
    }
}

#[test]
fn a_pointer_that_keeps_changing_stops_the_request_and_not_the_publication() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let pointer = keys::pointer(parcel.tenant.id, parcel.site.id);

    // Something replaces the pointer every time the writer is about to.
    for _ in 0..3 {
        let (other, site, key) = (stage.clone(), parcel.clone(), pointer.clone());
        stage
            .world
            .bucket
            .before_next(Held::Replace, &pointer, move || {
                let current = other.pointer(&site);
                let active = current.active.unwrap();
                let moved = current.advanced(active, Timestamp::EPOCH).to_bytes();
                other.world.bucket.tamper(&key, Some(moved));
            });
    }
    let stopped = stage.try_publish(&owner, &parcel, "second");
    assert!(
        matches!(stopped, Err(AppError::Unavailable(_))),
        "{stopped:?}"
    );
    // The writer gave up after three tries and wrote nothing.
    assert_eq!(stage.pointer(&parcel).generation, 4);
    let open = publications(&stage, &owner, &parcel).remove(0);
    assert_eq!(open.state, PublicationState::Activating);
    assert_eq!(stage.title(&parcel, "cake"), None);

    // The same request finishes the publication.
    let finished = stage.publish(&owner, &parcel, "second");
    assert_eq!(finished.id, open.id);
    assert_eq!(stage.pointer(&parcel).generation, 5);
    assert_eq!(stage.title(&parcel, "cake").as_deref(), Some("Cake"));
}

// ------------------------------------------------- what a request costs

#[test]
fn a_request_says_whether_it_made_its_publication() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    stage.ready_article(&owner, "bread", "Bread");

    let first = stage
        .request(&owner, &parcel, PublicationRequest::Publish, "first")
        .unwrap();
    assert!(first.made);
    let again = stage
        .request(&owner, &parcel, PublicationRequest::Publish, "first")
        .unwrap();
    assert!(!again.made);
    assert_eq!(again.publication, first.publication);

    // A request that made its publication and could not finish it does not
    // make it again.
    stage
        .world
        .faults
        .arm_named("bucket.create", FaultMode::Before);
    assert!(
        stage
            .request(&owner, &parcel, PublicationRequest::Publish, "second")
            .is_err()
    );
    assert!(stage.world.faults.disarm());
    let continued = stage
        .request(&owner, &parcel, PublicationRequest::Publish, "second")
        .unwrap();
    assert!(!continued.made);
    assert_eq!(continued.publication.state, PublicationState::Published);
    assert_eq!(publications(&stage, &owner, &parcel).len(), 2);
}

#[test]
fn a_publication_reads_its_inputs_once_and_asks_the_bucket_twice_for_each_document() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    for name in ["bread", "rolls", "cake"] {
        stage.ready_article(&owner, name, name);
    }
    stage.world.faults.take_log();
    stage.publish(&owner, &parcel, "first");
    let log = stage.world.faults.take_log();

    // Three entries and the index: four documents.
    let documents = 4;
    assert_eq!(count(&log, "INPUT_TOTALS"), 1, "{log:?}");
    assert_eq!(count(&log, "INPUTS"), 1, "{log:?}");
    // Every document and the manifest are written once…
    assert_eq!(count(&log, "bucket.create"), documents + 1, "{log:?}");
    // …and every document is confirmed once, with the manifest read once
    // and the pointer read once.
    assert_eq!(count(&log, "bucket.head"), documents, "{log:?}");
    assert_eq!(count(&log, "bucket.get"), 2, "{log:?}");
    assert_eq!(count(&log, "bucket.replace"), 1, "{log:?}");

    // A second release that shares three documents costs the same: nothing
    // is skipped because it was there, and nothing is asked twice.
    stage.ready_article(&owner, "scones", "Scones");
    stage.world.faults.take_log();
    stage.publish(&owner, &parcel, "second");
    let log = stage.world.faults.take_log();
    let documents = 5;
    assert_eq!(count(&log, "bucket.create"), documents + 1, "{log:?}");
    assert_eq!(count(&log, "bucket.head"), documents, "{log:?}");
    assert_eq!(count(&log, "INPUTS"), 1, "{log:?}");
}

#[test]
fn a_publication_with_too_many_entries_fails_without_reading_any() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    // Five more entries than a release can hold.
    let ready = MAX_DOCUMENTS + 4;
    for number in 0..ready {
        stage.ready_article(&owner, &format!("entry-{number}"), "An entry");
    }
    stage.world.faults.take_log();
    let failed = stage.try_publish(&owner, &parcel, "too-many").unwrap();
    let log = stage.world.faults.take_log();

    assert_eq!(failure(&failed), Some(FailureCode::TooManyDocuments));
    assert_eq!(count(&log, "INPUT_TOTALS"), 1, "{log:?}");
    assert_eq!(count(&log, "INPUTS"), 0, "the inputs were read: {log:?}");
    assert!(
        !log.iter().any(|call| call.starts_with("bucket.")),
        "{log:?}"
    );
    // Not even all of them were frozen: one more than fits is enough to
    // know that there are too many.
    assert_eq!(
        stage
            .world
            .tenant_data
            .number("SELECT COUNT(*) FROM publication_inputs")
            .unwrap(),
        i64::try_from(MAX_DOCUMENTS).unwrap()
    );
    assert!(stage.public(&parcel).is_empty());
}

#[test]
fn a_publication_that_is_too_large_fails_without_reading_its_inputs() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    // The largest body that an article may have, as often as it takes.
    let body = "x".repeat(60_000);
    let entries = MAX_RELEASE_BYTES / body.len() + 1;
    assert!(entries < MAX_DOCUMENTS, "the test is about size");
    for number in 0..entries {
        let serde_json::Value::Object(fields) = json!({ "title": "Large", "body": body }) else {
            panic!("an object");
        };
        let entry = run(authoring::create_entry(
            &*stage.world,
            &owner,
            NewEntry {
                schema: "article".into(),
                slug: slug(&format!("entry-{number}")),
                fields,
            },
        ))
        .unwrap();
        stage.ready(&owner, entry.entry.id, Some(1));
    }

    stage.world.faults.take_log();
    let failed = stage.try_publish(&owner, &parcel, "too-large").unwrap();
    let log = stage.world.faults.take_log();
    assert_eq!(failure(&failed), Some(FailureCode::ReleaseTooLarge));
    assert_eq!(count(&log, "INPUT_TOTALS"), 1, "{log:?}");
    assert_eq!(count(&log, "INPUTS"), 0, "the inputs were read: {log:?}");
    assert!(
        !log.iter().any(|call| call.starts_with("bucket.")),
        "{log:?}"
    );
    assert!(stage.public(&parcel).is_empty());

    // One entry fewer is ready, and the release fits.
    let last = run(authoring::entries(&*stage.world, &owner))
        .unwrap()
        .items
        .remove(0);
    stage.ready(&owner, last.id, None);
    stage.publish(&owner, &parcel, "fits");
    assert_eq!(stage.public(&parcel).len(), entries);
}

#[test]
fn an_object_without_a_digest_is_not_a_document() {
    // The bytes are right, and the bucket cannot say so: the object was
    // not written as a publication writes. It does not verify.
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let before = stage.public(&parcel);
    let open = stopped_before_verifying(&stage, &parcel, &owner);
    let object = object_of(&stage, &parcel, &open, "cake");
    let bytes = stage.world.bucket.peek(&object).unwrap();
    stage.world.bucket.tamper_without_digest(&object, bytes);

    let failed = stage.try_publish(&owner, &parcel, "second").unwrap();
    assert_eq!(failure(&failed), Some(FailureCode::IntegrityMismatch));
    let detail = &failed.failure.as_ref().unwrap().1;
    assert!(detail.contains("has another digest"), "{detail}");
    assert_eq!(stage.public(&parcel), before);
}

// ------------------------------------------------- requests that meet

#[test]
fn the_same_request_twice_at_once_is_one_publication() {
    let stage = Stage::new();
    let parcel = stage.parcel("north");
    let owner = stage.owner(&parcel);
    stage.ready_article(&owner, "bread", "Bread");

    // Between the lookup of the key and the insertion, the same request
    // arrives and is served completely.
    let (other, site) = (stage.clone(), parcel.clone());
    stage
        .world
        .tenant_data
        .before_next("batch:FREEZE_INPUTS", move || {
            let owner = other.owner(&site);
            let first = other
                .request(&owner, &site, PublicationRequest::Publish, "once")
                .unwrap();
            assert!(first.made);
        });
    let second = stage
        .request(&owner, &parcel, PublicationRequest::Publish, "once")
        .unwrap();
    assert!(!second.made);
    assert_eq!(second.publication.state, PublicationState::Published);
    assert_eq!(publications(&stage, &owner, &parcel).len(), 1);
    assert_eq!(stage.pointer(&parcel).generation, 1);
}

#[test]
fn a_key_that_another_request_took_in_the_same_moment_is_refused() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);
    let first = releases(&stage, &owner, &parcel).remove(0);

    let (other, site) = (stage.clone(), parcel.clone());
    stage
        .world
        .tenant_data
        .before_next("batch:FREEZE_INPUTS", move || {
            let owner = other.owner(&site);
            other
                .request(
                    &owner,
                    &site,
                    PublicationRequest::Reactivate(first.id),
                    "shared",
                )
                .unwrap();
        });
    let refused = stage.request(&owner, &parcel, PublicationRequest::Publish, "shared");
    assert_eq!(
        refused.unwrap_err(),
        AppError::Conflict(Conflict::IdempotencyKeyReused)
    );
    // The publish was not made: what is ready is still not public.
    assert_eq!(stage.title(&parcel, "cake"), None);
}

#[test]
fn a_request_that_meets_another_publication_is_told_which() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);

    // Another publication of the site begins in the same moment, and stops.
    let (other, site) = (stage.clone(), parcel.clone());
    stage
        .world
        .tenant_data
        .before_next("batch:FREEZE_INPUTS", move || {
            let owner = other.owner(&site);
            other
                .world
                .faults
                .arm_named("bucket.create", FaultMode::Before);
            assert!(other.try_publish(&owner, &site, "theirs").is_err());
            assert!(other.world.faults.disarm());
        });
    let refused = stage
        .request(&owner, &parcel, PublicationRequest::Publish, "ours")
        .unwrap_err();
    let open = publications(&stage, &owner, &parcel).remove(0);
    assert_eq!(
        refused,
        AppError::Conflict(Conflict::PublicationInProgress {
            publication: open.id
        })
    );
    assert_eq!(open.key.as_str(), "theirs");
    assert_eq!(publications(&stage, &owner, &parcel).len(), 2);
}

#[test]
fn a_request_that_just_missed_another_publication_is_asked_to_come_again() {
    let stage = Stage::new();
    let (parcel, owner) = second_is_due(&stage);

    // Another publication is in the way when this one is to be stored…
    let (other, site) = (stage.clone(), parcel.clone());
    stage
        .world
        .tenant_data
        .before_next("batch:FREEZE_INPUTS", move || {
            let owner = other.owner(&site);
            other
                .world
                .faults
                .arm_named("bucket.create", FaultMode::Before);
            assert!(other.try_publish(&owner, &site, "theirs").is_err());
            assert!(other.world.faults.disarm());
        });
    // …and finished when this request looks for it.
    let (other, site) = (stage.clone(), parcel.clone());
    stage
        .world
        .tenant_data
        .before_next("OPEN_PUBLICATION", move || {
            let owner = other.owner(&site);
            other.publish(&owner, &site, "theirs");
        });

    let missed = stage.request(&owner, &parcel, PublicationRequest::Publish, "ours");
    assert!(
        matches!(missed, Err(AppError::Unavailable(_))),
        "{missed:?}"
    );
    // Nothing of this request was stored: it is made again, and is new.
    let again = stage
        .request(&owner, &parcel, PublicationRequest::Publish, "ours")
        .unwrap();
    assert!(again.made);
    assert_eq!(again.publication.state, PublicationState::Published);
    assert_eq!(stage.pointer(&parcel).generation, 3);
}
