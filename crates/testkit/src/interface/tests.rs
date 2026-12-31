use std::cell::Cell;

use serde_json::{Value, json};
use teigdeig_api::{
    ApiConfig, ApiRequest, ApiResponse, ConfigError, ConfigValues, MAX_BODY_BYTES, handle,
    misconfigured,
};
use teigdeig_app::list::MAX_LISTED;
use teigdeig_app::publishing;
use teigdeig_core::authz::{Permission, Role};
use teigdeig_core::release::keys;

use crate::bucket::Held;
use crate::faults::FaultMode;
use crate::fixture::{Parcel, Stage};
use crate::run;

const KEY: &str = "development-key-0123456789abcdef-0123456789";
const HOST: &str = "studio.localhost";
const JSON: &str = "application/json";

/// A studio on a stage, and a client of it.
struct Studio {
    stage: Stage,
    config: ApiConfig,
    operator: String,
}

/// What a client sends. `new` is a request that is signed in and well-formed.
#[derive(Clone)]
struct Call<'a> {
    method: &'a str,
    /// The path, with the query if there is one.
    target: &'a str,
    host: &'a str,
    key: Option<&'a str>,
    principal: Option<&'a str>,
    content_type: Option<&'a str>,
    length: Length<'a>,
    idempotency_key: Option<&'a str>,
    body: Vec<u8>,
}

/// What a request says about the length of its body.
#[derive(Clone, Copy)]
enum Length<'a> {
    /// What a client says by itself: the length of what it sends.
    Actual,
    /// Something else.
    Declared(&'a str),
    /// Nothing.
    Missing,
}

impl<'a> Call<'a> {
    fn new(principal: &'a str, method: &'a str, target: &'a str, body: Option<&Value>) -> Self {
        Self {
            method,
            target,
            host: HOST,
            key: Some(KEY),
            principal: Some(principal),
            content_type: body.map(|_| JSON),
            length: Length::Actual,
            idempotency_key: None,
            body: body
                .map(|value| value.to_string().into_bytes())
                .unwrap_or_default(),
        }
    }
}

/// One thing that a member can do: a valid request for it, without the
/// member.
struct Operation {
    method: &'static str,
    target: String,
    body: Option<Value>,
    key: Option<&'static str>,
}

impl Operation {
    fn new(method: &'static str, target: String, body: Option<Value>) -> Self {
        Self {
            method,
            target,
            body,
            key: None,
        }
    }

    fn call<'a>(&'a self, principal: &'a str) -> Call<'a> {
        let call = Call::new(principal, self.method, &self.target, self.body.as_ref());
        Call {
            idempotency_key: self.key,
            ..call
        }
    }
}

/// What a client gets.
struct Reply {
    status: u16,
    json: Value,
    response: ApiResponse,
    /// Whether the studio read the body of the request.
    read_body: bool,
}

impl Reply {
    fn problem(&self) -> &str {
        self.json["type"]
            .as_str()
            .unwrap_or_default()
            .trim_start_matches("urn:teigdeig:problem:")
    }
}

fn text(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or_else(|| panic!("not text: {value}"))
        .to_owned()
}

fn config(environment: &str, operator: &str) -> ApiConfig {
    ApiConfig::from_values(ConfigValues {
        environment: Some(environment),
        studio_hosts: Some(HOST),
        reserved_suffixes: Some("sites.teigdeig.example"),
        development_key: Some(KEY),
        operator: Some(operator),
    })
    .unwrap()
}

impl Studio {
    fn new() -> Self {
        let stage = Stage::new();
        let operator = stage.operator.principal().to_string();
        Self {
            config: config("development", &operator),
            stage,
            operator,
        }
    }

    fn send(&self, call: &Call<'_>) -> Reply {
        let (path, query) = match call.target.split_once('?') {
            Some((path, query)) => (path, Some(query)),
            None => (call.target, None),
        };
        let authorization = call.key.map(|key| format!("Bearer {key}"));
        let actual = call.body.len().to_string();
        let content_length = match call.length {
            // A client announces what it sends, and with these methods also
            // that it sends nothing.
            Length::Actual => {
                (!call.body.is_empty() || call.method != "GET").then_some(actual.as_str())
            }
            Length::Declared(text) => Some(text),
            Length::Missing => None,
        };
        let request = ApiRequest {
            method: call.method,
            host: call.host,
            path,
            query,
            authorization: authorization.as_deref(),
            principal: call.principal,
            content_type: call.content_type,
            content_length,
            idempotency_key: call.idempotency_key,
        };
        let read_body = Cell::new(false);
        let body = async {
            read_body.set(true);
            Ok(call.body.clone())
        };
        let response = run(handle(&*self.stage.world, &self.config, &request, body));
        let json = serde_json::from_slice(&response.body).unwrap_or_else(|error| {
            panic!(
                "{} {}: the answer is not JSON: {error}",
                call.method, call.target
            )
        });
        Reply {
            status: response.status,
            json,
            response,
            read_body: read_body.get(),
        }
    }

    fn get(&self, principal: &str, target: &str) -> Reply {
        self.send(&Call::new(principal, "GET", target, None))
    }

    fn post(&self, principal: &str, target: &str, body: &Value) -> Reply {
        self.send(&Call::new(principal, "POST", target, Some(body)))
    }

    fn put(&self, principal: &str, target: &str, body: &Value) -> Reply {
        self.send(&Call::new(principal, "PUT", target, Some(body)))
    }

    fn publish(&self, principal: &str, target: &str, key: &str, body: &Value) -> Reply {
        let call = Call::new(principal, "POST", target, Some(body));
        self.send(&Call {
            idempotency_key: Some(key),
            ..call
        })
    }
}

/// A studio with a tenant that wrote and published, and the identifiers
/// that its addresses need.
struct Prepared {
    studio: Studio,
    parcel: Parcel,
    owner: String,
    tenant: String,
    site: String,
    entry: String,
    publication: String,
}

fn prepared() -> Prepared {
    let studio = Studio::new();
    let parcel = studio.stage.parcel("north");
    let session = studio.stage.owner(&parcel);
    let entry = studio
        .stage
        .ready_article(&session, "bread", "Bread")
        .to_string();
    let publication = studio
        .stage
        .publish(&session, &parcel, "first")
        .id
        .to_string();
    Prepared {
        owner: parcel.owner.to_string(),
        tenant: parcel.tenant.id.to_string(),
        site: parcel.site.id.to_string(),
        entry,
        publication,
        parcel,
        studio,
    }
}

impl Prepared {
    fn member(&self, role: Role) -> String {
        self.studio
            .stage
            .member(&self.parcel, role)
            .principal()
            .to_string()
    }

