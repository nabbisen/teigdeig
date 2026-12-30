//! One function for each route.
//!
//! A handler reads what the client sent, calls one use case and writes the
//! answer. It decides nothing about access. Before anything of a request is
//! read, the caller must be allowed to use the route at all: the operator
//! for an operator's route, a member with the permission of the route for a
//! tenant's. The use case then asks for its permission itself, and that is
//! what protects the data.

use serde_json::Value;
use teigdeig_app::error::AppError;
use teigdeig_app::ports::Ports;
use teigdeig_app::publishing::{PublicationRequest, RequestedPublication};
use teigdeig_app::registry::HostRecord;
use teigdeig_app::{authoring, control, publishing};
use teigdeig_core::authz::{OperatorAccess, Role};
use teigdeig_core::hostname::Hostname;
use teigdeig_core::id::{ReleaseId, TenantId};
use teigdeig_core::publication::{IdempotencyKey, PublicationKind, PublicationState};

use crate::body::{self, Members};
use crate::config::ApiConfig;
use crate::http::ApiRequest;
use crate::http::ApiResponse;
use crate::problem::Problem;
use crate::route::{Method, Route};
use crate::sign_in::Caller;
use crate::view;

#[cfg(test)]
mod tests;

type Answer = Result<ApiResponse, Problem>;

fn ok(value: &Value) -> Answer {
    Ok(ApiResponse::json(200, value))
}

fn created(value: &Value, location: Option<String>) -> Answer {
    let response = ApiResponse::json(201, value);
    Ok(match location {
        Some(location) => response.with_header("location", location),
        None => response,
    })
}

fn operator(caller: &Caller) -> Result<&OperatorAccess, Problem> {
    caller
        .operator
        .as_ref()
        .ok_or_else(Problem::operator_required)
}

/// The key of a request that makes a publication.
fn idempotency_key(request: &ApiRequest<'_>) -> Result<IdempotencyKey, Problem> {
    request
        .idempotency_key
        .and_then(|text| IdempotencyKey::parse(text).ok())
        .ok_or_else(|| {
            Problem::invalid_request(
                "The header Idempotency-Key is required: 1 to 64 letters, digits, hyphens or \
                 underscores, new for every new request.",
            )
        })
}

/// The hostname of an address, which must be written in its one spelling.
/// What is wrong with it is noted beside what is wrong with the body.
fn hostname_of(written: &str, sent: &mut Members) -> Option<Hostname> {
    match Hostname::parse(written) {
        Ok(hostname) if hostname.as_str() == written => Some(hostname),
        Ok(hostname) => {
            sent.refuse(
                "hostname",
                format!("the hostname of the address must be written as {hostname}"),
            );
            None
        }
        Err(error) => {
            sent.refuse("hostname", error.to_string());
            None
        }
    }
}

/// What a body asks to be published.
fn what_to_publish(sent: &mut Members) -> Option<PublicationRequest> {
    let kind = sent.one_of("kind", "publish, reactivate", PublicationKind::parse);
    let release = sent.spelled_if_there::<ReleaseId>("release");
    match (kind?, release?) {
        (PublicationKind::Publish, None) => Some(PublicationRequest::Publish),
        (PublicationKind::Reactivate, Some(release)) => {
            Some(PublicationRequest::Reactivate(release))
        }
        (PublicationKind::Publish, Some(_)) => {
            sent.refuse(
                "release",
                "a publication of the kind publish names no release",
            );
            None
        }
        (PublicationKind::Reactivate, None) => {
            sent.refuse("release", "the release to serve again is missing");
            None
        }
    }
}

/// The answer to a request that asked for a publication.
///
/// The status alone says how it ended, for a client that reads nothing
/// else: only a publication that is published is a success.
fn requested(tenant: TenantId, requested: &RequestedPublication) -> Answer {
    let publication = &requested.publication;
    let seen = view::publication(publication);
    match (publication.state, &publication.failure) {
        (PublicationState::Published, _) if requested.made => created(
            &seen,
            Some(format!(
                "/v0/tenants/{tenant}/publications/{}",
                publication.id
            )),
        ),
        (PublicationState::Published, _) => ok(&seen),
        (PublicationState::Failed, Some((code, detail))) => Err(Problem::publication_failed(
            *code,
            detail,
            publication.id,
            seen,
        )),
        (PublicationState::Failed, None) => {
            Err(AppError::Corrupt("a publication failed without a reason".into()).into())
        }
        _ => Err(Problem::publication_not_finished(seen)),
    }
}

