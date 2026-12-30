use std::cell::RefCell;
use std::collections::BTreeMap;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use teigdeig_core::digest::Sha256;
use teigdeig_core::hostname::Hostname;
use teigdeig_core::id::{ReleaseId, SiteId, TenantId};
use teigdeig_core::release::{
    ActiveRelease, ContentType, DocumentPath, DocumentRef, HostBinding, Manifest, SitePointer, keys,
};
use teigdeig_core::time::Timestamp;

use super::{Answer, Body, Method, PublicRequest, PublishedReader, ReadError, answer, is_document};

/// A bucket in memory that counts what is read from it.
#[derive(Default)]
struct Shelf {
    objects: BTreeMap<String, Vec<u8>>,
    broken: bool,
    reads: RefCell<Vec<String>>,
}

impl PublishedReader for Shelf {
    async fn read(&self, key: &str) -> Result<Option<Vec<u8>>, ReadError> {
        self.reads.borrow_mut().push(key.to_owned());
        if self.broken {
            Err(ReadError)
        } else {
            Ok(self.objects.get(key).cloned())
        }
    }
}

/// Runs a future that never waits: the shelf answers at once.
fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

const HOST: &str = "www.kanelbolle.example";
const INDEX: &str = "/content/v0/index.json";
const BODY: &[u8] = br#"{"format":"teigdeig.content-index/0","entries":[]}"#;

fn at(millis: i64) -> Timestamp {
    Timestamp::from_millis(millis).expect("in range")
}

fn tenant(n: u128) -> TenantId {
    TenantId::from_parts(at(1), n)
}

fn site(n: u128) -> SiteId {
    SiteId::from_parts(at(1), n)
}

fn release(n: u128) -> ReleaseId {
    ReleaseId::from_parts(at(1), n)
}

fn host(name: &str) -> Hostname {
    Hostname::parse(name).expect("a hostname")
}

/// Puts a site with one published document on the shelf, bound to `name`.
fn publish(shelf: &mut Shelf, name: &str, n: u128, body: &[u8]) {
    let (tenant, site, release) = (tenant(n), site(n), release(n));
    let mut documents = BTreeMap::new();
    documents.insert(
        DocumentPath::parse(INDEX).expect("a path"),
        DocumentRef {
            sha256: Sha256::of(body),
            bytes: body.len() as u64,
            content_type: ContentType::Json,
        },
    );
    let manifest = Manifest::new(tenant, site, release, at(2), documents).to_bytes();
    let pointer = SitePointer::initial(tenant, site, at(1)).advanced(
        ActiveRelease {
            release,
            manifest_sha256: Sha256::of(&manifest),
            manifest_bytes: manifest.len() as u64,
        },
        at(3),
    );
    shelf.objects.insert(
        keys::host(&host(name)),
        HostBinding::new(host(name), tenant, site).to_bytes(),
    );
    shelf
        .objects
        .insert(keys::pointer(tenant, site), pointer.to_bytes());
    shelf
        .objects
        .insert(keys::manifest(tenant, site, release), manifest);
}

fn shelf() -> Shelf {
    let mut shelf = Shelf::default();
    publish(&mut shelf, HOST, 1, BODY);
    shelf
}

fn get<'a>(host: &'a str, path: &'a str) -> PublicRequest<'a> {
    PublicRequest {
        method: Method::Get,
        host,
        path,
        if_none_match: None,
    }
}

fn ask(shelf: &Shelf, request: &PublicRequest<'_>) -> Answer {
    run(answer(shelf, request))
}

fn header<'a>(answer: &'a Answer, name: &str) -> Option<&'a str> {
    answer
        .headers
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.as_str())
}

/// The answer that says nothing: the same for every reason.
fn assert_not_found(answer: &Answer) {
    assert_eq!(answer.status, 404);
    assert_eq!(
        answer.body,
        Body::Fixed(
            br#"{"type":"urn:teigdeig:problem:not-found","title":"Not found","status":404}"#
        )
    );
    assert_eq!(
        header(answer, "content-type"),
        Some("application/problem+json")
    );
    assert_eq!(header(answer, "cache-control"), Some("no-store"));
    assert_eq!(header(answer, "etag"), None);
}

fn assert_unavailable(answer: &Answer) {
    assert_eq!(answer.status, 503);
    assert_eq!(header(answer, "retry-after"), Some("5"));
    assert_eq!(header(answer, "cache-control"), Some("no-store"));
    assert!(matches!(answer.body, Body::Fixed(_)));
}

