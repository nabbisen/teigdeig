use super::{Method, Route};

const TENANT: &str = "ten_00000000000000000000000001";
const SITE: &str = "sit_00000000000000000000000002";
const PRINCIPAL: &str = "prn_00000000000000000000000003";
const ENTRY: &str = "ent_00000000000000000000000004";
const PUBLICATION: &str = "pub_00000000000000000000000005";

fn every_path() -> Vec<String> {
    vec![
        "/v0/me".into(),
        "/v0/schemas".into(),
        "/v0/principals".into(),
        "/v0/tenants".into(),
        "/v0/hostnames/www.north.example".into(),
        format!("/v0/tenants/{TENANT}"),
        format!("/v0/tenants/{TENANT}/members"),
        format!("/v0/tenants/{TENANT}/members/{PRINCIPAL}"),
        format!("/v0/tenants/{TENANT}/entries"),
        format!("/v0/tenants/{TENANT}/entries/{ENTRY}"),
        format!("/v0/tenants/{TENANT}/entries/{ENTRY}/revisions"),
        format!("/v0/tenants/{TENANT}/entries/{ENTRY}/ready"),
        format!("/v0/tenants/{TENANT}/sites/{SITE}/publications"),
        format!("/v0/tenants/{TENANT}/sites/{SITE}/releases"),
        format!("/v0/tenants/{TENANT}/publications/{PUBLICATION}"),
        format!("/v0/tenants/{TENANT}/publications/{PUBLICATION}/abandon"),
    ]
}

#[test]
fn every_path_is_a_route_of_its_own() {
    let routes: Vec<Route> = every_path()
        .iter()
        .map(|path| Route::parse(path).unwrap_or_else(|| panic!("{path}")))
        .collect();
    for (index, route) in routes.iter().enumerate() {
        assert!(!route.methods().is_empty());
        assert_eq!(
            routes.iter().filter(|other| *other == route).count(),
            1,
            "route {index}"
        );
    }
    assert!(matches!(routes.first(), Some(Route::Me)));
    assert!(matches!(routes.last(), Some(Route::Abandon(..))));
}

#[test]
fn a_route_of_a_tenant_knows_its_tenant() {
    for path in every_path() {
        let route = Route::parse(&path).unwrap();
        let tenant = route.tenant().map(|tenant| tenant.to_string());
        assert_eq!(
            tenant.as_deref(),
            path.contains(TENANT).then_some(TENANT),
            "{path}"
        );
    }
}

#[test]
fn a_path_that_is_almost_a_route_is_none() {
    for path in every_path() {
        for almost in [
            format!("{path}/"),
            format!("{path}/extra"),
            format!("/{path}"),
            path.replacen("/v0/", "/V0/", 1),
            path.replacen("/v0/", "/v1/", 1),
            path.replacen("/v0/", "/", 1),
            path.replacen("/v0/", "/v0//", 1),
        ] {
            assert_eq!(Route::parse(&almost), None, "{almost}");
        }
        // Something after the last part makes the path nothing — except
        // where the last part is a value: that is kept as it was written,
        // and is refused as a value where the route is answered.
        for almost in [format!("{path}%20"), format!("{path}?x")] {
            match Route::parse(&almost) {
                None => {}
                Some(Route::Hostname(written)) => assert!(almost.ends_with(&written)),
                Some(other) => panic!("{almost} is {other:?}"),
            }
        }
    }
    for path in ["", "/", "/v0", "/v0/", "v0/me", "/v0/unknown"] {
        assert_eq!(Route::parse(path), None, "{path:?}");
    }
}

#[test]
fn an_identifier_of_another_kind_is_not_found() {
    for path in [
        format!("/v0/tenants/{SITE}"),
        format!("/v0/tenants/{TENANT}/members/{TENANT}"),
        format!("/v0/tenants/{TENANT}/entries/{PUBLICATION}"),
        format!("/v0/tenants/{TENANT}/sites/{TENANT}/releases"),
        format!("/v0/tenants/{TENANT}/publications/{ENTRY}"),
        "/v0/tenants/ten_1".to_owned(),
        "/v0/tenants/TEN_00000000000000000000000001".to_owned(),
        "/v0/tenants/ten_0000000000000000000000000l".to_owned(),
    ] {
        assert_eq!(Route::parse(&path), None, "{path}");
    }
}

#[test]
fn the_hostname_of_a_binding_is_a_value_and_is_kept_as_it_was_written() {
    // What is wrong with a hostname is said where the route is answered:
    // here the path is a route whatever the hostname is.
    for written in [
        "www.north.example",
        "WWW.north.example",
        "www.north.example.",
        "localhost",
        "www.north.example:8080",
        "%2e%2e",
    ] {
        assert_eq!(
            Route::parse(&format!("/v0/hostnames/{written}")),
            Some(Route::Hostname(written.to_owned())),
            "{written}"
        );
    }
    assert_eq!(Route::parse("/v0/hostnames/"), None);
    assert_eq!(Route::parse("/v0/hostnames/a/b"), None);
}

#[test]
fn a_route_is_for_the_operator_or_for_a_member_with_a_permission_or_for_anyone_signed_in() {
    use teigdeig_core::authz::Permission as P;
    let mut for_members = 0;
    for path in every_path() {
        let route = Route::parse(&path).unwrap();
        for method in route.methods() {
            let permission = route.permission(*method);
            // A route of a tenant needs a permission, and no other does.
            assert_eq!(permission.is_some(), route.tenant().is_some(), "{path}");
            assert!(
                !(route.operator_only() && route.tenant().is_some()),
                "{path}"
            );
            if let Some(permission) = permission {
                // Reading never needs a permission that changes something.
                assert_eq!(
                    permission.changes_state(),
                    *method != Method::Get,
                    "{} {path}",
                    method.name()
                );
                for_members += 1;
            }
        }
    }
    assert_eq!(for_members, 13);
    let needs = |path: String, method| Route::parse(&path).unwrap().permission(method);
    assert_eq!(
        needs(format!("/v0/tenants/{TENANT}/entries"), Method::Get),
        Some(P::ContentRead)
    );
    assert_eq!(
        needs(format!("/v0/tenants/{TENANT}/entries"), Method::Post),
        Some(P::ContentWrite)
    );
    assert_eq!(
        needs(
            format!("/v0/tenants/{TENANT}/sites/{SITE}/publications"),
            Method::Post
        ),
        Some(P::PublicationRequest)
    );
    assert_eq!(
        needs(
            format!("/v0/tenants/{TENANT}/publications/{PUBLICATION}/abandon"),
            Method::Post
        ),
        Some(P::PublicationRequest)
    );
    for path in ["/v0/principals", "/v0/tenants", "/v0/hostnames/x.example"] {
        assert!(Route::parse(path).unwrap().operator_only(), "{path}");
    }
    for path in ["/v0/me", "/v0/schemas"] {
        let route = Route::parse(path).unwrap();
        assert!(!route.operator_only() && route.tenant().is_none(), "{path}");
    }
}

#[test]
fn methods_are_spelled_in_capitals() {
    for method in [Method::Get, Method::Post, Method::Put] {
        assert_eq!(Method::parse(method.name()), Some(method));
        assert_eq!(Method::parse(&method.name().to_lowercase()), None);
    }
    for other in ["", "DELETE", "PATCH", "HEAD", "OPTIONS", "GET "] {
        assert_eq!(Method::parse(other), None, "{other:?}");
    }
}
