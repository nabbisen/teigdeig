use teigdeig_core::digest::Sha256;

use super::{bearer, same};

#[test]
fn a_bearer_token_is_one_word_after_the_scheme() {
    assert_eq!(bearer("Bearer abc"), Some("abc"));
    assert_eq!(bearer("bearer abc"), Some("abc"));
    assert_eq!(bearer("BEARER a.b-c_d~e+f/g="), Some("a.b-c_d~e+f/g="));
    for header in [
        "",
        "Bearer",
        "Bearer ",
        "Bearer  abc",
        "Bearer a b",
        "Basic abc",
        "abc",
        "Bearer\tabc",
        "Bearer abc\n",
    ] {
        assert_eq!(bearer(header), None, "{header:?}");
    }
}

#[test]
fn digests_are_the_same_only_when_every_byte_is() {
    let one = Sha256::of(b"one");
    assert!(same(&one, &Sha256::of(b"one")));
    assert!(!same(&one, &Sha256::of(b"two")));
    // A difference in one bit of the last byte is a difference.
    let mut bytes = *one.as_bytes();
    bytes[31] ^= 1;
    assert!(!same(&one, &Sha256::from_bytes(bytes)));
    let mut bytes = *one.as_bytes();
    bytes[0] ^= 0x80;
    assert!(!same(&one, &Sha256::from_bytes(bytes)));
}

#[test]
fn a_request_that_is_printed_does_not_show_its_key() {
    use crate::http::ApiRequest;

    let request = ApiRequest {
        method: "GET",
        host: "studio.localhost",
        path: "/v0/me",
        query: None,
        authorization: Some("Bearer 0123456789abcdef0123456789abcdef"),
        principal: Some("prn_00000000000000000000000001"),
        content_type: None,
        content_length: None,
        idempotency_key: None,
    };
    for printed in [format!("{request:?}"), format!("{request:#?}")] {
        assert!(!printed.contains("0123456789abcdef"), "{printed}");
        assert!(!printed.contains("Bearer"), "{printed}");
        assert!(printed.contains("[not shown]"), "{printed}");
        // The rest of the request is what a log is for.
        assert!(printed.contains("/v0/me"), "{printed}");
        assert!(
            printed.contains("prn_00000000000000000000000001"),
            "{printed}"
        );
    }
    let without = ApiRequest {
        authorization: None,
        ..request
    };
    assert!(format!("{without:?}").contains("authorization: None"));
}
