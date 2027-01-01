use teigdeig_core::hostname::Hostname;

use super::{ApiConfig, ConfigError, ConfigValues, SignIn, names, operator};

const KEY: &str = "0123456789abcdef0123456789abcdef";

fn development() -> ConfigValues<'static> {
    ConfigValues {
        environment: Some("development"),
        studio_hosts: Some("studio.localhost"),
        reserved_suffixes: None,
        development_key: Some(KEY),
        operator: Some("prn_00000000000000000000000001"),
    }
}

#[test]
fn a_development_configuration_has_a_sign_in() {
    let config = ApiConfig::from_values(development()).unwrap();
    assert!(config.has_sign_in());
    let SignIn::Development { .. } = &config.sign_in else {
        panic!("no sign-in")
    };
    assert_eq!(
        operator(&development()).unwrap().unwrap().to_string(),
        "prn_00000000000000000000000001"
    );
}

/// What a Worker gives its ports as the operator.
#[test]
fn the_configuration_names_an_operator_in_development_only() {
    let named = operator(&development()).unwrap().expect("an operator");
    assert_eq!(named.to_string(), "prn_00000000000000000000000001");
    for environment in [None, Some(""), Some("production"), Some("Development")] {
        let values = ConfigValues {
            environment,
            ..development()
        };
        assert_eq!(operator(&values).unwrap(), None, "{environment:?}");
    }
    for blank in [None, Some(""), Some("  ")] {
        let values = ConfigValues {
            operator: blank,
            ..development()
        };
        assert_eq!(operator(&values).unwrap(), None, "{blank:?}");
    }
}

#[test]
fn the_key_is_not_kept() {
    let config = ApiConfig::from_values(development()).unwrap();
    assert!(!format!("{config:?}").contains(KEY));
}

#[test]
fn nothing_that_is_printed_shows_the_key_or_its_digest() {
    use teigdeig_core::digest::Sha256;

    let values = development();
    let digest = Sha256::of(KEY.as_bytes()).to_string();
    let config = ApiConfig::from_values(values).unwrap();
    for printed in [
        format!("{values:?}"),
        format!("{values:#?}"),
        format!("{config:?}"),
        format!("{config:#?}"),
        format!("{:?}", config.sign_in),
    ] {
        assert!(!printed.contains(KEY), "{printed}");
        assert!(!printed.contains(&digest), "{printed}");
        assert!(printed.contains("[not shown]"), "{printed}");
    }
    // What is no secret is still there to be read.
    assert!(format!("{values:?}").contains("studio.localhost"));
    assert!(format!("{values:?}").contains("prn_00000000000000000000000001"));
    // A configuration without a key says so, and does not pretend.
    let without = ConfigValues {
        development_key: None,
        ..values
    };
    assert!(format!("{without:?}").contains("development_key: None"));
}

#[test]
fn only_the_environment_development_has_a_sign_in() {
    for environment in [
        None,
        Some(""),
        Some("production"),
        Some("Development"),
        Some("development "),
    ] {
        let config = ApiConfig::from_values(ConfigValues {
            environment,
            ..development()
        })
        .unwrap();
        assert!(!config.has_sign_in(), "{environment:?}");
    }
}

#[test]
fn a_development_key_that_is_weak_is_refused() {
    let long = "k".repeat(257);
    for key in [
        None,
        Some(""),
        Some("short"),
        Some("0123456789abcdef0123456789abcde"),
        Some(long.as_str()),
    ] {
        let values = ConfigValues {
            development_key: key,
            ..development()
        };
        assert_eq!(
            ApiConfig::from_values(values),
            Err(ConfigError::DevelopmentKey),
            "{key:?}"
        );
    }
    for key in [
        "0123456789abcdef 0123456789abcdef",
        "0123456789abcdef0123456789abcdé!",
        "0123456789abcdef0123456789abcde\n",
    ] {
        let values = ConfigValues {
            development_key: Some(key),
            ..development()
        };
        assert_eq!(
            ApiConfig::from_values(values),
            Err(ConfigError::DevelopmentKey),
            "{key:?}"
        );
    }
}

