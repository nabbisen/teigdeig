use serde_json::{Value, json};
use teigdeig_core::id::TenantId;
use teigdeig_core::slug::Slug;

use super::{declared_length, is_json, members, none, revision_query, strict_object};
use crate::http::ApiRequest;
use crate::problem::Problem;

fn request(query: Option<&'static str>) -> ApiRequest<'static> {
    ApiRequest {
        method: "GET",
        host: "studio.localhost",
        path: "/v0/me",
        query,
        authorization: None,
        principal: None,
        content_type: None,
        content_length: None,
        idempotency_key: None,
    }
}

#[test]
fn a_declared_length_is_digits_and_nothing_else() {
    let declared = |text| {
        declared_length(&ApiRequest {
            content_length: Some(text),
            ..request(None)
        })
    };
    assert_eq!(declared("0"), Some(0));
    assert_eq!(declared("1048576"), Some(1_048_576));
    for text in [
        "",
        " 1",
        "1 ",
        "+1",
        "-1",
        "1.0",
        "0x10",
        "1,2",
        "18446744073709551616",
        "ten",
    ] {
        assert_eq!(declared(text), None, "{text:?}");
    }
    assert_eq!(declared_length(&request(None)), None);
}

#[test]
fn an_address_without_a_body_refuses_one_that_is_announced() {
    assert!(none(&request(None)).is_ok());
    assert!(
        none(&ApiRequest {
            content_length: Some("0"),
            ..request(None)
        })
        .is_ok()
    );
    for text in ["1", "", "x"] {
        assert!(
            none(&ApiRequest {
                content_length: Some(text),
                ..request(None)
            })
            .is_err(),
            "{text:?}"
        );
    }
}

#[test]
fn json_is_named_by_its_media_type() {
    for content_type in [
        "application/json",
        "Application/JSON",
        "application/json; charset=utf-8",
        " application/json ;x=y",
    ] {
        assert!(is_json(content_type), "{content_type}");
    }
    for content_type in [
        "",
        "text/plain",
        "application/jsonx",
        "application/problem+json",
        "json",
        "text/json",
    ] {
        assert!(!is_json(content_type), "{content_type}");
    }
}

#[test]
fn the_query_of_an_entry_names_a_revision() {
    assert_eq!(revision_query(&request(None)).unwrap(), None);
    assert_eq!(revision_query(&request(Some(""))).unwrap(), None);
    assert_eq!(
        revision_query(&request(Some("revision=1"))).unwrap(),
        Some(1)
    );
    assert_eq!(
        revision_query(&request(Some("revision=4294967295"))).unwrap(),
        Some(u32::MAX)
    );
    for query in [
        "revision=",
        "revision=0",
        "revision=-1",
        "revision=+1",
        "revision=1.0",
        "revision=4294967296",
        "revision=1&x=2",
        "Revision=1",
        "rev=1",
        "revision",
    ] {
        assert!(revision_query(&request(Some(query))).is_err(), "{query}");
    }
}

/// The status and the body of a refusal.
fn refusal(problem: Problem) -> (u16, Value) {
    let response = problem.into_response();
    (
        response.status,
        serde_json::from_slice(&response.body).expect("a problem is JSON"),
    )
}

/// The problems of a body that was refused with 422, by member.
fn problems_of<T: core::fmt::Debug>(result: Result<T, Problem>) -> Value {
    let (status, body) = refusal(result.expect_err("refused"));
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "urn:teigdeig:problem:invalid-input");
    body["problems"].clone()
}