#[test]
fn a_published_document_is_answered_with_its_digest_as_validator() {
    let shelf = shelf();
    let answer = ask(&shelf, &get(HOST, INDEX));
    let digest = Sha256::of(BODY);
    assert_eq!(answer.status, 200);
    assert_eq!(
        answer.body,
        Body::Document {
            key: keys::blob(tenant(1), &digest),
            sha256: digest,
            bytes: BODY.len() as u64
        }
    );
    assert_eq!(header(&answer, "content-type"), Some("application/json"));
    assert_eq!(
        header(&answer, "content-length"),
        Some(BODY.len().to_string().as_str())
    );
    assert_eq!(
        header(&answer, "etag"),
        Some(format!("\"{digest}\"").as_str())
    );
    assert_eq!(header(&answer, "cache-control"), Some("no-cache"));
    assert_eq!(header(&answer, "x-content-type-options"), Some("nosniff"));
    assert_eq!(header(&answer, "access-control-allow-origin"), Some("*"));
    assert_eq!(
        header(&answer, "content-security-policy"),
        Some("default-src 'none'; frame-ancestors 'none'")
    );
}

#[test]
fn a_script_of_another_origin_can_read_what_a_client_needs_of_every_answer() {
    let shelf = shelf();
    let mut answers = vec![
        ask(&shelf, &get(HOST, INDEX)),
        ask(&shelf, &get(HOST, "/content/v0/nothing.json")),
        ask(&shelf, &get("www.nobody.example", INDEX)),
        ask(
            &shelf,
            &PublicRequest {
                method: Method::Other,
                ..get(HOST, INDEX)
            },
        ),
        super::unavailable(),
    ];
    let validator = header(&answers[0], "etag").expect("a validator").to_owned();
    answers.push(ask(
        &shelf,
        &PublicRequest {
            if_none_match: Some(&validator),
            ..get(HOST, INDEX)
        },
    ));
    let statuses: Vec<u16> = answers.iter().map(|answer| answer.status).collect();
    assert_eq!(statuses, [200, 404, 404, 405, 503, 304]);
    for answer in &answers {
        // Any origin may read the answer…
        assert_eq!(
            header(answer, "access-control-allow-origin"),
            Some("*"),
            "{}",
            answer.status
        );
        // …with the headers that are not on the browsers' own short list.
        assert_eq!(
            header(answer, "access-control-expose-headers"),
            Some("ETag, Retry-After"),
            "{}",
            answer.status
        );
        // Nothing here ever allows a request with credentials, or a
        // method or a header that a browser would first ask about.
        for never in [
            "access-control-allow-credentials",
            "access-control-allow-headers",
            "access-control-allow-methods",
        ] {
            assert_eq!(header(answer, never), None, "{never}");
        }
    }
}

#[test]
fn the_hostname_is_matched_in_its_canonical_spelling() {
    let shelf = shelf();
    for spelling in ["WWW.Kanelbolle.Example", "www.kanelbolle.example."] {
        assert_eq!(ask(&shelf, &get(spelling, INDEX)).status, 200, "{spelling}");
    }
}

#[test]
fn head_is_the_same_answer_without_a_body() {
    let shelf = shelf();
    let got = ask(&shelf, &get(HOST, INDEX));
    let head = ask(
        &shelf,
        &PublicRequest {
            method: Method::Head,
            host: HOST,
            path: INDEX,
            if_none_match: None,
        },
    );
    assert!(head.head_only && !got.head_only);
    // Everything else is the same, the document to check included.
    assert_eq!(
        Answer {
            head_only: false,
            ..head
        },
        got
    );

    let missing = ask(
        &shelf,
        &PublicRequest {
            method: Method::Head,
            host: HOST,
            path: "/nothing",
            if_none_match: None,
        },
    );
    assert_eq!(missing.status, 404);
    assert!(missing.head_only);
    assert_eq!(
        Answer {
            head_only: false,
            ..missing
        },
        ask(&shelf, &get(HOST, "/nothing"))
    );
}

#[test]
fn an_object_is_a_document_only_with_the_size_and_the_recorded_digest() {
    let digest = Sha256::of(BODY);
    let size = BODY.len() as u64;
    assert!(is_document(&digest, size, size, Some(digest.as_bytes())));
    assert!(!is_document(
        &digest,
        size,
        size + 1,
        Some(digest.as_bytes())
    ));
    assert!(!is_document(
        &digest,
        size,
        size,
        Some(Sha256::of(b"other").as_bytes())
    ));
    // Half a digest is no digest, and neither is none.
    assert!(!is_document(
        &digest,
        size,
        size,
        digest.as_bytes().get(..16)
    ));
    assert!(!is_document(&digest, size, size, None));
}

