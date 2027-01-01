//! The authenticated Worker of teigdeig (decision record 0005).
//!
//! It holds the two databases and the bucket of published releases, and it
//! answers the studio's HTTP interface. Every decision is made in
//! `teigdeig-api` and `teigdeig-app`, which are tested natively against
//! real SQL. What is here joins them to the runtime: it reads a request,
//! gives the use cases their ports — the adapters of
//! `teigdeig-worker-adapters`, on this Worker's bindings — and sends the
//! answer. It cannot be tested natively, so it is kept small, and the `e2e`
//! gate runs it in the local runtime.
//!
//! Version 0.1.0 has a sign-in for development only and must not be
//! deployed (decision record 0014).

mod platform;

use teigdeig_api::config::{self, names};
use teigdeig_api::http::header;
use teigdeig_api::{
    ApiConfig, ApiRequest, ApiResponse, ConfigError, ConfigValues, handle, misconfigured,
    unreadable,
};
use teigdeig_core::id::PrincipalId;
use worker::{Context, Env, Request, Response, console_error, event};

use platform::Platform;

fn variable(env: &Env, name: &str) -> Option<String> {
    env.var(name).ok().map(|value| value.to_string())
}

/// The configuration of the interface, and the principal that is the operator,
/// which the ports say.
fn configuration(env: &Env) -> Result<(ApiConfig, Option<PrincipalId>), ConfigError> {
    let environment = variable(env, names::ENVIRONMENT);
    let studio_hosts = variable(env, names::STUDIO_HOSTS);
    let reserved_suffixes = variable(env, names::RESERVED_SUFFIXES);
    let development_key = variable(env, names::DEVELOPMENT_KEY);
    let operator = variable(env, names::OPERATOR);
    let values = ConfigValues {
        environment: environment.as_deref(),
        studio_hosts: studio_hosts.as_deref(),
        reserved_suffixes: reserved_suffixes.as_deref(),
        development_key: development_key.as_deref(),
        operator: operator.as_deref(),
    };
    Ok((ApiConfig::from_values(values)?, config::operator(&values)?))
}

/// Answers a request. Whatever goes wrong, the answer is one of the
/// interface's own: nothing is left to the runtime to say.
async fn answer(mut request: Request, env: &Env) -> ApiResponse {
    let (config, operator) = match configuration(env) {
        Ok(read) => read,
        Err(error) => return misconfigured(&error),
    };
    let platform = match Platform::new(env, operator) {
        Ok(platform) => platform,
        Err(error) => return misconfigured(&error),
    };

    let url = match request.url() {
        Ok(url) => url,
        Err(error) => return unreadable(&format!("the address: {error}")),
    };
    // The method is read as text: the runtime's own type takes every method
    // that it does not know for a GET.
    let method = request.inner().method();
    let headers = request.headers();
    let (
        Ok(authorization),
        Ok(principal),
        Ok(content_type),
        Ok(content_length),
        Ok(idempotency_key),
    ) = (
        headers.get(header::AUTHORIZATION),
        headers.get(header::PRINCIPAL),
        headers.get(header::CONTENT_TYPE),
        headers.get(header::CONTENT_LENGTH),
        headers.get(header::IDEMPOTENCY_KEY),
    )
    else {
        return unreadable("a header could not be read");
    };
    let api_request = ApiRequest {
        method: &method,
        host: url.host_str().unwrap_or_default(),
        path: url.path(),
        query: url.query(),
        authorization: authorization.as_deref(),
        principal: principal.as_deref(),
        content_type: content_type.as_deref(),
        content_length: content_length.as_deref(),
        idempotency_key: idempotency_key.as_deref(),
    };
    // Nothing of the body is read until the interface waits for it, which
    // it does only for a request that it is going to answer.
    let body = async { request.bytes().await.map_err(|error| error.to_string()) };
    handle(&platform, &config, &api_request, body).await
}

fn response(answer: &ApiResponse) -> worker::Result<Response> {
    let mut builder = Response::builder().with_status(answer.status);
    for (name, value) in &answer.headers {
        builder = builder.with_header(name, value)?;
    }
    Ok(builder.fixed(answer.body.clone()))
}

#[event(fetch)]
async fn fetch(request: Request, env: Env, _context: Context) -> worker::Result<Response> {
    let answer = answer(request, &env).await;
    if let Some(log) = &answer.log {
        console_error!("studio: {log}");
    }
    Ok(response(&answer).unwrap_or_else(|error| {
        // An answer that cannot be sent as it is: the caller gets a bare
        // status and nothing that the runtime would say by itself.
        console_error!("studio: an answer could not be sent: {error}");
        Response::builder().with_status(500).empty()
    }))
}
