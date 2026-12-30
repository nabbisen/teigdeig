//! The double must behave as the publication assumes of the real bucket;
//! these tests pin that behaviour down.

use std::cell::Cell;
use std::rc::Rc;

use teigdeig_app::ports::{Bucket, Created, NewObject, Replaced};
use teigdeig_core::digest::Sha256;

use super::{Held, MemoryBucket};
use crate::faults::{FaultMode, Faults};
use crate::run;

fn bucket() -> (MemoryBucket, Rc<Faults>) {
    let faults = Rc::new(Faults::default());
    (MemoryBucket::new(Rc::clone(&faults)), faults)
}

fn etag(bucket: &MemoryBucket, key: &str) -> String {
    run(bucket.head(key)).unwrap().expect("an object").etag
}

#[test]
fn create_writes_only_when_the_key_is_free() {
    let (bucket, _) = bucket();
    assert_eq!(
        run(bucket.create("k", NewObject::json(b"one"))).unwrap(),
        Created::Stored
    );
    assert_eq!(
        run(bucket.create("k", NewObject::json(b"two"))).unwrap(),
        Created::AlreadyExists
    );
    assert_eq!(bucket.peek("k"), Some(b"one".to_vec()));
}

#[test]
fn replace_writes_only_over_the_version_that_was_read() {
    let (bucket, _) = bucket();
    // Nothing is there: nothing is written, whatever the version.
    assert_eq!(
        run(bucket.replace("k", "anything", NewObject::json(b"one"))).unwrap(),
        Replaced::Conflict
    );
    assert_eq!(bucket.peek("k"), None);

    run(bucket.create("k", NewObject::json(b"one"))).unwrap();
    let first = etag(&bucket, "k");
    assert_eq!(
        run(bucket.replace("k", &first, NewObject::json(b"two"))).unwrap(),
        Replaced::Stored
    );
    // The version that was replaced no longer opens the key.
    assert_eq!(
        run(bucket.replace("k", &first, NewObject::json(b"three"))).unwrap(),
        Replaced::Conflict
    );
    assert_eq!(bucket.peek("k"), Some(b"two".to_vec()));
}

#[test]
fn the_version_of_an_object_follows_its_bytes() {
    let (bucket, _) = bucket();
    run(bucket.create("a", NewObject::json(b"same"))).unwrap();
    run(bucket.create("b", NewObject::json(b"same"))).unwrap();
    run(bucket.create("c", NewObject::json(b"other"))).unwrap();
    assert_eq!(etag(&bucket, "a"), etag(&bucket, "b"));
    assert_ne!(etag(&bucket, "a"), etag(&bucket, "c"));
}

#[test]
fn a_write_whose_digest_does_not_match_is_refused() {
    let (bucket, _) = bucket();
    let wrong = NewObject {
        body: b"one",
        sha256: Sha256::of(b"two"),
        content_type: "application/json",
    };
    assert!(run(bucket.create("k", wrong)).is_err());
    assert_eq!(bucket.peek("k"), None);
}

#[test]
fn head_and_get_describe_what_is_stored() {
    let (bucket, _) = bucket();
    assert_eq!(run(bucket.head("k")).unwrap(), None);
    assert_eq!(run(bucket.get("k")).unwrap(), None);
    run(bucket.create("k", NewObject::json(b"one"))).unwrap();
    let info = run(bucket.head("k")).unwrap().expect("an object");
    assert_eq!(info.bytes, 3);
    assert_eq!(info.sha256, Some(Sha256::of(b"one")));
    let object = run(bucket.get("k")).unwrap().expect("an object");
    assert_eq!(object.body, b"one".to_vec());
    assert_eq!(object.info, info);
}

#[test]
fn a_failure_before_a_call_leaves_nothing_behind() {
    let (bucket, faults) = bucket();
    faults.arm(0, FaultMode::Before);
    assert!(run(bucket.create("k", NewObject::json(b"one"))).is_err());
    assert!(faults.disarm());
    assert_eq!(bucket.peek("k"), None);
}

#[test]
fn a_failure_after_a_call_keeps_what_the_call_did() {
    let (bucket, faults) = bucket();
    faults.arm(0, FaultMode::After);
    assert!(run(bucket.create("k", NewObject::json(b"one"))).is_err());
    assert!(faults.disarm());
    assert_eq!(bucket.peek("k"), Some(b"one".to_vec()));
}

#[test]
fn only_the_armed_call_fails() {
    let (bucket, faults) = bucket();
    faults.arm(1, FaultMode::Before);
    assert!(run(bucket.create("a", NewObject::json(b"one"))).is_ok());
    assert!(run(bucket.create("b", NewObject::json(b"one"))).is_err());
    assert!(run(bucket.create("c", NewObject::json(b"one"))).is_ok());
    assert!(faults.disarm());

    faults.arm_named("bucket.get", FaultMode::Before);
    assert!(run(bucket.head("a")).is_ok());
    assert!(run(bucket.get("a")).is_err());
    assert!(run(bucket.get("a")).is_ok());
    assert!(faults.disarm());
    assert_eq!(faults.take_log().len(), 6);
}

#[test]
fn a_hook_runs_once_inside_the_call_that_it_was_set_for() {
    let (bucket, _) = bucket();
    run(bucket.create("k", NewObject::json(b"one"))).unwrap();
    run(bucket.create("other", NewObject::json(b"one"))).unwrap();
    let first = etag(&bucket, "k");

    let runs = Rc::new(Cell::new(0));
    let counted = Rc::clone(&runs);
    bucket.before_next(Held::Replace, "k", move || counted.set(counted.get() + 1));
    // Another call and another key do not set it off.
    run(bucket.get("k")).unwrap();
    assert_eq!(
        run(bucket.replace("other", &first, NewObject::json(b"two"))).unwrap(),
        Replaced::Stored
    );
    assert_eq!(runs.get(), 0);
    assert_eq!(
        run(bucket.replace("k", &first, NewObject::json(b"two"))).unwrap(),
        Replaced::Stored
    );
    assert_eq!(runs.get(), 1);
    let second = etag(&bucket, "k");
    assert_eq!(
        run(bucket.replace("k", &second, NewObject::json(b"three"))).unwrap(),
        Replaced::Stored
    );
    assert_eq!(runs.get(), 1);
}

#[test]
fn what_a_hook_does_is_seen_by_the_call_that_it_held_up() {
    let bucket = Rc::new(bucket().0);
    run(bucket.create("k", NewObject::json(b"one"))).unwrap();
    let first = etag(&bucket, "k");

    // While the writer is on its way, somebody else replaces the object.
    let other = Rc::clone(&bucket);
    let version = first.clone();
    bucket.before_next(Held::Replace, "k", move || {
        run(other.replace("k", &version, NewObject::json(b"theirs"))).unwrap();
    });
    assert_eq!(
        run(bucket.replace("k", &first, NewObject::json(b"mine"))).unwrap(),
        Replaced::Conflict
    );
    assert_eq!(bucket.peek("k"), Some(b"theirs".to_vec()));

    let other = Rc::clone(&bucket);
    let current = etag(&bucket, "k");
    bucket.before_next(Held::Get, "k", move || {
        run(other.replace("k", &current, NewObject::json(b"newer"))).unwrap();
    });
    assert_eq!(
        run(bucket.get("k")).unwrap().expect("an object").body,
        b"newer".to_vec()
    );
}
