use serde_json::{Map, Value, json};

use super::{FieldKind, FieldProblem, FieldValue, MAX_FIELDS_BYTES, STARTER_PACK, find, latest};
use crate::text::TextProblem;

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

#[test]
fn the_starter_pack_is_well_formed() {
    for schema in STARTER_PACK {
        assert!(crate::slug::Slug::parse(schema.id).is_ok(), "{}", schema.id);
        assert!(schema.version >= 1);
        assert!(!schema.fields.is_empty());
        let mut names: Vec<_> = schema.fields.iter().map(|field| field.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(
            names.len(),
            schema.fields.len(),
            "{} repeats a field",
            schema.id
        );
        assert_eq!(find(schema.id, schema.version), Some(schema));
    }
    assert_eq!(latest("article").map(|schema| schema.version), Some(1));
    assert!(latest("page").is_none());
    assert!(find("article", 2).is_none());
}

#[test]
fn a_valid_input_becomes_fields_with_one_spelling() {
    let article = latest("article").expect("in the pack");
    let fields = article
        .validate(&object(
            json!({ "title": "Kanelbolle", "body": "Flour.\nButter.", "summary": null }),
        ))
        .expect("valid");
    assert_eq!(
        fields.get("title"),
        Some(&FieldValue::Text("Kanelbolle".into()))
    );
    assert_eq!(fields.get("summary"), None);
    // Keys are sorted, whatever the order of the input was.
    assert_eq!(
        fields.to_json(),
        r#"{"body":"Flour.\nButter.","title":"Kanelbolle"}"#
    );

    let event = latest("event").expect("in the pack");
    let fields = event
        .validate(&object(
            json!({ "online": false, "title": "Baking day", "seats": 24 }),
        ))
        .expect("valid");
    assert_eq!(
        fields.to_json(),
        r#"{"online":false,"seats":24,"title":"Baking day"}"#
    );
    assert_eq!(fields.iter().count(), 3);
}

#[test]
fn every_problem_of_an_input_is_reported() {
    let event = latest("event").expect("in the pack");
    let problems = event
        .validate(&object(json!({
            "title": "",
            "venue": 7,
            "seats": 1_000_001,
            "colour": "red"
        })))
        .expect_err("invalid");
    assert_eq!(problems.get("title"), Some(&FieldProblem::Empty));
    assert_eq!(
        problems.get("venue"),
        Some(&FieldProblem::WrongType { expected: "text" })
    );
    assert_eq!(
        problems.get("seats"),
        Some(&FieldProblem::OutOfRange {
            min: 0,
            max: 1_000_000
        })
    );
    assert_eq!(problems.get("online"), Some(&FieldProblem::Missing));
    assert_eq!(problems.get("colour"), Some(&FieldProblem::Unknown));
    assert_eq!(problems.len(), 5);
}

#[test]
fn values_of_the_wrong_kind_are_never_converted() {
    let event = latest("event").expect("in the pack");
    for (field, value) in [
        ("seats", json!("24")),
        ("seats", json!(24.5)),
        ("seats", json!(true)),
        ("seats", json!([24])),
        ("online", json!("true")),
        ("online", json!(1)),
        ("title", json!(["Baking day"])),
        ("title", json!({ "en": "Baking day" })),
    ] {
        let mut input = object(json!({ "title": "Baking day", "online": true }));
        input.insert(field.to_owned(), value.clone());
        let problems = event.validate(&input).expect_err("invalid");
        assert!(
            matches!(problems.get(field), Some(FieldProblem::WrongType { .. })),
            "{field} = {value}"
        );
    }
}

#[test]
fn text_is_limited_in_length_by_characters_not_bytes() {
    let article = latest("article").expect("in the pack");
    let input = |title: String| object(json!({ "title": title, "body": "x" }));
    assert!(article.validate(&input("ø".repeat(200))).is_ok());
    assert_eq!(
        article
            .validate(&input("ø".repeat(201)))
            .expect_err("too long")
            .get("title"),
        Some(&FieldProblem::TooLong { max_chars: 200 })
    );
    assert_eq!(
        article
            .validate(&input("   ".into()))
            .expect_err("blank")
            .get("title"),
        Some(&FieldProblem::Empty)
    );
}

#[test]
fn text_follows_the_rules_of_text_and_the_problem_names_the_character() {
    let article = latest("article").expect("in the pack");
    let with = |title: &str, body: &str| object(json!({ "title": title, "body": body }));
    assert!(
        article
            .validate(&with("One line", "First\nSecond\tTabbed"))
            .is_ok()
    );
    let title = |title: &str| {
        article
            .validate(&with(title, "x"))
            .expect_err("refused")
            .get("title")
            .cloned()
    };
    let body = |body: &str| {
        article
            .validate(&with("Title", body))
            .expect_err("refused")
            .get("body")
            .cloned()
    };
    // A field of one line: no line break of any kind, and no tab.
    for breaker in [
        "Two\nlines",
        "Two\r\nlines",
        "Two\u{2028}lines",
        "Two\u{2029}lines",
    ] {
        assert_eq!(
            title(breaker),
            Some(FieldProblem::Text(TextProblem::LineBreak)),
            "{breaker:?}"
        );
    }
    assert_eq!(
        title("Tab\there"),
        Some(FieldProblem::Text(TextProblem::Character('\t')))
    );
    assert_eq!(
        title("Escape\u{1b}[0m"),
        Some(FieldProblem::Text(TextProblem::Character('\u{1b}')))
    );
    // A field of several lines: line feeds and tabs, and nothing else.
    assert_eq!(
        body("Carriage\r\nreturn"),
        Some(FieldProblem::Text(TextProblem::CarriageReturn))
    );
    for (text, character) in [
        ("Null\u{0}", '\u{0}'),
        ("Delete\u{7f}", '\u{7f}'),
        ("Next line\u{85}", '\u{85}'),
        ("Separator\u{2028}", '\u{2028}'),
    ] {
        assert_eq!(
            body(text),
            Some(FieldProblem::Text(TextProblem::Character(character))),
            "{text:?}"
        );
    }
    assert_eq!(
        FieldProblem::Text(TextProblem::Character('\u{2028}')).to_string(),
        "the field must not have the character U+2028"
    );
}

/// The limits that a schema states are limits of characters, and what is
/// stored is limited in bytes. The two agree: an input that keeps every
/// limit of its schema is never refused for its size.
#[test]
fn an_input_within_the_limits_of_its_schema_fits_into_what_is_stored() {
    for schema in STARTER_PACK {
        assert!(
            schema.largest_stored_bytes() <= MAX_FIELDS_BYTES,
            "{} could need {} bytes, and {MAX_FIELDS_BYTES} are stored",
            schema.id,
            schema.largest_stored_bytes()
        );

        // The estimate is an upper bound: the largest input that the rules
        // allow, in the character that takes the most bytes, stays under it.
        let mut input = Map::new();
        for field in schema.fields {
            let value = match field.kind {
                FieldKind::Text { max_chars, .. } => json!("\u{10348}".repeat(max_chars)),
                FieldKind::Integer { min, .. } => json!(min),
                FieldKind::Boolean => json!(false),
            };
            input.insert(field.name.to_owned(), value);
        }
        let stored = schema.validate(&input).expect("at the limits").to_json();
        assert!(
            stored.len() <= schema.largest_stored_bytes(),
            "{}: {} > {}",
            schema.id,
            stored.len(),
            schema.largest_stored_bytes()
        );
        assert!(stored.len() <= MAX_FIELDS_BYTES);
    }
}

#[test]
fn an_escape_is_never_longer_than_the_estimate_of_a_character() {
    // The characters that JSON escapes and that text may hold: the quote,
    // the backslash, and in a text of several lines the line feed and the
    // tab. The estimate counts four bytes for a character.
    let article = latest("article").expect("in the pack");
    let stored = |body: String| {
        article
            .validate(&object(json!({ "title": "T", "body": body })))
            .expect("valid")
            .to_json()
            .len()
    };
    let plain = stored("x".into());
    for character in ['"', '\\', '\n', '\t'] {
        let escaped = stored(format!("x{}", character.to_string().repeat(1_000)));
        assert!(
            escaped - plain <= 4 * 1_000,
            "U+{:04X} is stored in more than four bytes",
            u32::from(character)
        );
    }
}