#[test]
fn a_body_is_one_json_object_and_nothing_else() {
    assert!(strict_object(br#"{"a":1,"b":{"c":[1,2,{"d":null}]}}"#).is_some());
    assert!(strict_object(b"{}").is_some());
    assert!(strict_object(b" {\"a\" : 1}\n").is_some());
    for bytes in [
        &b""[..],
        b" ",
        b"null",
        b"1",
        b"\"text\"",
        b"[]",
        b"[{}]",
        b"[\"a\", \"b\"]",
        b"{",
        b"{}{}",
        b"{} x",
        b"{'a': 1}",
        b"{\"a\": 1,}",
        b"{\"a\": NaN}",
        b"{\"a\": 1e999}",
        b"\xff\xfe",
        b"{\"a\": \"\xff\"}",
    ] {
        assert!(
            strict_object(bytes).is_none(),
            "{:?}",
            String::from_utf8_lossy(bytes)
        );
    }
}

#[test]
fn a_member_that_appears_twice_is_refused_at_any_depth() {
    for bytes in [
        &br#"{"a":1,"a":1}"#[..],
        br#"{"a":1,"a":2}"#,
        br#"{"a":{"b":1,"b":2}}"#,
        br#"{"a":[{"b":1,"b":2}]}"#,
        // Two spellings of one name are one name.
        br#"{"a":1,"\u0061":2}"#,
    ] {
        assert!(
            strict_object(bytes).is_none(),
            "{:?}",
            String::from_utf8_lossy(bytes)
        );
    }
    assert!(strict_object(br#"{"a":{"b":1},"c":{"b":2}}"#).is_some());
}

#[test]
fn deep_nesting_is_refused_and_not_followed() {
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    let body = format!(r#"{{"a":{deep}}}"#);
    assert!(strict_object(body.as_bytes()).is_none());
    let shallow = format!(r#"{{"a":{}1{}}}"#, "[".repeat(50), "]".repeat(50));
    assert!(strict_object(shallow.as_bytes()).is_some());
}

#[test]
fn a_body_that_is_not_an_object_is_one_refusal_that_repeats_nothing_of_it() {
    for bytes in [
        &b"[\"north\", \"The north bakery\"]"[..],
        b"{\"slug\": secret-looking-text}",
        b"not json at all",
    ] {
        let (status, body) =
            refusal(members(bytes, |sent| sent.text("slug")).expect_err("refused"));
        assert_eq!(status, 400);
        assert_eq!(body["type"], "urn:teigdeig:problem:invalid-request");
        let detail = body["detail"].as_str().expect("a detail");
        // The answer is the same for every such body: it says what a body
        // is, and nothing of what a parser thought of this one.
        assert_eq!(
            detail,
            "The body must be one JSON object, and no member may appear twice in an object."
        );
    }
}

#[test]
fn every_member_that_is_wrong_is_named_at_once() {
    let taken = members(
        br#"{"slug":"Not A Slug","owner":7,"colour":"red","nmae":"x"}"#,
        |sent| {
            let slug = sent.spelled::<Slug>("slug");
            let name = sent.text("name");
            let owner = sent.spelled::<TenantId>("owner");
            Some((slug?, name?, owner?))
        },
    );
    let problems = problems_of(taken);
    let named: Vec<&str> = problems
        .as_object()
        .expect("problems by member")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(named, ["colour", "name", "nmae", "owner", "slug"]);
    assert_eq!(problems["name"], "the member is missing");
    assert_eq!(problems["owner"], "the member must be text");
    assert_eq!(problems["colour"], "there is no such member");
    assert_eq!(problems["nmae"], "there is no such member");
    assert!(
        problems["slug"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
}

#[test]
fn a_member_is_never_converted_from_another_kind() {
    let text = |value: Value| {
        members(json!({ "name": value }).to_string().as_bytes(), |sent| {
            sent.text("name")
        })
    };
    assert_eq!(text(json!("x")).expect("text"), "x");
    for value in [json!(1), json!(true), json!(null), json!(["x"]), json!({})] {
        assert_eq!(
            problems_of(text(value.clone()))["name"],
            "the member must be text",
            "{value}"
        );
    }
    let object = |value: Value| {
        members(json!({ "fields": value }).to_string().as_bytes(), |sent| {
            sent.object("fields")
        })
    };
    assert!(object(json!({ "title": "T" })).is_ok());
    for value in [json!("{}"), json!([]), json!(null), json!(1)] {
        assert_eq!(
            problems_of(object(value.clone()))["fields"],
            "the member must be an object",
            "{value}"
        );
    }
}

#[test]
fn the_number_of_a_revision_is_a_whole_number_from_one() {
    let read = |value: Value| {
        members(
            json!({ "based_on": value }).to_string().as_bytes(),
            |sent| sent.revision("based_on"),
        )
    };
    assert_eq!(read(json!(1)).expect("a revision"), 1);
    assert_eq!(
        read(json!(4_294_967_295_u64)).expect("a revision"),
        u32::MAX
    );
    for value in [
        json!(0),
        json!(-1),
        json!(1.5),
        json!(1.0),
        json!("1"),
        json!(true),
        json!(null),
        json!([1]),
        json!(4_294_967_296_u64),
    ] {
        assert_eq!(
            problems_of(read(value.clone()))["based_on"],
            "the member must be the number of a revision: a whole number from 1",
            "{value}"
        );
    }
}

#[test]
fn ready_says_a_revision_or_null_and_must_say_one() {
    let read = |body: Value| {
        members(body.to_string().as_bytes(), |sent| {
            sent.revision_or_null("revision")
        })
    };
    assert_eq!(read(json!({ "revision": 3 })).expect("a revision"), Some(3));
    assert_eq!(read(json!({ "revision": null })).expect("null"), None);
    // Saying nothing is not a way to withdraw.
    assert_eq!(
        problems_of(read(json!({})))["revision"],
        "the member is missing"
    );
    assert_eq!(
        problems_of(read(json!({ "revision": 3, "other": 1 })))["other"],
        "there is no such member"
    );
    for value in [
        json!(0),
        json!(-1),
        json!(1.5),
        json!("3"),
        json!(true),
        json!([3]),
        json!(4_294_967_296_u64),
    ] {
        assert!(
            problems_of(read(json!({ "revision": value })))["revision"]
                .as_str()
                .is_some_and(|problem| problem.contains("whole number from 1")),
            "{value}"
        );
    }
}

#[test]
fn a_member_that_may_be_left_out_is_there_or_not_and_never_null() {
    let read = |body: Value| {
        members(body.to_string().as_bytes(), |sent| {
            sent.spelled_if_there::<Slug>("release")
        })
    };
    assert_eq!(read(json!({})).expect("left out"), None);
    assert_eq!(
        read(json!({ "release": "north" }))
            .expect("there")
            .map(|slug| slug.to_string()),
        Some("north".to_owned())
    );
    assert_eq!(
        problems_of(read(json!({ "release": null })))["release"],
        "the member must be text"
    );
}

#[test]
fn one_of_a_few_words_names_the_words() {
    let read = |value: &str| {
        members(json!({ "kind": value }).to_string().as_bytes(), |sent| {
            sent.one_of("kind", "publish, reactivate", |word| {
                (word == "publish").then_some(1)
            })
        })
    };
    assert_eq!(read("publish").expect("a word"), 1);
    for other in ["Publish", "", "rollback", " publish"] {
        assert_eq!(
            problems_of(read(other))["kind"],
            "the member must be one of: publish, reactivate",
            "{other:?}"
        );
    }
}

#[test]
fn a_route_can_refuse_what_only_it_can_see() {
    let taken: Result<u8, _> = members(br#"{"a":"x"}"#, |sent| {
        let _ = sent.text("a");
        sent.refuse("a", "does not go together with the address");
        None
    });
    assert_eq!(
        problems_of(taken)["a"],
        "does not go together with the address"
    );
}