    /// Every address of the studio, with the methods that it answers to.
    fn addresses(&self) -> Vec<(String, &'static [&'static str])> {
        let Self {
            tenant,
            site,
            entry,
            publication,
            owner,
            ..
        } = self;
        vec![
            ("/v0/me".into(), &["GET"]),
            ("/v0/schemas".into(), &["GET"]),
            ("/v0/principals".into(), &["POST"]),
            ("/v0/tenants".into(), &["POST"]),
            ("/v0/hostnames/www.other.example".into(), &["PUT"]),
            (format!("/v0/tenants/{tenant}"), &["GET"]),
            (format!("/v0/tenants/{tenant}/members"), &["GET"]),
            (format!("/v0/tenants/{tenant}/members/{owner}"), &["PUT"]),
            (format!("/v0/tenants/{tenant}/entries"), &["GET", "POST"]),
            (format!("/v0/tenants/{tenant}/entries/{entry}"), &["GET"]),
            (
                format!("/v0/tenants/{tenant}/entries/{entry}/revisions"),
                &["POST"],
            ),
            (
                format!("/v0/tenants/{tenant}/entries/{entry}/ready"),
                &["PUT"],
            ),
            (
                format!("/v0/tenants/{tenant}/sites/{site}/publications"),
                &["GET", "POST"],
            ),
            (
                format!("/v0/tenants/{tenant}/sites/{site}/releases"),
                &["GET"],
            ),
            (
                format!("/v0/tenants/{tenant}/publications/{publication}"),
                &["GET"],
            ),
            (
                format!("/v0/tenants/{tenant}/publications/{publication}/abandon"),
                &["POST"],
            ),
        ]
    }

    /// The operations for a test that only wants refusals: the publication
    /// to give up is one that is published, and nothing is prepared.
    fn operations_without_preparing(&self) -> Vec<(Operation, Permission)> {
        self.operations_with(self.publication.clone())
    }

    /// Starts a publication of the site and stops it before its activation.
    /// It is in the way of the next one until it is given up.
    fn stuck(&self) -> String {
        let stage = &self.studio.stage;
        let session = stage.owner(&self.parcel);
        stage
            .world
            .faults
            .arm_named("bucket.create", FaultMode::Before);
        assert!(stage.try_publish(&session, &self.parcel, "stuck").is_err());
        assert!(stage.world.faults.disarm());
        run(publishing::publications(
            &*stage.world,
            &session,
            self.parcel.site.id,
        ))
        .unwrap()
        .items
        .remove(0)
        .id
        .to_string()
    }

    /// Everything that a member can do, with a valid request for it and the
    /// permission that it is documented to need.
    ///
    /// One of them gives a publication up, so this leaves one to give up:
    /// call it once for a world, and before the world is looked at.
    fn operations(&self) -> Vec<(Operation, Permission)> {
        self.operations_with(self.stuck())
    }

    fn operations_with(&self, stuck: String) -> Vec<(Operation, Permission)> {
        let Self {
            tenant,
            site,
            entry,
            publication,
            ..
        } = self;
        let newcomer = self.studio.stage.principal("A newcomer");
        let home = format!("/v0/tenants/{tenant}");
        let fields = json!({ "title": "Rye", "body": "Dark." });
        let get = |target: String| Operation::new("GET", target, None);
        let publish = Operation {
            key: Some("next"),
            ..Operation::new(
                "POST",
                format!("{home}/sites/{site}/publications"),
                Some(json!({ "kind": "publish" })),
            )
        };
        vec![
            (get(home.clone()), Permission::TenantRead),
            (get(format!("{home}/members")), Permission::MembersRead),
            (
                Operation::new(
                    "PUT",
                    format!("{home}/members/{newcomer}"),
                    Some(json!({ "role": "viewer" })),
                ),
                Permission::MembersManage,
            ),
            (get(format!("{home}/entries")), Permission::ContentRead),
            (
                get(format!("{home}/entries/{entry}")),
                Permission::ContentRead,
            ),
            (
                Operation::new(
                    "POST",
                    format!("{home}/entries"),
                    Some(json!({ "schema": "article", "slug": "rye", "fields": fields })),
                ),
                Permission::ContentWrite,
            ),
            (
                Operation::new(
                    "POST",
                    format!("{home}/entries/{entry}/revisions"),
                    Some(json!({ "based_on": 1, "fields": fields })),
                ),
                Permission::ContentWrite,
            ),
            (
                Operation::new(
                    "PUT",
                    format!("{home}/entries/{entry}/ready"),
                    Some(json!({ "revision": 1 })),
                ),
                Permission::ContentMarkReady,
            ),
            // The publication that stopped is given up, and then the site
            // is free for the next one.
            (
                Operation::new("POST", format!("{home}/publications/{stuck}/abandon"), None),
                Permission::PublicationRequest,
            ),
            (publish, Permission::PublicationRequest),
            (
                get(format!("{home}/sites/{site}/publications")),
                Permission::PublicationRead,
            ),
            (
                get(format!("{home}/publications/{publication}")),
                Permission::PublicationRead,
            ),
            (
                get(format!("{home}/sites/{site}/releases")),
                Permission::PublicationRead,
            ),
        ]
    }
}

// --------------------------------------------------------------- a journey

