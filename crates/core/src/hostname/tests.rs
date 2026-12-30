use super::{Hostname, HostnameError};

fn host(text: &str) -> Hostname {
    Hostname::parse(text).expect("a hostname")
}

#[test]
fn a_hostname_has_one_spelling() {
    assert_eq!(host("www.example.org").as_str(), "www.example.org");
    assert_eq!(host("WWW.Example.ORG").as_str(), "www.example.org");
    assert_eq!(host("www.example.org.").as_str(), "www.example.org");
    assert_eq!(host("WWW.EXAMPLE.ORG."), host("www.example.org"));
    assert_eq!(host("a-b.c-d.example").as_str(), "a-b.c-d.example");
    assert_eq!(host("1.example").as_str(), "1.example");
}

#[test]
fn an_internationalised_name_is_accepted_in_its_ascii_form_only() {
    assert_eq!(
        host("xn--smrbrd-cyad.example").as_str(),
        "xn--smrbrd-cyad.example"
    );
    assert_eq!(
        Hostname::parse("smørbrød.example"),
        Err(HostnameError::NotAscii)
    );
    assert_eq!(Hostname::parse("例え.テスト"), Err(HostnameError::NotAscii));
    // A full-width dot is not a dot.
    assert_eq!(
        Hostname::parse("www。example。org"),
        Err(HostnameError::NotAscii)
    );
}

#[test]
fn what_is_not_a_plain_hostname_is_refused() {
    assert_eq!(Hostname::parse(""), Err(HostnameError::Empty));
    assert_eq!(Hostname::parse("."), Err(HostnameError::Empty));
    assert_eq!(
        Hostname::parse("example.org:8080"),
        Err(HostnameError::Port)
    );
    assert_eq!(
        Hostname::parse("example..org"),
        Err(HostnameError::EmptyLabel)
    );
    assert_eq!(
        Hostname::parse(".example.org"),
        Err(HostnameError::EmptyLabel)
    );
    assert_eq!(
        Hostname::parse("example.org.."),
        Err(HostnameError::EmptyLabel)
    );
    assert_eq!(
        Hostname::parse("localhost"),
        Err(HostnameError::SingleLabel)
    );
    assert_eq!(Hostname::parse("-a.example"), Err(HostnameError::Hyphen));
    assert_eq!(Hostname::parse("a-.example"), Err(HostnameError::Hyphen));
    assert_eq!(
        Hostname::parse("192.0.2.1"),
        Err(HostnameError::NumericLastLabel)
    );
    assert_eq!(
        Hostname::parse("example.123"),
        Err(HostnameError::NumericLastLabel)
    );
    for text in [
        "*.example.org",
        "exa mple.org",
        "example.org/path",
        "user@example.org",
        "exa_mple.org",
        "[2001:db8::1]",
        "2001:db8::1",
        "example.org:",
        "example.org:http",
        "example.org\n",
        "example.org\0",
        "example.org?x",
        "example.org#x",
        "example.org%2e",
    ] {
        assert_eq!(
            Hostname::parse(text),
            Err(HostnameError::Character),
            "{text:?}"
        );
    }
}

#[test]
fn the_limits_of_length_are_exact() {
    let label = "a".repeat(63);
    assert!(Hostname::parse(&format!("{label}.example")).is_ok());
    assert_eq!(
        Hostname::parse(&format!("{label}a.example")),
        Err(HostnameError::LabelTooLong)
    );
    // Four labels of 61, 63, 63 and 63 characters and three dots: 253.
    let longest = format!("{}.{label}.{label}.{label}", "a".repeat(61));
    assert_eq!(longest.len(), 253);
    assert!(Hostname::parse(&longest).is_ok());
    assert!(Hostname::parse(&format!("{longest}.")).is_ok());
    assert_eq!(
        Hostname::parse(&format!("a{longest}")),
        Err(HostnameError::TooLong)
    );
}

#[test]
fn a_name_is_under_a_suffix_only_at_a_dot() {
    let suffix = host("teigdeig.example");
    assert!(host("teigdeig.example").is_under(&suffix));
    assert!(host("studio.teigdeig.example").is_under(&suffix));
    assert!(host("a.b.teigdeig.example").is_under(&suffix));
    assert!(!host("notteigdeig.example").is_under(&suffix));
    assert!(!host("teigdeig.example.org").is_under(&suffix));
    assert!(!host("example.org").is_under(&suffix));
}

#[test]
fn a_stored_hostname_is_read_in_its_canonical_spelling_only() {
    assert_eq!(
        serde_json::from_str::<Hostname>("\"www.example.org\"").expect("parses"),
        host("www.example.org")
    );
    // What is repaired for a person who types is refused in a document:
    // this code never wrote it.
    for stored in ["\"WWW.Example.org\"", "\"www.example.org.\"", "\"../x\""] {
        assert!(
            serde_json::from_str::<Hostname>(stored).is_err(),
            "{stored}"
        );
    }
    assert_eq!(
        serde_json::to_string(&host("www.example.org")).expect("serializes"),
        "\"www.example.org\""
    );
}
