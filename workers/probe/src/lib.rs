//! The probe: no part of teigdeig's product, and never deployed.
//!
//! The adapters of the Workers (`teigdeig-worker-adapters`) cannot run
//! outside the runtime, so no native test reaches them. The use cases are
//! tested natively against stand-ins of the ports; what the tests prove is
//! true of the Workers only as far as the adapters keep the promises that
//! the stand-ins keep. Those promises are written once, as checks
//! (`teigdeig-port-contracts`). The tests ask the stand-ins for them. This
//! Worker asks the adapters, in the local runtime, on a database and a
//! bucket of its own, and answers with a report. The `e2e` gate reads the
//! report, and nothing of it may fail.
//!
//! | Module | What it holds |
//! |---|---|
//! | `stores` | The adapters, as the contracts ask for them |
//! | `runtime` | What only the runtime can be asked: its clock and its random generator |
//!
//! The probe answers one address, `GET /report`, and only where it is told
//! that the environment is one for development: the configuration that is
//! committed does not say so, and a deployment of it answers nothing.
//!
//! What the probe shows is how the local runtime behaves. That the platform
//! itself behaves the same way is evidence that a later release gathers
//! (see the roadmap); until then the validation page of the documentation
//! says for every fact where it was observed.

mod runtime;
mod stores;

use serde_json::{Value, json};
use teigdeig_port_contracts::report::Report;
use teigdeig_port_contracts::{bucket, sql};
use teigdeig_worker_adapters::bucket::Published;
use teigdeig_worker_adapters::database::Database;
use worker::{Context, Env, Request, Response, event};

use stores::{OnD1, PastTheAdapter};

/// The names of the bindings. They are the probe's own: it cannot be bound
/// to a store of the product by a name that it shares with it.
const DATABASE: &str = "PROBE_DATABASE";
const BUCKET: &str = "PROBE_BUCKET";

/// The variable that says what kind of environment this is, and the only
/// value for which the probe answers.
const ENVIRONMENT: &str = "TEIGDEIG_ENVIRONMENT";
const DEVELOPMENT: &str = "development";

fn written(report: &Report) -> Value {
    let checks: Vec<Value> = report
        .checks
        .iter()
        .map(|check| {
            json!({
                "port": check.port,
                "name": check.name,
                "holds": check.holds,
                "found": check.found,
            })
        })
        .collect();
    let observations: Vec<Value> = report
        .observations
        .iter()
        .map(|seen| json!({ "port": seen.port, "name": seen.name, "found": seen.found }))
        .collect();
    json!({
        "format": "teigdeig.probe/0",
        "checks": checks,
        "observations": observations,
    })
}

async fn reported(request: &Request, env: &Env) -> Option<Response> {
    if env.var(ENVIRONMENT).ok()?.to_string() != DEVELOPMENT {
        return None;
    }
    if request.inner().method() != "GET" || request.url().ok()?.path() != "/report" {
        return None;
    }
    let database = Database::bound(env, DATABASE)?;
    let published = Published::bound(env, BUCKET)?;
    let past_the_adapter = env.bucket(BUCKET).ok()?;

    let mut report = Report::new();
    let began = runtime::check(&mut report);
    sql::check(&OnD1(&database), &mut report).await;
    stores::check_what_errors_say(&mut report);
    // A place of its own for every run, so that a run can be repeated.
    let place = format!(
        "probe/{:020x}",
        teigdeig_worker_adapters::runtime::random().unwrap_or_default()
    );
    bucket::check(
        &published,
        &PastTheAdapter(&past_the_adapter),
        &place,
        &mut report,
    )
    .await;
    runtime::observe_since(began, &mut report);

    Response::builder()
        .with_status(200)
        .with_header("content-type", "application/json")
        .ok()?
        .with_header("cache-control", "no-store")
        .ok()
        .map(|builder| builder.fixed(written(&report).to_string().into_bytes()))
}

#[event(fetch)]
async fn fetch(request: Request, env: Env, _context: Context) -> worker::Result<Response> {
    Ok(reported(&request, &env)
        .await
        .unwrap_or_else(|| Response::builder().with_status(404).empty()))
}