#[test]
fn a_journey_from_an_empty_platform_to_a_public_site() {
    let studio = Studio::new();
    let operator = studio.operator.clone();

    // The operator records two people and gives one of them a tenant.
    let ada = studio.post(
        &operator,
        "/v0/principals",
        &json!({ "display_name": "Ada" }),
    );
    assert_eq!(ada.status, 201, "{}", ada.json);
    let ada = text(&ada.json["id"]);
    let ben = text(
        &studio
            .post(
                &operator,
                "/v0/principals",
                &json!({ "display_name": "Ben" }),
            )
            .json["id"],
    );
    let created = studio.post(
        &operator,
        "/v0/tenants",
        &json!({ "slug": "north", "name": "North Bakery", "owner": ada }),
    );
    assert_eq!(created.status, 201, "{}", created.json);
    let tenant = text(&created.json["tenant"]["id"]);
    let site = text(&created.json["site"]["id"]);
    assert_eq!(
        created.response.header("location"),
        Some(format!("/v0/tenants/{tenant}").as_str())
    );
    let bound = studio.put(
        &operator,
        "/v0/hostnames/www.north.example",
        &json!({ "tenant": tenant, "site": site }),
    );
    assert_eq!(bound.status, 200, "{}", bound.json);
    assert_eq!(
        bound.json,
        json!({ "hostname": "www.north.example", "tenant": tenant, "site": site })
    );

    // Ada finds her tenant, and makes Ben an editor.
    let me = studio.get(&ada, "/v0/me");
    assert_eq!(me.json["operator"], json!(false));
    assert_eq!(me.json["tenants"][0]["id"], json!(tenant));
    assert_eq!(me.json["tenants"][0]["role"], json!("owner"));
    assert_eq!(me.json["tenants_complete"], json!(true));
    let home = format!("/v0/tenants/{tenant}");
    let overview = studio.get(&ada, &home);
    assert_eq!(overview.status, 200);
    assert_eq!(overview.json["tenant"]["slug"], json!("north"));
    assert_eq!(
        overview.json["sites"][0]["hostnames"],
        json!(["www.north.example"])
    );
    assert_eq!(overview.json["sites"][0]["active_release"], Value::Null);
    let member = studio.put(
        &ada,
        &format!("{home}/members/{ben}"),
        &json!({ "role": "editor" }),
    );
    assert_eq!(member.json, json!({ "principal": ben, "role": "editor" }));
    assert_eq!(
        studio.get(&ada, &format!("{home}/members")).json["members"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // Ben writes an article, and improves it.
    let schemas = studio.get(&ben, "/v0/schemas");
    assert_eq!(schemas.json["schemas"][0]["id"], json!("article"));
    let written = studio.post(
        &ben,
        &format!("{home}/entries"),
        &json!({ "schema": "article", "slug": "bread", "fields": { "title": "Bread", "body": "Flour, water." } }),
    );
    assert_eq!(written.status, 201, "{}", written.json);
    let entry = text(&written.json["entry"]["id"]);
    let address = format!("{home}/entries/{entry}");
    assert_eq!(written.response.header("location"), Some(address.as_str()));
    assert_eq!(written.json["revision"]["number"], json!(1));
    assert_eq!(written.json["revision"]["author"], json!(ben));
    let improved = studio.post(
        &ben,
        &format!("{address}/revisions"),
        &json!({ "based_on": 1, "fields": { "title": "Rye bread", "body": "Rye, water." } }),
    );
    assert_eq!(improved.status, 201, "{}", improved.json);
    assert_eq!(improved.json["entry"]["head_revision"], json!(2));
    assert_eq!(
        studio.get(&ben, &format!("{address}?revision=1")).json["revision"]["fields"]["title"],
        json!("Bread")
    );
    assert_eq!(
        studio.get(&ben, &address).json["revision"]["fields"]["title"],
        json!("Rye bread")
    );

    // An editor writes; what is published is not an editor's decision.
    let ready = format!("{address}/ready");
    let refused = studio.put(&ben, &ready, &json!({ "revision": 2 }));
    assert_eq!((refused.status, refused.problem()), (403, "forbidden"));
    assert_eq!(refused.json["permission"], json!("content.mark-ready"));
    let marked = studio.put(&ada, &ready, &json!({ "revision": 2 }));
    assert_eq!(marked.json["ready_revision"], json!(2));

    // Nothing is public until a publication.
    assert_eq!(
        studio
            .stage
            .get("www.north.example", "/content/v0/index.json"),
        None
    );
    let publications = format!("{home}/sites/{site}/publications");
    let published = studio.publish(&ada, &publications, "first", &json!({ "kind": "publish" }));
    assert_eq!(published.status, 201, "{}", published.json);
    assert_eq!(published.json["state"], json!("published"));
    assert_eq!(published.json["finished"], json!(true));
    assert_eq!(published.json["failure"], Value::Null);
    assert_eq!(
        published.response.header("location"),
        Some(format!("{home}/publications/{}", text(&published.json["id"])).as_str())
    );
    // The same request again finds the publication and makes nothing.
    let again = studio.publish(&ada, &publications, "first", &json!({ "kind": "publish" }));
    assert_eq!(again.status, 200, "{}", again.json);
    assert_eq!(again.json, published.json);
    assert_eq!(again.response.header("location"), None);
    let first = text(&published.json["release"]);
    let public = studio
        .stage
        .get(
            "www.north.example",
            "/content/v0/entries/article/bread.json",
        )
        .unwrap();
    assert!(public.contains("Rye bread"), "{public}");
    assert_eq!(
        studio.get(&ben, &home).json["sites"][0]["active_release"],
        json!(first)
    );

    // A second release, and back to the first.
    let third = studio.post(
        &ben,
        &format!("{address}/revisions"),
        &json!({ "based_on": 2, "fields": { "title": "Wheat bread", "body": "Wheat." } }),
    );
    assert_eq!(third.status, 201);
    studio.put(&ada, &ready, &json!({ "revision": 3 }));
    let second = studio.publish(&ada, &publications, "second", &json!({ "kind": "publish" }));
    assert_eq!(second.json["state"], json!("published"));
    let releases = studio.get(&ben, &format!("{home}/sites/{site}/releases"));
    assert_eq!(releases.json["releases"].as_array().unwrap().len(), 2);
    assert_eq!(releases.json["releases"][1]["id"], json!(first));
    assert_eq!(releases.json["releases"][0]["documents"], json!(2));

    let back = studio.publish(
        &ada,
        &publications,
        "back",
        &json!({ "kind": "reactivate", "release": first }),
    );
    assert_eq!(back.json["state"], json!("published"), "{}", back.json);
    let public = studio
        .stage
        .get(
            "www.north.example",
            "/content/v0/entries/article/bread.json",
        )
        .unwrap();
    assert!(public.contains("Rye bread"), "{public}");
    let history = studio.get(&ben, &publications);
    assert_eq!(history.json["publications"].as_array().unwrap().len(), 3);
    assert_eq!(history.json["publications"][0]["kind"], json!("reactivate"));
    let one = studio.get(
        &ben,
        &format!("{home}/publications/{}", text(&back.json["id"])),
    );
    assert_eq!(one.json, back.json);
}

// --------------------------------------------------------------- sign-in

#[test]
fn a_request_that_does_not_sign_in_learns_nothing() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let unsigned = |call: Call<'_>| {
        let reply = studio.send(&call);
        assert_eq!(
            (reply.status, reply.problem()),
            (401, "not-signed-in"),
            "{}",
            reply.json
        );
        assert!(
            !reply.read_body,
            "the body of a request that did not sign in was read"
        );
        assert!(
            reply
                .response
                .header("www-authenticate")
                .unwrap()
                .starts_with("Bearer")
        );
        reply.response.body
    };
    let good = Call::new(&prepared.owner, "GET", "/v0/me", None);
    assert_eq!(studio.send(&good).status, 200);

    // No key and a wrong key are one answer.
    let no_key = unsigned(Call {
        key: None,
        ..good.clone()
    });
    assert_eq!(
        unsigned(Call {
            key: Some("development-key-0123456789abcdef-012345678X"),
            ..good.clone()
        }),
        no_key
    );
    assert_eq!(
        unsigned(Call {
            key: Some(""),
            ..good.clone()
        }),
        no_key
    );
    // The key alone is not enough: the request names who it acts for.
    unsigned(Call {
        principal: None,
        ..good.clone()
    });
    unsigned(Call {
        principal: Some("ada"),
        ..good.clone()
    });
    unsigned(Call {
        principal: Some("prn_0000000000000000000000zzzz"),
        ..good.clone()
    });

    // Without the key, every address answers the same: one that exists, one
    // that does not, a method that it does not have, a body that is too large.
    let tenant = format!("/v0/tenants/{}", prepared.tenant);
    for (method, target) in [
        ("GET", tenant.as_str()),
        ("GET", "/v0/nothing"),
        ("DELETE", "/v0/me"),
        ("GET", "/"),
    ] {
        assert_eq!(
            unsigned(Call {
                key: None,
                method,
                target,
                ..good.clone()
            }),
            no_key,
            "{method} {target}"
        );
    }
    let huge = Call {
        key: None,
        method: "POST",
        body: vec![b' '; MAX_BODY_BYTES + 1],
        ..good.clone()
    };
    unsigned(huge);
}

#[test]
fn the_studio_answers_on_its_own_hostnames_only() {
    let prepared = prepared();
    let good = Call::new(&prepared.owner, "GET", "/v0/me", None);
    for host in [
        prepared.parcel.host.as_str(),
        "evil.example",
        "studio.localhost.evil.example",
        "",
        "localhost",
    ] {
        let reply = prepared.studio.send(&Call {
            host,
            ..good.clone()
        });
        assert_eq!(
            (reply.status, reply.problem()),
            (404, "not-found"),
            "{host}"
        );
        // Even a request that would not sign in is told only this.
        let reply = prepared.studio.send(&Call {
            host,
            key: None,
            ..good.clone()
        });
        assert_eq!(reply.status, 404, "{host}");
    }
    assert_eq!(
        prepared
            .studio
            .send(&Call {
                host: "STUDIO.localhost",
                ..good
            })
            .status,
        200
    );
}

#[test]
fn outside_development_nothing_is_answered() {
    let prepared = prepared();
    let studio = Studio {
        config: config("production", &prepared.studio.operator),
        ..prepared.studio
    };
    for (path, methods) in prepared_addresses() {
        for method in methods {
            for principal in [prepared.owner.as_str(), studio.operator.as_str()] {
                let reply = studio.send(&Call::new(principal, method, &path, None));
                assert_eq!(
                    (reply.status, reply.problem()),
                    (503, "sign-in-not-available"),
                    "{method} {path}"
                );
            }
        }
    }
}

/// Addresses for a test that must not depend on a tenant.
fn prepared_addresses() -> Vec<(String, &'static [&'static str])> {
    vec![
        ("/v0/me".into(), &["GET"]),
        ("/v0/principals".into(), &["POST"]),
        ("/v0/tenants".into(), &["POST"]),
        (
            "/v0/tenants/ten_00000000000000000000000001".into(),
            &["GET"],
        ),
        ("/v0/nothing".into(), &["GET"]),
    ]
}

#[test]
fn a_configuration_that_cannot_be_used_answers_nothing_and_tells_the_log() {
    let error = ApiConfig::from_values(ConfigValues {
        environment: Some("development"),
        studio_hosts: Some(HOST),
        development_key: Some("short"),
        ..ConfigValues::default()
    })
    .unwrap_err();
    assert_eq!(error, ConfigError::DevelopmentKey);
    let response = misconfigured(&error);
    assert_eq!(response.status, 503);
    let body = String::from_utf8(response.body.clone()).unwrap();
    assert!(
        body.contains("urn:teigdeig:problem:misconfigured"),
        "{body}"
    );
    assert!(!body.contains("TEIGDEIG_"), "{body}");
    assert!(response.log.unwrap().contains("TEIGDEIG_DEVELOPMENT_KEY"));
}

#[test]
fn the_operator_runs_the_platform_and_is_no_member_of_a_tenant() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let operator = studio.operator.as_str();
    assert_eq!(studio.get(operator, "/v0/me").json["operator"], json!(true));

    // What is the operator's is nobody else's, whatever the role.
    let owner = prepared.owner.as_str();
    for (target, body) in [
        ("/v0/principals", json!({ "display_name": "Eve" })),
        (
            "/v0/tenants",
            json!({ "slug": "east", "name": "East", "owner": owner }),
        ),
    ] {
        let reply = studio.post(owner, target, &body);
        assert_eq!(
            (reply.status, reply.problem()),
            (403, "operator-required"),
            "{target}"
        );
    }
    let binding = json!({ "tenant": prepared.tenant, "site": prepared.site });
    let reply = studio.put(owner, "/v0/hostnames/more.north.example", &binding);
    assert_eq!((reply.status, reply.problem()), (403, "operator-required"));
    assert_eq!(
        studio
            .stage
            .get("more.north.example", "/content/v0/index.json"),
        None
    );

    // And what is a tenant's is not the operator's.
    for (path, methods) in prepared
        .addresses()
        .into_iter()
        .filter(|(path, _)| path.contains("/tenants/"))
    {
        for method in methods {
            let reply = studio.send(&Call::new(operator, method, &path, None));
            assert_eq!(
                (reply.status, reply.problem()),
                (404, "not-found"),
                "{method} {path}"
            );
        }
    }
}

