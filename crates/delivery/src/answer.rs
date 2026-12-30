//! From a public request to an answer.

use teigdeig_core::digest::Sha256;
use teigdeig_core::hostname::Hostname;
use teigdeig_core::release::{DocumentPath, HostBinding, Manifest, SitePointer, keys};

#[cfg(test)]
mod tests;

/// Reads the small objects of the bucket of published releases.
pub trait PublishedReader {
    /// Reads an object completely. `Ok(None)` says that there is no object
    /// under the key; an error says that the bucket could not be asked.
    fn read(&self, key: &str) -> impl Future<Output = Result<Option<Vec<u8>>, ReadError>>;
}

/// The bucket could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadError;

/// The method of a public request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
    /// Any other method. The public path answers none of them.
    Other,
}

/// What the public path looks at in a request. Nothing else — no cookie, no
/// credential, no query string — can change the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicRequest<'a> {
    pub method: Method,
    /// The hostname of the request, as the runtime reports it.
    pub host: &'a str,
    /// The path of the request, without the query string, as the runtime
    /// reports it.
    pub path: &'a str,
    /// The value of `If-None-Match`, if the request has one.
    pub if_none_match: Option<&'a str>,
}

/// What to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    /// The body that a `GET` is answered with.
    pub body: Body,
    /// The request was a `HEAD`: everything is as for a `GET`, including
    /// the check of a document, and the body is not sent.
    pub head_only: bool,
}

/// The body of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// No body.
    Empty,
    /// These bytes.
    Fixed(&'static [u8]),
    /// The object under `key`, which must have this size and this digest:
    /// the Worker checks both with [`is_document`] before it answers, and
    /// answers with [`unavailable`] when they differ. It streams the object
    /// and never holds it.
    Document {
        key: String,
        sha256: Sha256,
        bytes: u64,
    },
}

/// Whether an object, as the bucket describes it, is the document that a
/// manifest names: it has the size, and the bucket recorded the digest when
/// the object was written. An object without a recorded digest was not
/// written by a publication, and is not a document.
#[must_use]
pub fn is_document(
    sha256: &Sha256,
    bytes: u64,
    stored_bytes: u64,
    stored_sha256: Option<&[u8]>,
) -> bool {
    stored_bytes == bytes && stored_sha256 == Some(sha256.as_bytes().as_slice())
}

const NOT_FOUND: &[u8] =
    br#"{"type":"urn:teigdeig:problem:not-found","title":"Not found","status":404}"#;
const METHOD_NOT_ALLOWED: &[u8] = br#"{"type":"urn:teigdeig:problem:method-not-allowed","title":"Method not allowed","status":405}"#;
const UNAVAILABLE: &[u8] = br#"{"type":"urn:teigdeig:problem:unavailable","title":"Temporarily unavailable","status":503}"#;

/// The headers of every answer. The public path serves data and never a
/// page: nothing that it sends may be framed, scripted or sniffed into
/// another type, and any origin may read it, because no answer depends on
/// who asks.
///
/// A script of another origin may read the body and, of the headers, only
/// a short list that browsers fix. The two that a client of this interface
/// needs beyond that list are named: the validator of a document, to see
/// whether it changed, and how long to wait when the site is unavailable.
fn common() -> Vec<(&'static str, String)> {
    vec![
        ("x-content-type-options", "nosniff".to_owned()),
        (
            "content-security-policy",
            "default-src 'none'; frame-ancestors 'none'".to_owned(),
        ),
        ("referrer-policy", "no-referrer".to_owned()),
        ("access-control-allow-origin", "*".to_owned()),
        (
            "access-control-expose-headers",
            "ETag, Retry-After".to_owned(),
        ),
    ]
}

fn problem(status: u16, body: &'static [u8]) -> Answer {
    let mut headers = common();
    headers.push(("content-type", "application/problem+json".to_owned()));
    headers.push(("content-length", body.len().to_string()));
    headers.push(("cache-control", "no-store".to_owned()));
    Answer {
        status,
        headers,
        body: Body::Fixed(body),
        head_only: false,
    }
}

/// The one answer for everything that is not there: an unknown hostname, a
/// site without a release, and a path that the release does not have.
fn not_found() -> Answer {
    problem(404, NOT_FOUND)
}

