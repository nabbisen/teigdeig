//! What the bucket port promises.
//!
//! The integrity of publication rests on the two conditional writes: a
//! document is written only where there is none, and the pointer of a site
//! is replaced only while it is the version that was read. Each is asked
//! for here in both of its halves — the write that happens and the write
//! that is refused — and after every refusal the object is read again, to
//! see that nothing of it changed.

use teigdeig_app::ports::{
    Bucket, BucketError, Created, MAX_READ_BYTES, NewObject, Replaced, StoredObject,
};
use teigdeig_core::digest::Sha256;

use crate::report::Report;

/// A way into a bucket that the port does not have: to put objects there
/// that no use case would write, and to remove what the contract wrote.
pub trait PastThePort {
    /// Puts bytes under a key without a digest, whatever is there.
    fn put_without_digest(
        &self,
        key: &str,
        body: Vec<u8>,
    ) -> impl Future<Output = Result<(), String>>;

    /// Removes the object under a key, if there is one.
    fn remove(&self, key: &str) -> impl Future<Output = Result<(), String>>;
}

const FIRST: &[u8] = b"first";
const SECOND: &[u8] = b"second";

/// Whether an object is there with these bytes and this version.
fn is(found: &Result<Option<StoredObject>, BucketError>, body: &[u8], version: &str) -> bool {
    matches!(found, Ok(Some(object)) if object.body == body && object.info.etag == version)
}

fn version_of(found: &Result<Option<StoredObject>, BucketError>) -> String {
    match found {
        Ok(Some(object)) => object.info.etag.clone(),
        _ => String::new(),
    }
}

/// Asks a bucket for everything that the bucket port promises. The objects
/// of the contract are written under `place`, and removed at the end.
pub async fn check<B: Bucket, P: PastThePort>(
    published: &B,
    past_the_port: &P,
    place: &str,
    report: &mut Report,
) {
    report.about("bucket");
    let key = |name: &str| format!("{place}/{name}");
    let (kept, absent, refused, plain, large) = (
        key("kept"),
        key("absent"),
        key("refused"),
        key("plain"),
        key("large"),
    );
    // One byte more than the port reads.
    let too_large = usize::try_from(MAX_READ_BYTES).map_or(usize::MAX, |most| most + 1);

    // Written once.
    let made = published.create(&kept, NewObject::json(FIRST)).await;
    report.same(
        "an object is written where there is none",
        &made,
        &Ok(Created::Stored),
    );
    let known = published.head(&kept).await;
    let read = published.get(&kept).await;
    let first_version = version_of(&read);
    report.check(
        "what is known about an object is its size, its version and the digest that it was written with",
        matches!(&known, Ok(Some(info)) if info.bytes == 5
            && !info.etag.is_empty()
            && info.sha256 == Some(Sha256::of(FIRST))),
        &known,
    );
    report.check(
        "an object is read with its bytes and with what is known about it",
        matches!((&read, &known), (Ok(Some(object)), Ok(Some(info)))
            if object.body == FIRST && object.info == *info),
        &read,
    );
    let again = published.create(&kept, NewObject::json(SECOND)).await;
    report.same(
        "an object that is there is not written a second time",
        &again,
        &Ok(Created::AlreadyExists),
    );
    let after = published.get(&kept).await;
    report.check(
        "an object that was not written a second time is untouched",
        is(&after, FIRST, &first_version),
        &after,
    );

    // Replaced only as the version that was read.
    let replaced = published
        .replace(&kept, &first_version, NewObject::json(SECOND))
        .await;
    report.same(
        "an object is replaced while it is the version that was read",
        &replaced,
        &Ok(Replaced::Stored),
    );
    let after = published.get(&kept).await;
    let second_version = version_of(&after);
    report.check(
        "an object that was replaced has its new bytes and another version",
        is(&after, SECOND, &second_version)
            && !second_version.is_empty()
            && second_version != first_version,
        &after,
    );
    let stale = published
        .replace(&kept, &first_version, NewObject::json(b"third"))
        .await;
    report.same(
        "an object that has moved on is not replaced",
        &stale,
        &Ok(Replaced::Conflict),
    );
    let after = published.get(&kept).await;
    report.check(
        "an object that was not replaced is untouched",
        is(&after, SECOND, &second_version),
        &after,
    );
    let nothing = published
        .replace(&absent, &first_version, NewObject::json(FIRST))
        .await;
    report.same(
        "nothing is replaced where there is no object",
        &nothing,
        &Ok(Replaced::Conflict),
    );
    report.same(
        "what is not there is not known",
        &published.head(&absent).await,
        &Ok(None),
    );
    report.same(
        "what is not there is not read",
        &published.get(&absent).await,
        &Ok(None),
    );

    // The digest is verified by the bucket.
    let mismatched = NewObject {
        body: FIRST,
        sha256: Sha256::of(SECOND),
        content_type: "application/json",
    };
    let written = published.create(&refused, mismatched).await;
    report.check(
        "bytes that do not match their digest are not written",
        written.is_err(),
        &written,
    );
    report.same(
        "nothing is there after bytes were refused",
        &published.head(&refused).await,
        &Ok(None),
    );
    let written = published.replace(&kept, &second_version, mismatched).await;
    report.check(
        "bytes that do not match their digest do not replace an object",
        written.is_err(),
        &written,
    );
    let after = published.get(&kept).await;
    report.check(
        "an object is untouched after bytes were refused",
        is(&after, SECOND, &second_version),
        &after,
    );

    // What the port says about objects that no use case would write.
    let put = past_the_port
        .put_without_digest(&plain, FIRST.to_vec())
        .await;
    let known = published.head(&plain).await;
    report.check(
        "an object that was written without a digest has none",
        put.is_ok() && matches!(&known, Ok(Some(info)) if info.sha256.is_none() && info.bytes == 5),
        &(&put, &known),
    );
    let put = past_the_port
        .put_without_digest(&large, vec![b' '; too_large])
        .await;
    let read = published
        .get(&large)
        .await
        .map(|object| object.map(|object| object.body.len()));
    report.check(
        "an object that is too large to read is refused, and not cut",
        put.is_ok() && read.is_err(),
        &(&put, &read),
    );
    let known = published.head(&large).await;
    report.check(
        "the size of an object is known without reading it",
        matches!(&known, Ok(Some(info)) if usize::try_from(info.bytes) == Ok(too_large)),
        &known,
    );

    report.observe(
        "the version of an object, as the bucket names it",
        &first_version,
    );
    let twin = published.head(&plain).await;
    report.observe(
        "whether the same bytes under another key have the same version",
        &matches!(&twin, Ok(Some(info)) if info.etag == first_version),
    );
    for used in [&kept, &absent, &refused, &plain, &large] {
        if let Err(error) = past_the_port.remove(used).await {
            report.observe("an object of the contract was not removed", &error);
        }
    }
}