// --------------------------------------------------------------- isolation

#[test]
fn a_tenant_of_another_is_exactly_as_absent_as_one_that_does_not_exist() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let stranger = studio.stage.parcel("south").owner.to_string();
    let operations = prepared.operations();
    let before = (
        studio.stage.world.tenant_data.dump().unwrap(),
        studio.stage.world.bucket.snapshot(),
    );

    for (operation, _) in operations {
        let theirs = studio.send(&operation.call(&stranger));
        assert_eq!(
            (theirs.status, theirs.problem()),
            (404, "not-found"),
            "{}",
            operation.target
        );
        // The same request for a tenant that nobody has: the same answer, byte for byte.
        let nowhere = operation
            .target
            .replace(&prepared.tenant, "ten_0000000000000000000000zzzz");
        let absent = studio.send(&Call {
            target: &nowhere,
            ..operation.call(&stranger)
        });
        assert_eq!(absent.response, theirs.response, "{}", operation.target);
        // And the body of the request made no difference.
        let broken = studio.send(&Call {
            body: b"{".to_vec(),
            ..operation.call(&stranger)
        });
        assert_eq!(broken.status, 404, "{}", operation.target);
        assert!(
            !theirs.read_body && !absent.read_body && !broken.read_body,
            "{}",
            operation.target
        );
    }
    let after = (
        studio.stage.world.tenant_data.dump().unwrap(),
        studio.stage.world.bucket.snapshot(),
    );
    assert_eq!(before, after);
}

#[test]
fn the_things_of_another_tenant_are_not_found_under_ones_own() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let south = studio.stage.parcel("south");
    let me = south.owner.to_string();
    let mine = south.tenant.id.to_string();
    let stuck = prepared.stuck();
    let operations = prepared.operations_with(stuck.clone());
    let things = [
        &prepared.site,
        &prepared.entry,
        &prepared.publication,
        &stuck,
    ];
    let rows_of_theirs = || {
        let world = &studio.stage.world;
        let mut rows = world.registry.dump().unwrap();
        rows.extend(world.tenant_data.dump().unwrap());
        rows.retain(|row| row.contains(&prepared.tenant));
        rows
    };
    let before = rows_of_theirs();

    let mut tried = 0;
    for (operation, _) in &operations {
        // Their identifiers, under my tenant.
        let crossed = operation.target.replace(&prepared.tenant, &mine);
        let reply = studio.send(&Call {
            target: &crossed,
            ..operation.call(&me)
        });
        tried += 1;
        let context = format!("{} {crossed}: {}", operation.method, reply.json);
        if things.iter().any(|thing| crossed.contains(thing.as_str())) {
            assert_eq!(
                (reply.status, reply.problem()),
                (404, "not-found"),
                "{context}"
            );
        } else {
            // Such an address names nothing but the tenant, so it has no
            // identifier to cross: with my own it is a request about what
            // is mine. It is sent all the same, so that no operation is
            // left out, and is told apart by its answer: it is done, and
            // names nothing of theirs.
            assert!(matches!(reply.status, 200 | 201), "{context}");
            let answer = reply.json.to_string();
            for theirs in things
                .into_iter()
                .chain([&prepared.tenant, &prepared.owner])
            {
                assert!(!answer.contains(theirs.as_str()), "{context}");
            }
        }
    }
    assert_eq!(tried, operations.len());
    assert_eq!(rows_of_theirs(), before);
}

// --------------------------------------------------------------- roles

#[test]
fn every_operation_asks_for_exactly_its_permission() {
    for role in Role::ALL {
        let prepared = prepared();
        let member = prepared.member(role);
        let operations = prepared.operations();
        assert_eq!(operations.len(), 13);
        for (operation, permission) in operations {
            let reply = prepared.studio.send(&operation.call(&member));
            let context = format!(
                "{role}: {} {}: {}",
                operation.method, operation.target, reply.json
            );
            if role.allows(permission) {
                assert!(matches!(reply.status, 200 | 201), "{context}");
            } else {
                assert_eq!(
                    (reply.status, reply.problem()),
                    (403, "forbidden"),
                    "{context}"
                );
                assert_eq!(
                    reply.json["permission"],
                    json!(permission.name()),
                    "{context}"
                );
                assert!(!reply.read_body, "{context}");
            }
        }
    }
}

/// A request, spoiled in every way that the studio looks at after it knows
/// who may use the address.
fn spoiled<'a>(good: &Call<'a>, with_query: &'a str) -> Vec<(&'static str, Call<'a>)> {
    vec![
        ("as it should be", good.clone()),
        (
            "not JSON",
            Call {
                content_type: Some(JSON),
                body: b"{".to_vec(),
                ..good.clone()
            },
        ),
        (
            "not an object",
            Call {
                content_type: Some(JSON),
                body: b"[]".to_vec(),
                ..good.clone()
            },
        ),
        (
            "members that the address does not take",
            Call {
                content_type: Some(JSON),
                body: br#"{"colour":"red"}"#.to_vec(),
                ..good.clone()
            },
        ),
        (
            "no media type",
            Call {
                content_type: None,
                body: b"{}".to_vec(),
                ..good.clone()
            },
        ),
        (
            "another media type",
            Call {
                content_type: Some("text/plain"),
                body: b"{}".to_vec(),
                ..good.clone()
            },
        ),
        (
            "no length",
            Call {
                content_type: Some(JSON),
                body: b"{}".to_vec(),
                length: Length::Missing,
                ..good.clone()
            },
        ),
        (
            "a length that is no number",
            Call {
                content_type: Some(JSON),
                body: b"{}".to_vec(),
                length: Length::Declared("many"),
                ..good.clone()
            },
        ),
        (
            "too large",
            Call {
                content_type: Some(JSON),
                body: vec![b' '; MAX_BODY_BYTES + 1],
                ..good.clone()
            },
        ),
        (
            "a query",
            Call {
                target: with_query,
                ..good.clone()
            },
        ),
        (
            "no key",
            Call {
                idempotency_key: None,
                ..good.clone()
            },
        ),
        (
            "a key that is none",
            Call {
                idempotency_key: Some("has space"),
                ..good.clone()
            },
        ),
    ]
}

/// The order of the checks, where it protects something: who may not use an
/// address is told so and nothing else, whatever the request is like. They
/// cannot use the studio to learn whether a body would have been accepted,
/// and they cannot make it read one.
#[test]
fn who_may_not_use_an_address_is_told_so_before_anything_of_the_request_is_read() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let mut checked = 0;

    // A member whose role does not include the permission of the address.
    for role in Role::ALL {
        let member = prepared.member(role);
        for (operation, permission) in prepared.operations_without_preparing() {
            if role.allows(permission) {
                continue;
            }
            let with_query = format!("{}?x=1", operation.target);
            let good = operation.call(&member);
            let expected = studio.send(&good);
            assert_eq!(
                (expected.status, expected.problem()),
                (403, "forbidden"),
                "{role}: {}",
                operation.target
            );
            for (how, call) in spoiled(&good, &with_query) {
                let reply = studio.send(&call);
                let context = format!("{role}: {} {}, {how}", operation.method, operation.target);
                assert_eq!(reply.response, expected.response, "{context}");
                assert!(!reply.read_body, "{context}: the body was read");
                checked += 1;
            }
        }
    }

    // Somebody who is not the operator, at the operator's addresses — also
    // with a hostname that is none.
    let outsiders = [prepared.owner.clone(), prepared.member(Role::Viewer)];
    for outsider in &outsiders {
        for (method, target) in [
            ("POST", "/v0/principals"),
            ("POST", "/v0/tenants"),
            ("PUT", "/v0/hostnames/more.north.example"),
            ("PUT", "/v0/hostnames/NOT..a..hostname"),
        ] {
            let with_query = format!("{target}?x=1");
            let body = json!({ "display_name": "Eve" });
            let good = Call::new(outsider, method, target, Some(&body));
            let expected = studio.send(&good);
            assert_eq!(
                (expected.status, expected.problem()),
                (403, "operator-required"),
                "{target}"
            );
            for (how, call) in spoiled(&good, &with_query) {
                let reply = studio.send(&call);
                assert_eq!(reply.response, expected.response, "{target}, {how}");
                assert!(!reply.read_body, "{target}, {how}: the body was read");
                checked += 1;
            }
        }
    }
    // Twelve ways for every refused pair of a role and an address.
    assert!(checked >= 200, "{checked}");
}

