//! The studio's HTTP interface, as a function from a request to a response.
//!
//! This crate knows HTTP and JSON and nothing of a runtime. The Worker turns
//! what it receives into an [`ApiRequest`] and what [`handle`] answers into
//! a response, and does nothing else: the interface is tested natively,
//! against real SQL, exactly as it runs.
//!
//! A request passes these checks in this order, and the first that fails
//! answers it:
//!
//! 1. The hostname is one of the studio's own (404).
//! 2. The request is signed in (401; 503 where this build has no sign-in).
//! 3. The path is a route (404), and the method is one of the route's (405).
//! 4. The caller may use the route: for a route of the operator, the caller
//!    is the operator (403); for a route of a tenant, the caller is a
//!    member of the tenant (404) whose role has the permission of the route
//!    (403).
//! 5. The address has no query that the route does not take, and the
//!    headers that the route needs are there (400).
//! 6. The body is JSON (415) of a declared and allowed length (411, 413).
//!    Only now is the body read.
//! 7. The body is one JSON object (400) whose members are the ones that the
//!    route takes, each of the right kind (422, naming every member that is
//!    not).
//! 8. The use case does what was asked. It asks for its permission itself,
//!    whatever was checked before, and it decides whether the values are
//!    acceptable (422) and whether the state allows the request (409).
//!
//! Version 0.1.0 has one way to sign in, for development only (decision
//! record 0014). The interface is under `/v0` and is provisional: it may
//! change without notice until a first stable version is declared.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`config`] | What the studio is configured with, checked once |
//! | [`http`] | The request and the response |
//! | `sign_in` | Who a request acts for |
//! | `route` | Paths and methods |
//! | `problem` | Refusals, as problem details (RFC 9457) |
//! | `body` | What a client sends |
//! | `view` | What a client gets |
//! | `handlers` | One function for each route |

pub mod config;
pub mod http;

mod body;
mod handlers;
mod problem;
mod route;
mod sign_in;
mod view;

use teigdeig_app::ports::Ports;

pub use config::{ApiConfig, ConfigError, ConfigValues};
pub use http::{ApiRequest, ApiResponse, MAX_BODY_BYTES};

use problem::Problem;
use route::{Method, Route};

/// Answers a request to the studio.
///
/// `body` reads the body of the request, or says why it cannot be read. It
/// is not waited for unless the request has passed every check that does
/// not need it, so a runtime should make it do its reading when it is
/// polled and not before.
pub async fn handle<P, B>(
    ports: &P,
    config: &ApiConfig,
    request: &ApiRequest<'_>,
    body: B,
) -> ApiResponse
where
    P: Ports,
    B: Future<Output = Result<Vec<u8>, String>>,
{
    match respond(ports, config, request, body).await {
        Ok(response) => response,
        Err(problem) => problem.into_response(),
    }
}

async fn respond<P, B>(
    ports: &P,
    config: &ApiConfig,
    request: &ApiRequest<'_>,
    body: B,
) -> Result<ApiResponse, Problem>
where
    P: Ports,
    B: Future<Output = Result<Vec<u8>, String>>,
{
    if !config.answers_on(request.host) {
        return Err(Problem::not_found());
    }
    let caller = sign_in::caller(ports, config, request).await?;
    let route = Route::parse(request.path).ok_or_else(Problem::not_found)?;
    let method = Method::parse(request.method)
        .filter(|method| route.methods().contains(method))
        .ok_or_else(|| Problem::method_not_allowed(route.methods()))?;
    handlers::dispatch(ports, config, &caller, &route, method, request, body).await
}

/// The answer to every request when the studio's configuration cannot be
/// used. The error goes to the log, not to the caller.
#[must_use]
pub fn misconfigured(error: &ConfigError) -> ApiResponse {
    Problem::misconfigured(error).into_response()
}

/// The answer to a request that a runtime could not hand over: its address
/// or its headers could not be read. The reason goes to the log, not to
/// the caller. An adapter uses this instead of an answer of its own, so
/// that everything the studio says has one shape.
#[must_use]
pub fn unreadable(reason: &str) -> ApiResponse {
    Problem::request_unreadable(reason.to_owned()).into_response()
}
