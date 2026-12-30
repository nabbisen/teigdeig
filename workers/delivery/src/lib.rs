//! The public Worker of teigdeig (decision records 0005 and 0007).
//!
//! Its only binding is the bucket of published releases. It has no
//! database, no secret and none of the studio's code, and the `policy` gate
//! checks that it stays so: what this Worker cannot name, the public cannot
//! reach.
//!
//! Every decision is made in `teigdeig-delivery`, which is tested natively.
//! What is here is the adapter to the runtime. It cannot be tested natively,
//! so it is kept small, and the `e2e` gate runs it in the local runtime.

use teigdeig_core::digest::Sha256;
use teigdeig_delivery::{
    Answer, Body, Method, PublicRequest, PublishedReader, ReadError, answer, is_document,
    unavailable,
};
use worker::{Bucket, Context, Env, Request, Response, ResponseBody, console_error, event};

/// The name of the binding of the bucket of published releases.
const PUBLISHED: &str = "PUBLISHED";

/// The largest object that is read into memory: the binding of a hostname,
/// the pointer of a site, the manifest of a release. A manifest of the
/// largest release is far smaller. Documents are streamed, never read.
const MAX_SMALL_OBJECT_BYTES: u64 = 1024 * 1024;

struct Published<'a>(&'a Bucket);

impl PublishedReader for Published<'_> {
    async fn read(&self, key: &str) -> Result<Option<Vec<u8>>, ReadError> {
        let failed = |reason: String| {
            console_error!("delivery: cannot read {key}: {reason}");
            ReadError
        };
        let Some(object) = self
            .0
            .get(key)
            .execute()
            .await
            .map_err(|error| failed(error.to_string()))?
        else {
            return Ok(None);
        };
        if object.size() > MAX_SMALL_OBJECT_BYTES {
            return Err(failed(format!("{} bytes is too large", object.size())));
        }
        let body = object
            .body()
            .ok_or_else(|| failed("the object has no body".to_owned()))?;
        body.bytes()
            .await
            .map(Some)
            .map_err(|error| failed(error.to_string()))
    }
}

/// What goes out as the body of a response.
enum Payload {
    Nothing,
    Bytes(&'static [u8]),
    Stream(ResponseBody),
}

/// Checks that the bucket holds the document that the manifest names, and
/// opens it for sending. `None` says that it does not: nothing of it is
/// sent then.
async fn document(
    bucket: &Bucket,
    key: &str,
    sha256: &Sha256,
    bytes: u64,
    head_only: bool,
) -> Option<Payload> {
    let object = if head_only {
        bucket.head(key).await
    } else {
        bucket.get(key).execute().await
    };
    let object = match object {
        Ok(Some(object)) => object,
        Ok(None) => {
            console_error!("delivery: the document {key} is missing");
            return None;
        }
        Err(error) => {
            console_error!("delivery: cannot read {key}: {error}");
            return None;
        }
    };
    if !is_document(
        sha256,
        bytes,
        object.size(),
        object.checksum().sha256.as_deref(),
    ) {
        console_error!("delivery: the object {key} is not the document of its manifest");
        return None;
    }
    if head_only {
        return Some(Payload::Nothing);
    }
    match object.body().map(worker::ObjectBody::response_body) {
        Some(Ok(body)) => Some(Payload::Stream(body)),
        _ => {
            console_error!("delivery: the document {key} cannot be opened");
            None
        }
    }
}

/// The body of an answer that names no document.
fn plain(answer: &Answer) -> Payload {
    match answer.body {
        Body::Fixed(bytes) if !answer.head_only => Payload::Bytes(bytes),
        Body::Fixed(_) | Body::Empty | Body::Document { .. } => Payload::Nothing,
    }
}

fn response(answer: &Answer, payload: Payload) -> worker::Result<Response> {
    let mut builder = Response::builder().with_status(answer.status);
    for (name, value) in &answer.headers {
        builder = builder.with_header(name, value)?;
    }
    Ok(match payload {
        Payload::Nothing => builder.empty(),
        Payload::Bytes(bytes) => builder.fixed(bytes.to_vec()),
        Payload::Stream(body) => builder.body(body),
    })
}

/// Turns an answer into a response. A document is checked before anything
/// of the answer is sent; one that does not pass makes the whole answer
/// "unavailable".
async fn respond(bucket: Option<&Bucket>, answer: Answer) -> worker::Result<Response> {
    let Body::Document { key, sha256, bytes } = &answer.body else {
        return response(&answer, plain(&answer));
    };
    let checked = match bucket {
        Some(bucket) => document(bucket, key, sha256, *bytes, answer.head_only).await,
        None => None,
    };
    match checked {
        Some(payload) => response(&answer, payload),
        None => {
            let refused = Answer {
                head_only: answer.head_only,
                ..unavailable()
            };
            response(&refused, plain(&refused))
        }
    }
}

/// Answers a request of the public.
async fn served(request: &Request, env: &Env) -> worker::Result<Response> {
    let Ok(bucket) = env.bucket(PUBLISHED) else {
        console_error!("delivery: the binding {PUBLISHED} is missing");
        return respond(None, unavailable()).await;
    };
    let url = request.url()?;
    // The method is read as text: the runtime's own type takes every method
    // that it does not know for a GET.
    let method = match request.inner().method().as_str() {
        "GET" => Method::Get,
        "HEAD" => Method::Head,
        _ => Method::Other,
    };
    let if_none_match = request.headers().get("if-none-match")?;
    let public = PublicRequest {
        method,
        host: url.host_str().unwrap_or_default(),
        path: url.path(),
        if_none_match: if_none_match.as_deref(),
    };
    let answer = answer(&Published(&bucket), &public).await;
    respond(Some(&bucket), answer).await
}

#[event(fetch)]
async fn fetch(request: Request, env: Env, _context: Context) -> worker::Result<Response> {
    // Whatever goes wrong, the public gets one of this Worker's own
    // answers: nothing is left to the runtime to say, which would answer
    // with the text of the error.
    Ok(match served(&request, &env).await {
        Ok(response) => response,
        Err(error) => {
            console_error!("delivery: a request could not be answered: {error}");
            let refused = unavailable();
            response(&refused, plain(&refused))
                .unwrap_or_else(|_| Response::builder().with_status(503).empty())
        }
    })
}