/// What a member is shown as their permissions is what the addresses
/// answer: an address whose permission is listed does not answer 403, and
/// one whose permission is not listed does.
#[test]
fn the_permissions_that_a_member_is_shown_are_the_ones_that_the_addresses_use() {
    for suspended in [false, true] {
        for role in Role::ALL {
            let prepared = prepared();
            let member = prepared.member(role);
            let operations = prepared.operations();
            if suspended {
                prepared
                    .studio
                    .stage
                    .world
                    .registry
                    .raw("UPDATE tenants SET state = 'suspended'")
                    .unwrap();
            }
            let overview = prepared
                .studio
                .get(&member, &format!("/v0/tenants/{}", prepared.tenant));
            if overview.status != 200 {
                assert_eq!(overview.status, 403);
                continue;
            }
            assert_eq!(overview.json["role"], json!(role.name()));
            let shown: Vec<String> = overview.json["permissions"]
                .as_array()
                .unwrap()
                .iter()
                .map(text)
                .collect();
            for (operation, permission) in operations {
                let reply = prepared.studio.send(&operation.call(&member));
                let context = format!(
                    "{role}, suspended: {suspended}: {} {}: {}",
                    operation.method, operation.target, reply.json
                );
                if shown.iter().any(|name| name == permission.name()) {
                    assert!(matches!(reply.status, 200 | 201), "{context}");
                } else {
                    assert_eq!(reply.status, 403, "{context}");
                }
            }
        }
    }
}

#[test]
fn a_suspended_tenant_can_be_read_and_cannot_be_changed() {
    let prepared = prepared();
    let operations = prepared.operations();
    prepared
        .studio
        .stage
        .world
        .registry
        .raw("UPDATE tenants SET state = 'suspended'")
        .unwrap();
    for (operation, permission) in operations {
        let reply = prepared.studio.send(&operation.call(&prepared.owner));
        if permission.changes_state() {
            assert_eq!(
                (reply.status, reply.problem()),
                (403, "tenant-suspended"),
                "{}",
                operation.target
            );
        } else {
            assert_eq!(reply.status, 200, "{}", operation.target);
        }
    }
    let me = prepared.studio.get(&prepared.owner, "/v0/me");
    assert_eq!(me.json["tenants"][0]["state"], json!("suspended"));
    // An owner is still an owner, and is shown what an owner can do now:
    // nothing that changes anything.
    let overview = prepared
        .studio
        .get(&prepared.owner, &format!("/v0/tenants/{}", prepared.tenant));
    assert_eq!(overview.json["role"], json!("owner"));
    let shown: Vec<String> = overview.json["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .map(text)
        .collect();
    let readable: Vec<&str> = Permission::ALL
        .iter()
        .filter(|permission| !permission.changes_state())
        .map(|permission| permission.name())
        .collect();
    assert_eq!(shown, readable);
    assert!(!shown.is_empty() && shown.len() < Permission::ALL.len());
}

// --------------------------------------------------------------- addresses

#[test]
fn every_address_answers_to_its_methods_and_to_no_other() {
    let prepared = prepared();
    let studio = &prepared.studio;
    for principal in [prepared.owner.as_str(), studio.operator.as_str()] {
        for (path, methods) in prepared.addresses() {
            for method in [
                "GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS", "get",
            ] {
                let reply = studio.send(&Call::new(principal, method, &path, None));
                let context = format!("{method} {path}: {}", reply.json);
                if methods.contains(&method) {
                    // Whatever is wrong with this request, it is not the method.
                    assert_ne!(reply.status, 405, "{context}");
                } else {
                    assert_eq!(
                        (reply.status, reply.problem()),
                        (405, "method-not-allowed"),
                        "{context}"
                    );
                    assert_eq!(
                        reply.response.header("allow"),
                        Some(methods.join(", ").as_str())
                    );
                }
            }
        }
    }
    for path in [
        "/",
        "/v0",
        "/v0/",
        "/v0/nothing",
        "/v0/me/",
        "/content/v0/index.json",
    ] {
        let reply = studio.get(&prepared.owner, path);
        assert_eq!(
            (reply.status, reply.problem()),
            (404, "not-found"),
            "{path}"
        );
    }
}

#[test]
fn every_answer_is_private_and_has_one_shape() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let mut replies = vec![
        studio.get(&prepared.owner, "/v0/me"),
        studio.get(&prepared.owner, "/v0/nothing"),
        studio.send(&Call {
            key: None,
            ..Call::new(&prepared.owner, "GET", "/v0/me", None)
        }),
        studio.send(&Call {
            host: "evil.example",
            ..Call::new(&prepared.owner, "GET", "/v0/me", None)
        }),
        studio.send(&Call::new(&prepared.owner, "DELETE", "/v0/me", None)),
    ];
    for (operation, _) in prepared.operations() {
        replies.push(studio.send(&operation.call(&prepared.owner)));
        replies.push(studio.send(&Call {
            body: b"{".to_vec(),
            ..operation.call(&prepared.owner)
        }));
    }
    assert!(
        replies.iter().any(|reply| reply.status == 200)
            && replies.iter().any(|reply| reply.status >= 400)
    );

    for reply in replies {
        let header = |name: &str| {
            reply
                .response
                .header(name)
                .unwrap_or_else(|| panic!("no {name}"))
        };
        assert_eq!(header("cache-control"), "no-store");
        assert_eq!(header("x-content-type-options"), "nosniff");
        assert_eq!(
            header("content-security-policy"),
            "default-src 'none'; frame-ancestors 'none'"
        );
        assert_eq!(header("referrer-policy"), "no-referrer");
        // Another origin is given no way to read an answer of the studio.
        assert_eq!(reply.response.header("access-control-allow-origin"), None);
        if reply.status < 400 {
            assert_eq!(header("content-type"), "application/json");
        } else {
            assert_eq!(header("content-type"), "application/problem+json");
            assert!(text(&reply.json["type"]).starts_with("urn:teigdeig:problem:"));
            assert_eq!(reply.json["status"], json!(reply.status));
            assert!(
                !text(&reply.json["title"]).is_empty() && !text(&reply.json["detail"]).is_empty()
            );
        }
    }
}

// --------------------------------------------------------------- requests

