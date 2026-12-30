//! The request and the response, as plain data.

use core::fmt;

/// The largest body of a request, in bytes.
pub const MAX_BODY_BYTES: usize = 1024 * 1024;

/// A request to the studio: the parts of an HTTP request that the interface
/// uses, and no others.
///
/// The body is not among them. It is handed to [`crate::handle`] as
/// something to wait for, and is waited for only when the request has
/// signed in, may use its route, and declares a length that is allowed: a
/// request that is refused is refused without its body being read.
///
/// A request holds a secret, the header `Authorization`. Its `Debug` output
/// says whether the header is there and never what it holds, so a request
/// that ends up in a log takes no key with it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ApiRequest<'a> {
    /// The method as it was sent, such as `GET`.
    pub method: &'a str,
    /// The hostname of the request, as the runtime reports it.
    pub host: &'a str,
    /// The path, without the query string.
    pub path: &'a str,
    /// The query string, without the question mark, if the request has one.
    pub query: Option<&'a str>,
    /// The header `Authorization`.
    pub authorization: Option<&'a str>,
    /// The header `Teigdeig-Principal`.
    pub principal: Option<&'a str>,
    /// The header `Content-Type`.
    pub content_type: Option<&'a str>,
    /// The header `Content-Length`.
    pub content_length: Option<&'a str>,
    /// The header `Idempotency-Key`.
    pub idempotency_key: Option<&'a str>,
}

impl fmt::Debug for ApiRequest<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiRequest")
            .field("method", &self.method)
            .field("host", &self.host)
            .field("path", &self.path)
            .field("query", &self.query)
            .field("authorization", &self.authorization.map(|_| "[not shown]"))
            .field("principal", &self.principal)
            .field("content_type", &self.content_type)
            .field("content_length", &self.content_length)
            .field("idempotency_key", &self.idempotency_key)
            .finish()
    }
}

/// The names of the headers that the interface reads, in lower case.
pub mod header {
    pub const AUTHORIZATION: &str = "authorization";
    pub const PRINCIPAL: &str = "teigdeig-principal";
    pub const CONTENT_TYPE: &str = "content-type";
    pub const CONTENT_LENGTH: &str = "content-length";
    pub const IDEMPOTENCY_KEY: &str = "idempotency-key";
}

/// The answer to a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiResponse {
    pub status: u16,
    /// The headers, with names in lower case.
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
    /// Something for the log of the operator, which the caller is not told:
    /// why a store failed, or what is wrong with stored data.
    pub log: Option<String>,
}

impl ApiResponse {
    /// The value of a header, if the response has it.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(header, _)| *header == name)
            .map(|(_, value)| value.as_str())
    }

    /// A response with a body of this type. Every response of the studio is
    /// private to its caller and must never be stored or framed.
    pub(crate) fn new(status: u16, content_type: &'static str, body: Vec<u8>) -> Self {
        Self {
            status,
            headers: vec![
                ("content-type", content_type.to_owned()),
                ("cache-control", "no-store".to_owned()),
                ("x-content-type-options", "nosniff".to_owned()),
                (
                    "content-security-policy",
                    "default-src 'none'; frame-ancestors 'none'".to_owned(),
                ),
                ("referrer-policy", "no-referrer".to_owned()),
            ],
            body,
            log: None,
        }
    }

    /// A response whose body is this value as JSON.
    pub(crate) fn json(status: u16, value: &serde_json::Value) -> Self {
        Self::new(status, "application/json", value.to_string().into_bytes())
    }

    pub(crate) fn with_header(mut self, name: &'static str, value: String) -> Self {
        self.headers.push((name, value));
        self
    }
}