#[test]
fn the_studio_needs_a_hostname() {
    for hosts in [None, Some(""), Some(" , ")] {
        let values = ConfigValues {
            studio_hosts: hosts,
            ..development()
        };
        assert_eq!(
            ApiConfig::from_values(values),
            Err(ConfigError::NoStudioHost),
            "{hosts:?}"
        );
    }
    let values = ConfigValues {
        studio_hosts: Some("studio.localhost, not a host"),
        ..development()
    };
    assert_eq!(
        ApiConfig::from_values(values),
        Err(ConfigError::Hostname {
            variable: names::STUDIO_HOSTS,
            value: "not a host".into()
        })
    );
}

#[test]
fn the_studio_answers_on_its_hostnames_and_on_no_other() {
    let values = ConfigValues {
        studio_hosts: Some("studio.localhost, Studio.Example.COM"),
        ..development()
    };
    let config = ApiConfig::from_values(values).unwrap();
    for host in [
        "studio.localhost",
        "STUDIO.localhost",
        "studio.example.com",
        "studio.example.com.",
    ] {
        assert!(config.answers_on(host), "{host}");
    }
    for host in [
        "",
        "localhost",
        "www.north.example",
        "evil.studio.localhost",
        "studio.localhost:8787",
        "studio.localhost.evil.example",
    ] {
        assert!(!config.answers_on(host), "{host}");
    }
}

#[test]
fn the_hostnames_of_the_studio_and_the_reserved_suffixes_cannot_be_bound() {
    let values = ConfigValues {
        reserved_suffixes: Some("sites.example.com"),
        ..development()
    };
    let config = ApiConfig::from_values(values).unwrap();
    let reserved = |name: &str| config.reserved.contains(&Hostname::parse(name).unwrap());
    assert!(reserved("studio.localhost"));
    assert!(reserved("north.sites.example.com"));
    assert!(!reserved("www.north.example"));

    let values = ConfigValues {
        reserved_suffixes: Some("not a host"),
        ..development()
    };
    assert!(matches!(
        ApiConfig::from_values(values),
        Err(ConfigError::Hostname { .. })
    ));
}

#[test]
fn an_operator_that_is_no_principal_is_refused() {
    let values = ConfigValues {
        operator: Some("ten_00000000000000000000000001"),
        ..development()
    };
    assert_eq!(ApiConfig::from_values(values), Err(ConfigError::Operator));
    // No operator at all is a configuration: nobody is the operator.
    let values = ConfigValues {
        operator: None,
        ..development()
    };
    assert!(ApiConfig::from_values(values).is_ok());
}

#[test]
fn an_error_names_its_variable_and_never_the_key() {
    let values = ConfigValues {
        development_key: Some("short-secret"),
        ..development()
    };
    let error = ApiConfig::from_values(values).unwrap_err();
    assert!(error.to_string().contains(names::DEVELOPMENT_KEY));
    assert!(!error.to_string().contains("short-secret"));
}

#[test]
fn an_answer_for_a_request_that_could_not_be_handed_over_has_the_shape_of_every_other() {
    let response = crate::unreadable("the address is no URL: secret-looking detail");
    assert_eq!(response.status, 400);
    let body = String::from_utf8(response.body.clone()).unwrap();
    assert!(
        body.contains("urn:teigdeig:problem:invalid-request"),
        "{body}"
    );
    assert!(!body.contains("secret-looking"), "{body}");
    assert_eq!(
        response.header("content-type"),
        Some("application/problem+json")
    );
    assert_eq!(response.header("cache-control"), Some("no-store"));
    assert!(response.log.unwrap().contains("secret-looking"));

    let response = crate::misconfigured(&ConfigError::Runtime("random generator"));
    assert_eq!(response.status, 503);
    assert!(response.log.unwrap().contains("random generator"));
}