#[test]
fn a_request_that_cannot_be_read_is_refused_and_says_why() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let entries = format!("/v0/tenants/{}/entries", prepared.tenant);
    let good = json!({ "schema": "article", "slug": "rye", "fields": { "title": "Rye", "body": "Dark." } });
    let call = Call::new(&prepared.owner, "POST", &entries, Some(&good));
    let refused = |call: Call<'_>, status: u16, problem: &str| {
        let reply = studio.send(&call);
        assert_eq!(
            (reply.status, reply.problem()),
            (status, problem),
            "{}",
            reply.json
        );
        reply
    };

    refused(
        Call {
            content_type: None,
            ..call.clone()
        },
        415,
        "unsupported-media-type",
    );
    refused(
        Call {
            content_type: Some("text/plain"),
            ..call.clone()
        },
        415,
        "unsupported-media-type",
    );
    refused(
        Call {
            body: b"{".to_vec(),
            ..call.clone()
        },
        400,
        "invalid-request",
    );
    refused(
        Call {
            body: b"[]".to_vec(),
            ..call.clone()
        },
        400,
        "invalid-request",
    );
    refused(
        Call {
            body: Vec::new(),
            ..call.clone()
        },
        400,
        "invalid-request",
    );
    // Anything that is not one JSON object is one answer, which repeats
    // nothing of what was sent.
    let mut details = Vec::new();
    for body in [
        &b"null"[..],
        b"7",
        b"\"rye\"",
        b"[{\"schema\":\"article\"}]",
        b"{\"schema\":\"article\"} {}",
        b"\xff",
        // A member twice: two readers of the body could disagree about it.
        br#"{"schema":"article","slug":"rye","slug":"wheat","fields":{}}"#,
        br#"{"schema":"article","slug":"rye","fields":{"title":"A","title":"B","body":"x"}}"#,
    ] {
        let reply = refused(
            Call {
                body: body.to_vec(),
                ..call.clone()
            },
            400,
            "invalid-request",
        );
        details.push(text(&reply.json["detail"]));
    }
    details.dedup();
    assert_eq!(details.len(), 1, "{details:?}");

    // A body that is an object is read, and everything that is wrong with
    // its members is said at once, each by its name: a member that is
    // missing, one of the wrong kind, and one that the address does not
    // take, which is refused and not ignored.
    let wrong = refused(
        Call {
            body: br#"{"schema":5,"slug":"Rye Bread","sulg":"x","colour":null}"#.to_vec(),
            ..call.clone()
        },
        422,
        "invalid-input",
    );
    let problems = wrong.json["problems"].as_object().unwrap();
    assert_eq!(
        problems.keys().collect::<Vec<_>>(),
        ["colour", "fields", "schema", "slug", "sulg"]
    );
    assert_eq!(problems["fields"], json!("the member is missing"));
    assert_eq!(problems["schema"], json!("the member must be text"));
    assert_eq!(problems["sulg"], json!("there is no such member"));
    assert_eq!(problems["colour"], json!("there is no such member"));
    refused(
        Call {
            body: b"{}".to_vec(),
            ..call.clone()
        },
        422,
        "invalid-input",
    );
    // A body that says that it is too large is not read…
    let huge = vec![b' '; MAX_BODY_BYTES + 1];
    assert!(
        !refused(
            Call {
                body: huge.clone(),
                ..call.clone()
            },
            413,
            "body-too-large"
        )
        .read_body
    );
    // …one that does not say how large it is is not read either…
    assert!(
        !refused(
            Call {
                length: Length::Missing,
                ..call.clone()
            },
            411,
            "length-required"
        )
        .read_body
    );
    assert!(
        !refused(
            Call {
                length: Length::Declared("many"),
                ..call.clone()
            },
            411,
            "length-required"
        )
        .read_body
    );
    // …and one that lied about it is measured.
    refused(
        Call {
            body: huge,
            length: Length::Declared("10"),
            ..call.clone()
        },
        413,
        "body-too-large",
    );
    // What is not JSON is not read.
    assert!(
        !refused(
            Call {
                content_type: Some("text/plain"),
                ..call.clone()
            },
            415,
            "unsupported-media-type"
        )
        .read_body
    );
    let query = format!("{entries}?limit=1");
    refused(
        Call {
            target: &query,
            ..call.clone()
        },
        400,
        "invalid-request",
    );
    let with_body = Call {
        body: b"{}".to_vec(),
        ..Call::new(&prepared.owner, "GET", &entries, None)
    };
    assert!(!refused(with_body, 400, "invalid-request").read_body);
    let entry = format!("{entries}/{}?revision=first", prepared.entry);
    refused(
        Call::new(&prepared.owner, "GET", &entry, None),
        400,
        "invalid-request",
    );

    // None of them wrote anything; the request as it should be does.
    assert_eq!(studio.send(&call).status, 201);
}

#[test]
fn a_value_that_is_not_acceptable_is_named() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let owner = prepared.owner.as_str();
    let home = format!("/v0/tenants/{}", prepared.tenant);
    let problems = |reply: Reply| -> Vec<String> {
        assert_eq!(
            (reply.status, reply.problem()),
            (422, "invalid-input"),
            "{}",
            reply.json
        );
        reply.json["problems"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    };

    let entries = format!("{home}/entries");
    let fields = json!({ "title": "", "body": 5, "colour": "red" });
    assert_eq!(
        problems(studio.post(
            owner,
            &entries,
            &json!({ "schema": "article", "slug": "rye", "fields": fields })
        )),
        ["fields.body", "fields.colour", "fields.title"]
    );
    let fields = json!({ "title": "Rye", "body": "Dark." });
    assert_eq!(
        problems(studio.post(
            owner,
            &entries,
            &json!({ "schema": "article", "slug": "Rye Bread", "fields": fields })
        )),
        ["slug"]
    );
    assert_eq!(
        problems(studio.post(
            owner,
            &entries,
            &json!({ "schema": "poem", "slug": "rye", "fields": fields })
        )),
        ["schema"]
    );
    // A revision that the entry never had is a wrong value; one that it
    // had and that is not the newest any more is a conflict.
    let revisions = format!("{entries}/{}/revisions", prepared.entry);
    for never in [json!(0), json!(2), json!(-1), json!(1.5), json!("1")] {
        assert_eq!(
            problems(studio.post(
                owner,
                &revisions,
                &json!({ "based_on": never, "fields": fields })
            )),
            ["based_on"],
            "{never}"
        );
    }
    assert_eq!(
        problems(studio.post(
            owner,
            &revisions,
            &json!({ "based_on": 9, "fields": { "title": "" } })
        )),
        ["based_on", "fields.body", "fields.title"]
    );
    let ready = format!("{entries}/{}/ready", prepared.entry);
    assert_eq!(
        problems(studio.put(owner, &ready, &json!({ "revision": 7 }))),
        ["revision"]
    );
    assert_eq!(
        problems(studio.put(owner, &ready, &json!({}))),
        ["revision"]
    );
    assert_eq!(
        problems(studio.put(owner, &ready, &json!({ "revision": "1" }))),
        ["revision"]
    );
    let member = format!("{home}/members/{owner}");
    assert_eq!(
        problems(studio.put(owner, &member, &json!({ "role": "janitor" }))),
        ["role"]
    );

    let publications = format!("{home}/sites/{}/publications", prepared.site);
    assert_eq!(
        problems(studio.publish(owner, &publications, "k1", &json!({ "kind": "delete" }))),
        ["kind"]
    );
    assert_eq!(
        problems(studio.publish(owner, &publications, "k2", &json!({ "kind": "reactivate" }))),
        ["release"]
    );
    assert_eq!(
        problems(studio.publish(
            owner,
            &publications,
            "k3",
            &json!({ "kind": "reactivate", "release": "rel_x" })
        )),
        ["release"]
    );
    assert_eq!(
        problems(studio.publish(
            owner,
            &publications,
            "k4",
            &json!({ "kind": "publish", "release": "rel_00000000000000000000000001" })
        )),
        ["release"]
    );

    let operator = studio.operator.as_str();
    assert_eq!(
        problems(studio.post(
            operator,
            "/v0/tenants",
            &json!({ "slug": "south", "name": " ", "owner": owner })
        )),
        ["name"]
    );
    assert_eq!(
        problems(studio.post(
            operator,
            "/v0/tenants",
            &json!({ "slug": "south", "name": "South", "owner": "me" })
        )),
        ["owner"]
    );
    let binding = json!({ "tenant": prepared.tenant, "site": prepared.site });
    assert_eq!(
        problems(studio.put(
            operator,
            "/v0/hostnames/north.sites.teigdeig.example",
            &binding
        )),
        ["hostname"]
    );
    assert_eq!(
        problems(studio.put(operator, "/v0/hostnames/studio.localhost", &binding)),
        ["hostname"]
    );
    // A site that the tenant does not have is a wrong value, and is named.
    let nowhere = json!({ "tenant": prepared.tenant, "site": "sit_00000000000000000000000009" });
    assert_eq!(
        problems(studio.put(operator, "/v0/hostnames/new.north.example", &nowhere)),
        ["site"]
    );

    // The hostname of an address is a value too. What is no hostname is
    // refused as that, together with what is wrong with the body…
    for written in [
        "not_a_host",
        "a..b",
        "-a.example",
        "localhost",
        "a.example.",
    ] {
        let reply = studio.put(
            operator,
            &format!("/v0/hostnames/{written}"),
            &json!({ "tenant": "x" }),
        );
        assert_eq!(problems(reply), ["hostname", "site", "tenant"], "{written}");
    }
    // …and a hostname has one spelling, which the refusal names: an
    // address that is written in another way is not another binding.
    let reply = studio.put(operator, "/v0/hostnames/Shop.North.EXAMPLE", &binding);
    assert_eq!(
        reply.json["problems"]["hostname"],
        json!("the hostname of the address must be written as shop.north.example")
    );
    assert_eq!(problems(reply), ["hostname"]);
    assert_eq!(
        studio
            .put(operator, "/v0/hostnames/shop.north.example", &binding)
            .status,
        200
    );
}

