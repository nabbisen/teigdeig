use serde_json::{Value, json};

use super::{BuildError, ReadyEntry, build};
use crate::content::latest;
use crate::digest::Sha256;
use crate::release::{MAX_DOCUMENTS, MAX_RELEASE_BYTES};
use crate::slug::Slug;

fn slug(text: &str) -> Slug {
    Slug::parse(text).expect("a slug")
}

fn article(name: &str, title: &str) -> ReadyEntry {
    let schema = latest("article").expect("in the pack");
    let Value::Object(input) = json!({ "title": title, "body": "Flour.\nButter." }) else {
        panic!("an object");
    };
    ReadyEntry {
        schema: slug(schema.id),
        schema_version: schema.version,
        slug: slug(name),
        fields: schema.validate(&input).expect("valid"),
    }
}

fn text(bytes: &[u8]) -> &str {
    core::str::from_utf8(bytes).expect("JSON is UTF-8")
}

#[test]
fn a_release_has_one_document_for_each_entry_and_the_index() {
    let documents = build(&[
        article("kanelbolle", "Kanelbolle"),
        article("boller", "Boller"),
    ])
    .expect("builds");
    let paths: Vec<_> = documents
        .iter()
        .map(|document| document.path.as_str())
        .collect();
    assert_eq!(
        paths,
        [
            "/content/v0/entries/article/boller.json",
            "/content/v0/entries/article/kanelbolle.json",
            "/content/v0/index.json",
        ]
    );
    assert_eq!(
        text(&documents[0].bytes),
        concat!(
            r#"{"format":"teigdeig.content-entry/0","schema":"article","schema_version":1,"#,
            r#""slug":"boller","fields":{"body":"Flour.\nButter.","title":"Boller"}}"#
        )
    );
    assert_eq!(
        text(&documents[2].bytes),
        concat!(
            r#"{"format":"teigdeig.content-index/0","entries":["#,
            r#"{"schema":"article","slug":"boller","path":"/content/v0/entries/article/boller.json"},"#,
            r#"{"schema":"article","slug":"kanelbolle","path":"/content/v0/entries/article/kanelbolle.json"}]}"#
        )
    );
    for document in &documents {
        assert_eq!(document.sha256, Sha256::of(&document.bytes));
        assert_eq!(document.reference().sha256, document.sha256);
        assert_eq!(document.reference().bytes, document.bytes.len() as u64);
    }
}

#[test]
fn the_same_entries_give_the_same_bytes_in_any_order() {
    let one = [article("a", "A"), article("b", "B"), article("c", "C")];
    let other = [article("c", "C"), article("a", "A"), article("b", "B")];
    assert_eq!(build(&one).expect("builds"), build(&other).expect("builds"));
}

#[test]
fn an_entry_that_did_not_change_is_the_same_document_in_the_next_release() {
    let before = build(&[article("a", "A"), article("b", "B")]).expect("builds");
    let after = build(&[
        article("a", "A"),
        article("b", "B, revised"),
        article("c", "C"),
    ])
    .expect("builds");
    let digest_of = |documents: &[super::BuiltDocument], path: &str| {
        documents
            .iter()
            .find(|document| document.path.as_str() == path)
            .map(|d| d.sha256)
    };
    let a = "/content/v0/entries/article/a.json";
    let b = "/content/v0/entries/article/b.json";
    assert_eq!(digest_of(&before, a), digest_of(&after, a));
    assert_ne!(digest_of(&before, b), digest_of(&after, b));
    assert_ne!(
        digest_of(&before, super::INDEX_PATH),
        digest_of(&after, super::INDEX_PATH)
    );
}

#[test]
fn a_release_without_entries_is_an_empty_index() {
    let documents = build(&[]).expect("builds");
    assert_eq!(documents.len(), 1);
    assert_eq!(
        text(&documents[0].bytes),
        r#"{"format":"teigdeig.content-index/0","entries":[]}"#
    );
}

#[test]
fn the_number_of_documents_is_limited() {
    let entries: Vec<_> = (0..MAX_DOCUMENTS)
        .map(|number| article(&format!("entry-{number}"), "T"))
        .collect();
    assert_eq!(
        build(&entries),
        Err(BuildError::TooManyDocuments {
            documents: MAX_DOCUMENTS + 1,
            limit: MAX_DOCUMENTS
        })
    );
    assert_eq!(build(&entries[1..]).expect("builds").len(), MAX_DOCUMENTS);
}

#[test]
fn the_size_of_a_release_is_limited() {
    let schema = latest("article").expect("in the pack");
    // Each body is the largest that the schema allows in plain letters.
    let large = |name: &str| {
        let Value::Object(input) = json!({ "title": "T", "body": "x".repeat(60_000) }) else {
            panic!("an object");
        };
        ReadyEntry {
            schema: slug(schema.id),
            schema_version: schema.version,
            slug: slug(name),
            fields: schema.validate(&input).expect("valid"),
        }
    };
    let entries: Vec<_> = (0..MAX_RELEASE_BYTES / 60_000 + 1)
        .map(|number| large(&format!("entry-{number}")))
        .collect();
    assert!(entries.len() < MAX_DOCUMENTS, "the test is about size");
    let Err(BuildError::TooLarge { bytes, limit }) = build(&entries) else {
        panic!("a release that is too large was built");
    };
    assert_eq!(limit, MAX_RELEASE_BYTES);
    assert!(bytes > MAX_RELEASE_BYTES);
    // A few entries fewer, and it builds.
    let fewer = entries.len() - 3;
    assert!(build(&entries[..fewer]).is_ok());
}

#[test]
fn two_entries_cannot_be_the_same_document() {
    assert_eq!(
        build(&[article("a", "First"), article("a", "Second")]),
        Err(BuildError::DuplicatePath(
            "/content/v0/entries/article/a.json".into()
        ))
    );
}

#[test]
fn a_document_contains_nothing_but_what_was_meant_to_be_published() {
    let documents = build(&[article("kanelbolle", "Kanelbolle")]).expect("builds");
    for document in &documents {
        let value: Value = serde_json::from_slice(&document.bytes).expect("JSON");
        let Value::Object(map) = value else {
            panic!("an object")
        };
        let keys: Vec<_> = map.keys().map(String::as_str).collect();
        match document.path.as_str() {
            super::INDEX_PATH => assert_eq!(keys, ["entries", "format"]),
            _ => assert_eq!(
                keys,
                ["fields", "format", "schema", "schema_version", "slug"]
            ),
        }
        // No identifier of any kind appears in a public document.
        for prefix in ["ten_", "sit_", "prn_", "ent_", "pub_", "rel_"] {
            assert!(!text(&document.bytes).contains(prefix), "{prefix}");
        }
    }
}