/// Answers a request whose route and method are known.
pub(crate) async fn dispatch<P, B>(
    ports: &P,
    config: &ApiConfig,
    caller: &Caller,
    route: &Route,
    method: Method,
    request: &ApiRequest<'_>,
    body: B,
) -> Answer
where
    P: Ports,
    B: Future<Output = Result<Vec<u8>, String>>,
{
    // Who may use the route at all is decided before anything else of the
    // request is read: who may not use it learns nothing from it, not even
    // whether the request was well-formed, and sends no body that is read.
    let operator = if route.operator_only() {
        Some(operator(caller)?)
    } else {
        None
    };
    let session = match route.tenant() {
        Some(tenant) => {
            let session = control::open_session(ports, caller.principal, tenant).await?;
            if let Some(permission) = route.permission(method) {
                session.require(permission).map_err(AppError::from)?;
            }
            Some(session)
        }
        None => None,
    };

    // What the address and the headers say, before the body. One route
    // reads a query; one needs a key.
    if !matches!(route, Route::Entry(..)) {
        body::no_query(request)?;
    }
    let key = match (route, method) {
        (Route::Publications(..), Method::Post) => Some(idempotency_key(request)?),
        _ => None,
    };

    // A route that takes a body reads it now, and no earlier; a route that
    // takes none refuses one unread.
    let sent = if route.takes_body(method) {
        body::read(request, body).await?
    } else {
        body::none(request)?;
        Vec::new()
    };

    match (route, method, operator, session) {
        (Route::Me, Method::Get, None, None) => {
            let tenants = control::tenants_of(ports, caller.principal).await?;
            ok(&view::me(caller, &tenants))
        }
        (Route::Schemas, Method::Get, None, None) => ok(&view::schemas()),

        // ------------------------------------------------ the operator's
        (Route::Principals, Method::Post, Some(operator), None) => {
            let display_name = body::members(&sent, |sent| sent.text("display_name"))?;
            let principal = control::create_principal(ports, operator, &display_name).await?;
            created(&view::principal(&principal), None)
        }
        (Route::Tenants, Method::Post, Some(operator), None) => {
            let new = body::members(&sent, |sent| {
                let slug = sent.spelled("slug");
                let name = sent.text("name");
                let owner = sent.spelled("owner");
                Some(control::NewTenant {
                    slug: slug?,
                    name: name?,
                    owner: owner?,
                })
            })?;
            let tenant = control::create_tenant(ports, operator, new).await?;
            created(
                &view::created_tenant(&tenant),
                Some(format!("/v0/tenants/{}", tenant.tenant.id)),
            )
        }
        (Route::Hostname(written), Method::Put, Some(operator), None) => {
            let binding = body::members(&sent, |sent| {
                let hostname = hostname_of(written, sent);
                let tenant = sent.spelled("tenant");
                let site = sent.spelled("site");
                Some(HostRecord {
                    hostname: hostname?,
                    tenant: tenant?,
                    site: site?,
                })
            })?;
            let bound = control::bind_hostname(ports, operator, &config.reserved, binding).await?;
            ok(&view::binding(&bound))
        }

        // ------------------------------------------------ a tenant's
        (Route::Tenant(_), Method::Get, None, Some(session)) => {
            ok(&view::overview(&control::overview(ports, &session).await?))
        }
        (Route::Members(_), Method::Get, None, Some(session)) => {
            ok(&view::members(&control::members(ports, &session).await?))
        }
        (Route::Member(_, principal), Method::Put, None, Some(session)) => {
            let role = body::members(&sent, |sent| {
                sent.one_of("role", "owner, editor, publisher, viewer", Role::parse)
            })?;
            let member = control::set_tenant_member(ports, &session, *principal, role).await?;
            ok(&view::membership(&member))
        }
        (Route::Entries(_), Method::Get, None, Some(session)) => {
            ok(&view::entries(&authoring::entries(ports, &session).await?))
        }
        (Route::Entries(tenant), Method::Post, None, Some(session)) => {
            let new = body::members(&sent, |sent| {
                let schema = sent.text("schema");
                let slug = sent.spelled("slug");
                let fields = sent.object("fields");
                Some(authoring::NewEntry {
                    schema: schema?,
                    slug: slug?,
                    fields: fields?,
                })
            })?;
            let detail = authoring::create_entry(ports, &session, new).await?;
            let location = format!("/v0/tenants/{tenant}/entries/{}", detail.entry.id);
            created(&view::entry_detail(&detail)?, Some(location))
        }
        (Route::Entry(_, entry), Method::Get, None, Some(session)) => {
            let number = body::revision_query(request)?;
            let detail = authoring::entry(ports, &session, *entry, number).await?;
            ok(&view::entry_detail(&detail)?)
        }
        (Route::Revisions(tenant, entry), Method::Post, None, Some(session)) => {
            let (based_on, fields) = body::members(&sent, |sent| {
                let based_on = sent.revision("based_on");
                let fields = sent.object("fields");
                Some((based_on?, fields?))
            })?;
            let detail =
                authoring::save_revision(ports, &session, *entry, based_on, &fields).await?;
            let location = format!(
                "/v0/tenants/{tenant}/entries/{entry}?revision={}",
                detail.revision.number
            );
            created(&view::entry_detail(&detail)?, Some(location))
        }
        (Route::Ready(_, entry), Method::Put, None, Some(session)) => {
            let revision = body::members(&sent, |sent| sent.revision_or_null("revision"))?;
            let marked = authoring::mark_ready(ports, &session, *entry, revision).await?;
            ok(&view::entry(&marked))
        }
        (Route::Publications(_, site), Method::Get, None, Some(session)) => ok(
            &view::publications(&publishing::publications(ports, &session, *site).await?),
        ),
        (Route::Publications(tenant, site), Method::Post, None, Some(session)) => {
            let key = key.ok_or_else(|| {
                AppError::Corrupt("a request for a publication was read without its key".into())
            })?;
            let what = body::members(&sent, what_to_publish)?;
            let answer = publishing::request(ports, &session, *site, what, key).await?;
            requested(*tenant, &answer)
        }
        (Route::Releases(_, site), Method::Get, None, Some(session)) => ok(&view::releases(
            &publishing::releases(ports, &session, *site).await?,
        )),
        (Route::Publication(_, publication), Method::Get, None, Some(session)) => ok(
            &view::publication(&publishing::publication(ports, &session, *publication).await?),
        ),
        (Route::Abandon(_, publication), Method::Post, None, Some(session)) => ok(
            &view::publication(&publishing::abandon(ports, &session, *publication).await?),
        ),

        // Every pair of a route and one of its methods is answered above.
        _ => Err(Problem::method_not_allowed(route.methods())),
    }
}