#[test]
fn a_matching_validator_is_answered_without_the_document() {
    let shelf = shelf();
    let etag = format!("\"{}\"", Sha256::of(BODY));
    for value in [
        etag.clone(),
        format!("W/{etag}"),
        format!("\"other\", {etag}"),
        format!("  {etag}  "),
        "*".to_owned(),
    ] {
        let answer = ask(
            &shelf,
            &PublicRequest {
                method: Method::Get,
                host: HOST,
                path: INDEX,
                if_none_match: Some(&value),
            },
        );
        assert_eq!(answer.status, 304, "{value}");
        assert_eq!(answer.body, Body::Empty);
        assert_eq!(header(&answer, "etag"), Some(etag.as_str()));
        assert_eq!(header(&answer, "content-length"), None);
    }
    for value in ["\"other\"", "", etag.trim_matches('"'), "W/\"other\""] {
        let answer = ask(
            &shelf,
            &PublicRequest {
                method: Method::Get,
                host: HOST,
                path: INDEX,
                if_none_match: Some(value),
            },
        );
        assert_eq!(answer.status, 200, "{value}");
    }
}

#[test]
fn only_get_and_head_are_answered_and_nothing_is_read_for_other_methods() {
    let shelf = shelf();
    let answer = ask(
        &shelf,
        &PublicRequest {
            method: Method::Other,
            host: HOST,
            path: INDEX,
            if_none_match: None,
        },
    );
    assert_eq!(answer.status, 405);
    assert_eq!(header(&answer, "allow"), Some("GET, HEAD"));
    assert!(shelf.reads.borrow().is_empty());
}

#[test]
fn everything_that_is_not_there_is_the_same_answer() {
    let mut shelf = shelf();
    // A site that exists and has published nothing.
    shelf.objects.insert(
        keys::host(&host("empty.example")),
        HostBinding::new(host("empty.example"), tenant(2), site(2)).to_bytes(),
    );
    shelf.objects.insert(
        keys::pointer(tenant(2), site(2)),
        SitePointer::initial(tenant(2), site(2), at(1)).to_bytes(),
    );

    for (host, path) in [
        ("unknown.example", INDEX),
        ("empty.example", INDEX),
        (HOST, "/content/v0/other.json"),
        (HOST, "/"),
        (HOST, ""),
        (HOST, "/content/v0/index.json/"),
        (HOST, "/content/v0//index.json"),
        (HOST, "/content/v0/./index.json"),
        (HOST, "/content/v0/../v0/index.json"),
        (HOST, "/content/v0/index.json%00"),
        (HOST, "/content/v0/%69ndex.json"),
        (HOST, "/CONTENT/V0/INDEX.JSON"),
        ("", INDEX),
        ("localhost", INDEX),
        ("192.0.2.1", INDEX),
        ("www.kanelbolle.example:8787", INDEX),
        ("../tenants", INDEX),
    ] {
        assert_not_found(&ask(&shelf, &get(host, path)));
    }
}

#[test]
fn a_hostname_shows_the_site_that_it_is_bound_to_and_no_other() {
    let mut shelf = shelf();
    publish(&mut shelf, "www.boller.example", 2, b"{\"other\":true}");

    let first = ask(&shelf, &get(HOST, INDEX));
    let second = ask(&shelf, &get("www.boller.example", INDEX));
    let Body::Document { key: first_key, .. } = &first.body else {
        panic!("a document")
    };
    let Body::Document {
        key: second_key, ..
    } = &second.body
    else {
        panic!("a document")
    };
    assert!(first_key.starts_with(&format!("v1/tenants/{}/", tenant(1))));
    assert!(second_key.starts_with(&format!("v1/tenants/{}/", tenant(2))));

    // Every object that was read for a request belongs to the hostname of
    // the request or to the tenant that it is bound to.
    shelf.reads.borrow_mut().clear();
    ask(&shelf, &get(HOST, INDEX));
    for key in shelf.reads.borrow().iter() {
        assert!(
            key == &keys::host(&host(HOST))
                || key.starts_with(&format!("v1/tenants/{}/", tenant(1))),
            "{key}"
        );
    }
    assert_eq!(shelf.reads.borrow().len(), 3);
}