#[test]
fn a_publication_needs_a_key() {
    let prepared = prepared();
    let publications = format!(
        "/v0/tenants/{}/sites/{}/publications",
        prepared.tenant, prepared.site
    );
    let body = json!({ "kind": "publish" });
    let call = Call::new(&prepared.owner, "POST", &publications, Some(&body));
    let long = "x".repeat(65);
    for key in [None, Some(""), Some("has space"), Some(long.as_str())] {
        let reply = prepared.studio.send(&Call {
            idempotency_key: key,
            ..call.clone()
        });
        assert_eq!(
            (reply.status, reply.problem()),
            (400, "invalid-request"),
            "{key:?}"
        );
        assert!(text(&reply.json["detail"]).contains("Idempotency-Key"));
    }
    let history = prepared.studio.get(&prepared.owner, &publications);
    assert_eq!(history.json["publications"].as_array().unwrap().len(), 1);
}

// --------------------------------------------------------------- conflicts

#[test]
fn a_conflict_says_what_is_in_the_way() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let owner = prepared.owner.as_str();
    let operator = studio.operator.as_str();
    let home = format!("/v0/tenants/{}", prepared.tenant);
    let conflict = |reply: Reply, name: &str| {
        assert_eq!(
            (reply.status, reply.problem()),
            (409, name),
            "{}",
            reply.json
        );
        reply
    };
    let fields = json!({ "title": "Rye", "body": "Dark." });

    let entries = format!("{home}/entries");
    conflict(
        studio.post(
            owner,
            &entries,
            &json!({ "schema": "article", "slug": "bread", "fields": fields }),
        ),
        "entry-slug-taken",
    );

    // Two people start from the same revision; the second is told where the entry is now.
    let revisions = format!("{entries}/{}/revisions", prepared.entry);
    assert_eq!(
        studio
            .post(
                owner,
                &revisions,
                &json!({ "based_on": 1, "fields": fields })
            )
            .status,
        201
    );
    let moved = conflict(
        studio.post(
            owner,
            &revisions,
            &json!({ "based_on": 1, "fields": fields }),
        ),
        "revision-moved",
    );
    assert_eq!(moved.json["head_revision"], json!(2));

    conflict(
        studio.put(
            owner,
            &format!("{home}/members/{owner}"),
            &json!({ "role": "viewer" }),
        ),
        "last-owner",
    );
    // The operator is told which tenant has the slug: a request whose
    // answer was lost can be told from a slug that somebody else took.
    let taken = conflict(
        studio.post(
            operator,
            "/v0/tenants",
            &json!({ "slug": "north", "name": "Another north", "owner": owner }),
        ),
        "tenant-slug-taken",
    );
    assert_eq!(taken.json["tenant"], json!(prepared.tenant));
    let south = studio.stage.parcel("south");
    conflict(
        studio.put(
            operator,
            &format!("/v0/hostnames/{}", prepared.parcel.host),
            &json!({ "tenant": south.tenant.id, "site": south.site.id }),
        ),
        "hostname-taken",
    );

    let publications = format!("{home}/sites/{}/publications", prepared.site);
    let first = studio
        .get(owner, &format!("{home}/sites/{}/releases", prepared.site))
        .json["releases"][0]["id"]
        .clone();
    conflict(
        studio.publish(
            owner,
            &publications,
            "first",
            &json!({ "kind": "reactivate", "release": first }),
        ),
        "idempotency-key-reused",
    );

    // A publication that stopped is in the way of the next, and is named.
    studio
        .stage
        .world
        .faults
        .arm_named("bucket.create", FaultMode::Before);
    let stopped = studio.publish(owner, &publications, "stuck", &json!({ "kind": "publish" }));
    assert!(studio.stage.world.faults.disarm());
    assert_eq!((stopped.status, stopped.problem()), (503, "unavailable"));
    let blocked = conflict(
        studio.publish(owner, &publications, "next", &json!({ "kind": "publish" })),
        "publication-in-progress",
    );
    let stuck = text(&blocked.json["publication"]);
    let abandon = |publication: &str| {
        studio.send(&Call::new(
            owner,
            "POST",
            &format!("{home}/publications/{publication}/abandon"),
            None,
        ))
    };
    let abandoned = abandon(&stuck);
    assert_eq!(abandoned.status, 200, "{}", abandoned.json);
    assert_eq!(abandoned.json["failure"]["code"], json!("abandoned"));
    // Giving up again is the same answer: it is over, as was asked.
    assert_eq!(abandon(&stuck).json, abandoned.json);
    let next = studio.publish(owner, &publications, "next", &json!({ "kind": "publish" }));
    assert_eq!(next.json["state"], json!("published"));

    // What is published cannot be given up, and the answer says so: a
    // success would be read as "this is not public".
    conflict(abandon(&text(&next.json["id"])), "publication-published");
    conflict(abandon(&prepared.publication), "publication-published");

    // Neither can a publication whose pointer may be written already.
    studio
        .stage
        .world
        .faults
        .arm_named("bucket.replace", FaultMode::After);
    let lost = studio.publish(owner, &publications, "lost", &json!({ "kind": "publish" }));
    assert!(studio.stage.world.faults.disarm());
    assert_eq!((lost.status, lost.problem()), (503, "unavailable"));
    let history = studio.get(owner, &publications);
    assert_eq!(
        history.json["publications"][0]["state"],
        json!("activating")
    );
    let activating = text(&history.json["publications"][0]["id"]);
    conflict(abandon(&activating), "activation-started");
    // Its request, made again, finishes it — and finds it, so it is not new.
    let finished = studio.publish(owner, &publications, "lost", &json!({ "kind": "publish" }));
    assert_eq!(finished.status, 200, "{}", finished.json);
    assert_eq!(finished.json["id"], json!(activating));
    assert_eq!(finished.json["state"], json!("published"));
}

// --------------------------------------------------------------- publications