/// The answer when the bucket cannot be read, or when what it holds is not
/// what it should hold. Nothing is served that could not be verified.
#[must_use]
pub fn unavailable() -> Answer {
    let mut answer = problem(503, UNAVAILABLE);
    answer.headers.push(("retry-after", "5".to_owned()));
    answer
}

/// Whether a value of `If-None-Match` names `etag`. The comparison is the
/// weak one that RFC 9110 prescribes for this header.
fn none_match(header: &str, etag: &str) -> bool {
    header.split(',').map(str::trim).any(|candidate| {
        candidate == "*" || candidate.strip_prefix("W/").unwrap_or(candidate) == etag
    })
}

async fn load<R: PublishedReader>(reader: &R, key: &str) -> Result<Option<Vec<u8>>, Answer> {
    reader.read(key).await.map_err(|ReadError| unavailable())
}

/// Answers a request of the public.
pub async fn answer<R: PublishedReader>(reader: &R, request: &PublicRequest<'_>) -> Answer {
    let head_only = match request.method {
        Method::Get => false,
        Method::Head => true,
        Method::Other => {
            let mut answer = problem(405, METHOD_NOT_ALLOWED);
            answer.headers.push(("allow", "GET, HEAD".to_owned()));
            return answer;
        }
    };
    let (Ok(mut answer) | Err(mut answer)) = resolve(reader, request).await;
    answer.head_only = head_only;
    answer
}

async fn resolve<R: PublishedReader>(
    reader: &R,
    request: &PublicRequest<'_>,
) -> Result<Answer, Answer> {
    let missing = not_found;

    // The hostname decides the tenant, and only a hostname that the registry
    // has bound has a binding in the bucket.
    let hostname = Hostname::parse(request.host).map_err(|_| missing())?;
    let path = DocumentPath::parse(request.path).map_err(|_| missing())?;

    let bytes = load(reader, &keys::host(&hostname))
        .await?
        .ok_or_else(missing)?;
    let binding = HostBinding::from_bytes(&bytes).map_err(|_| unavailable())?;
    if binding.hostname != hostname {
        return Err(unavailable());
    }

    // A site that exists has a pointer. A bound hostname without one means
    // that the bucket is not in the state that the registry describes.
    let bytes = load(reader, &keys::pointer(binding.tenant, binding.site))
        .await?
        .ok_or_else(unavailable)?;
    let pointer = SitePointer::from_bytes(&bytes).map_err(|_| unavailable())?;
    if pointer.tenant != binding.tenant || pointer.site != binding.site {
        return Err(unavailable());
    }
    let active = pointer.active.ok_or_else(missing)?;

    // The pointer names the manifest by its digest, and the manifest is
    // used only if its bytes have that digest.
    let bytes = load(
        reader,
        &keys::manifest(pointer.tenant, pointer.site, active.release),
    )
    .await?
    .ok_or_else(unavailable)?;
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if size != active.manifest_bytes || Sha256::of(&bytes) != active.manifest_sha256 {
        return Err(unavailable());
    }
    let manifest = Manifest::from_bytes(&bytes).map_err(|_| unavailable())?;
    if manifest.tenant != pointer.tenant
        || manifest.site != pointer.site
        || manifest.release != active.release
    {
        return Err(unavailable());
    }

    let document = manifest.documents.get(&path).ok_or_else(missing)?;
    let etag = format!("\"{}\"", document.sha256);
    let mut headers = common();
    headers.push(("etag", etag.clone()));
    // A document may be stored, and must be checked before it is used again:
    // a path changes its document when the site publishes.
    headers.push(("cache-control", "no-cache".to_owned()));

    if request
        .if_none_match
        .is_some_and(|header| none_match(header, &etag))
    {
        return Ok(Answer {
            status: 304,
            headers,
            body: Body::Empty,
            head_only: false,
        });
    }
    headers.push(("content-type", document.content_type.as_str().to_owned()));
    headers.push(("content-length", document.bytes.to_string()));
    let body = Body::Document {
        key: keys::blob(manifest.tenant, &document.sha256),
        sha256: document.sha256,
        bytes: document.bytes,
    };
    Ok(Answer {
        status: 200,
        headers,
        body,
        head_only: false,
    })
}