#[test]
fn nothing_in_the_request_but_the_hostname_chooses_the_tenant() {
    let mut shelf = shelf();
    publish(&mut shelf, "www.boller.example", 2, b"{\"other\":true}");
    let other_manifest = keys::manifest(tenant(2), site(2), release(2));
    for path in [
        format!("/{other_manifest}"),
        format!("/../{other_manifest}"),
        format!(
            "/v1/tenants/{}/blobs/sha256/{}",
            tenant(2),
            Sha256::of(b"{\"other\":true}")
        ),
        "/v1/hosts/www.boller.example.json".to_owned(),
    ] {
        assert_not_found(&ask(&shelf, &get(HOST, &path)));
    }
}

#[test]
fn a_bucket_that_cannot_be_read_is_not_a_missing_document() {
    let mut shelf = shelf();
    shelf.broken = true;
    assert_unavailable(&ask(&shelf, &get(HOST, INDEX)));
}

#[test]
fn nothing_is_served_that_does_not_verify() {
    let pointer_key = keys::pointer(tenant(1), site(1));
    let manifest_key = keys::manifest(tenant(1), site(1), release(1));
    let host_key = keys::host(&host(HOST));

    // The manifest was replaced by other bytes: its digest is not the one
    // that the pointer names.
    let mut tampered = shelf();
    let other = Manifest::new(tenant(1), site(1), release(1), at(9), BTreeMap::new()).to_bytes();
    tampered.objects.insert(manifest_key.clone(), other);
    assert_unavailable(&ask(&tampered, &get(HOST, INDEX)));

    // The manifest is missing although the pointer names it.
    let mut missing = shelf();
    missing.objects.remove(&manifest_key);
    assert_unavailable(&ask(&missing, &get(HOST, INDEX)));

    // The pointer is missing although the hostname is bound.
    let mut unpointed = shelf();
    unpointed.objects.remove(&pointer_key);
    assert_unavailable(&ask(&unpointed, &get(HOST, INDEX)));

    // The pointer under the key of one site is the pointer of another.
    let mut crossed = shelf();
    publish(&mut crossed, "www.boller.example", 2, b"{}");
    let foreign = crossed
        .objects
        .get(&keys::pointer(tenant(2), site(2)))
        .cloned()
        .expect("there");
    crossed.objects.insert(pointer_key.clone(), foreign);
    assert_unavailable(&ask(&crossed, &get(HOST, INDEX)));

    // The binding under the key of one hostname is the binding of another.
    let mut rebound = shelf();
    publish(&mut rebound, "www.boller.example", 2, b"{}");
    let foreign = rebound
        .objects
        .get(&keys::host(&host("www.boller.example")))
        .cloned()
        .expect("there");
    rebound.objects.insert(host_key.clone(), foreign);
    assert_unavailable(&ask(&rebound, &get(HOST, INDEX)));

    // Objects of formats that this code does not know.
    for key in [&host_key, &pointer_key] {
        let mut unknown = shelf();
        let text = String::from_utf8(unknown.objects.get(key).cloned().expect("there"))
            .expect("JSON is UTF-8")
            .replace("/1\"", "/2\"");
        unknown.objects.insert(key.clone(), text.into_bytes());
        assert_unavailable(&ask(&unknown, &get(HOST, INDEX)));
    }
    let mut garbage = shelf();
    garbage.objects.insert(host_key, b"not json".to_vec());
    assert_unavailable(&ask(&garbage, &get(HOST, INDEX)));
}

#[test]
fn a_manifest_of_another_site_is_refused_even_when_its_digest_matches() {
    // The pointer of site 1 names, with the right digest, a manifest that
    // says it belongs to site 2.
    let mut shelf = Shelf::default();
    let manifest = Manifest::new(tenant(2), site(2), release(1), at(2), BTreeMap::new()).to_bytes();
    let pointer = SitePointer::initial(tenant(1), site(1), at(1)).advanced(
        ActiveRelease {
            release: release(1),
            manifest_sha256: Sha256::of(&manifest),
            manifest_bytes: manifest.len() as u64,
        },
        at(3),
    );
    shelf.objects.insert(
        keys::host(&host(HOST)),
        HostBinding::new(host(HOST), tenant(1), site(1)).to_bytes(),
    );
    shelf
        .objects
        .insert(keys::pointer(tenant(1), site(1)), pointer.to_bytes());
    shelf
        .objects
        .insert(keys::manifest(tenant(1), site(1), release(1)), manifest);
    assert_unavailable(&ask(&shelf, &get(HOST, INDEX)));
}