/// The status of the answer says how a publication ended, for a client that
/// reads nothing else. Only "published" is a success.
#[test]
fn a_request_for_a_publication_is_answered_with_how_it_ended() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let owner = prepared.owner.as_str();
    let home = format!("/v0/tenants/{}", prepared.tenant);
    let publications = format!("{home}/sites/{}/publications", prepared.site);
    let publish = json!({ "kind": "publish" });
    let failed = |reply: &Reply, status: u16, code: &str| {
        assert_eq!(
            (reply.status, reply.problem()),
            (status, "publication-failed"),
            "{}",
            reply.json
        );
        let publication = &reply.json["publication"];
        assert_eq!(publication["state"], json!("failed"));
        assert_eq!(publication["finished"], json!(true));
        assert_eq!(publication["failure"]["code"], json!(code));
        assert_eq!(reply.response.header("retry-after"), None);
        assert_eq!(reply.response.header("location"), None);
        // The publication can be read at its address, as it is.
        let read = studio.get(
            owner,
            &format!("{home}/publications/{}", text(&publication["id"])),
        );
        assert_eq!(read.status, 200);
        assert_eq!(&read.json, publication);
    };

    // Given up: nobody has to mend anything, and nobody is to try again
    // with the same key.
    let stuck = prepared.stuck();
    let abandoned = studio.send(&Call::new(
        owner,
        "POST",
        &format!("{home}/publications/{stuck}/abandon"),
        None,
    ));
    assert_eq!(abandoned.status, 200);
    let again = studio.publish(owner, &publications, "stuck", &publish);
    failed(&again, 409, "abandoned");
    assert_eq!(again.response.log, None);

    // The content: its authors can mend it.
    studio
        .stage
        .world
        .tenant_data
        .raw(r#"UPDATE revisions SET fields = '{"title":5}'"#)
        .unwrap();
    let invalid = studio.publish(owner, &publications, "invalid", &publish);
    failed(&invalid, 422, "invalid-content");
    assert_eq!(invalid.response.log, None);
    // The same request again is the same answer, and makes nothing.
    let repeated = studio.publish(owner, &publications, "invalid", &publish);
    assert_eq!(repeated.response, invalid.response);
    studio
        .stage
        .world
        .tenant_data
        .raw(r#"UPDATE revisions SET fields = '{"body":"Flour.","title":"Bread"}'"#)
        .unwrap();

    // What is stored: the operator has to look, and is told in the log.
    let release = text(
        &studio
            .get(owner, &format!("{home}/sites/{}/releases", prepared.site))
            .json["releases"][0]["id"],
    );
    let manifest = studio
        .stage
        .world
        .bucket
        .snapshot()
        .into_keys()
        .find(|key| key.contains(&release) && key.ends_with("manifest.json"))
        .unwrap();
    let intact = studio.stage.world.bucket.peek(&manifest).unwrap();
    studio.stage.world.bucket.tamper(&manifest, None);
    let damaged = studio.publish(
        owner,
        &publications,
        "damaged",
        &json!({ "kind": "reactivate", "release": release }),
    );
    failed(&damaged, 500, "integrity-mismatch");
    let log = damaged.response.log.clone().unwrap();
    assert!(log.contains("integrity-mismatch"), "{log}");
    studio.stage.world.bucket.tamper(&manifest, Some(intact));

    // None of them changed what the public sees.
    assert_eq!(
        studio.stage.title(&prepared.parcel, "bread").as_deref(),
        Some("Bread")
    );
    // And a publication that is published is a success: new, then found.
    let made = studio.publish(owner, &publications, "fine", &publish);
    assert_eq!(made.status, 201, "{}", made.json);
    assert_eq!(
        made.response.header("location"),
        Some(format!("{home}/publications/{}", text(&made.json["id"])).as_str())
    );
    let found = studio.publish(owner, &publications, "fine", &publish);
    assert_eq!((found.status, &found.json), (200, &made.json));
}

/// Two requests work on one publication, and the one that comes back last
/// finds the release damaged after the other made it public. It must not
/// say "failed": the release is what the site serves.
#[test]
fn a_publication_that_is_public_is_never_answered_as_failed() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let stage = &studio.stage;
    let owner = prepared.owner.clone();
    let publications = format!(
        "/v0/tenants/{}/sites/{}/publications",
        prepared.tenant, prepared.site
    );
    let session = stage.owner(&prepared.parcel);
    stage.ready_article(&session, "cake", "Cake");

    // The request stops after its objects are written.
    stage
        .world
        .faults
        .arm_named("bucket.get", FaultMode::Before);
    let stopped = studio.publish(
        &owner,
        &publications,
        "second",
        &json!({ "kind": "publish" }),
    );
    assert!(stage.world.faults.disarm());
    assert_eq!(stopped.status, 503);
    let open = run(publishing::publications(
        &*stage.world,
        &session,
        prepared.parcel.site.id,
    ))
    .unwrap()
    .items
    .remove(0);
    let manifest = keys::manifest(
        prepared.parcel.tenant.id,
        prepared.parcel.site.id,
        open.release,
    );

    let (other, parcel, key) = (stage.clone(), prepared.parcel.clone(), manifest.clone());
    stage
        .world
        .bucket
        .before_next(Held::Get, &manifest, move || {
            let session = other.owner(&parcel);
            other
                .world
                .faults
                .arm_named("bucket.replace", FaultMode::After);
            assert!(other.try_publish(&session, &parcel, "second").is_err());
            assert!(other.world.faults.disarm());
            other.world.bucket.tamper(&key, Some(b"{}".to_vec()));
        });
    let late = studio.publish(
        &owner,
        &publications,
        "second",
        &json!({ "kind": "publish" }),
    );
    assert_eq!(late.status, 200, "{}", late.json);
    assert_eq!(late.json["state"], json!("published"));
    assert_eq!(late.json["failure"], Value::Null);
}

// --------------------------------------------------------------- lists

/// Every list in an answer that can grow with what is stored has a member
/// beside it that says whether it is complete.
fn lists_say_whether_they_are_complete(value: &Value, at: &str, found: &mut Vec<String>) {
    // Lists that are a fixed part of the product, and not of what is stored.
    const FIXED: [&str; 3] = ["permissions", "schemas", "fields"];
    match value {
        Value::Object(members) => {
            for (name, member) in members {
                let place = format!("{at}.{name}");
                if member.is_array() && !FIXED.contains(&name.as_str()) {
                    let complete = members.get(&format!("{name}_complete"));
                    assert!(
                        complete.is_some_and(Value::is_boolean),
                        "{place} does not say whether it is complete"
                    );
                    found.push(name.clone());
                }
                lists_say_whether_they_are_complete(member, &place, found);
            }
        }
        Value::Array(items) => {
            for item in items {
                lists_say_whether_they_are_complete(item, at, found);
            }
        }
        _ => {}
    }
}

#[test]
fn a_list_never_passes_for_more_than_it_is() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let owner = prepared.owner.as_str();
    let home = format!("/v0/tenants/{}", prepared.tenant);

    let mut found = Vec::new();
    let mut targets = vec!["/v0/me".to_owned(), "/v0/schemas".to_owned()];
    targets.extend(
        prepared
            .addresses()
            .into_iter()
            .filter(|(path, methods)| path.contains("/tenants/") && methods.contains(&"GET"))
            .map(|(path, _)| path),
    );
    for target in &targets {
        let reply = studio.get(owner, target);
        assert_eq!(reply.status, 200, "{target}");
        lists_say_whether_they_are_complete(&reply.json, target, &mut found);
    }
    found.sort();
    found.dedup();
    assert_eq!(
        found,
        [
            "entries",
            "hostnames",
            "members",
            "publications",
            "releases",
            "sites",
            "tenants"
        ]
    );

    // A list that is cut says so, and holds the newest.
    let entries = format!("{home}/entries");
    let all = studio.get(owner, &entries);
    assert_eq!(all.json["entries_complete"], json!(true));
    let session = studio.stage.owner(&prepared.parcel);
    for number in 0..MAX_LISTED {
        studio
            .stage
            .article(&session, &format!("entry-{number}"), "An entry");
    }
    let cut = studio.get(owner, &entries);
    assert_eq!(cut.json["entries"].as_array().unwrap().len(), MAX_LISTED);
    assert_eq!(cut.json["entries_complete"], json!(false));
    assert_eq!(
        cut.json["entries"][0]["slug"],
        json!(format!("entry-{}", MAX_LISTED - 1))
    );
}

// --------------------------------------------------------------- failures

#[test]
fn a_store_that_fails_is_not_described_to_the_caller() {
    let prepared = prepared();
    let studio = &prepared.studio;
    let home = format!("/v0/tenants/{}", prepared.tenant);

    studio
        .stage
        .world
        .faults
        .arm_named("SITES", FaultMode::Before);
    let reply = studio.get(&prepared.owner, &home);
    assert!(studio.stage.world.faults.disarm());
    assert_eq!((reply.status, reply.problem()), (503, "unavailable"));
    assert_eq!(reply.response.header("retry-after"), Some("5"));
    let log = reply.response.log.clone().unwrap();
    assert!(log.contains("SITES"), "{log}");
    assert!(
        !String::from_utf8(reply.response.body)
            .unwrap()
            .contains("SITES")
    );

    // Stored data that this software did not write: nobody is asked to try again.
    let pointer = keys::pointer(prepared.parcel.tenant.id, prepared.parcel.site.id);
    studio
        .stage
        .world
        .bucket
        .tamper(&pointer, Some(b"not a pointer".to_vec()));
    let reply = studio.get(&prepared.owner, &home);
    assert_eq!((reply.status, reply.problem()), (500, "internal"));
    assert_eq!(reply.response.header("retry-after"), None);
    assert!(reply.response.log.clone().unwrap().contains("pointer"));
    assert!(
        !String::from_utf8(reply.response.body)
            .unwrap()
            .contains("pointer")
    );
}
