//! Refusals, as problem details (RFC 9457).
//!
//! Every answer that is not a success has the same shape: a type that names
//! the kind of problem and never changes, a title for the kind, the status,
//! a sentence for this occurrence, and members that a client can act on.
//! What a client is not meant to know — why a store failed, what is wrong
//! with stored data — goes to the operator's log and not into the answer.

use serde_json::{Map, Value, json};
use teigdeig_app::error::{AppError, Conflict};
use teigdeig_core::authz::Refusal;
use teigdeig_core::id::PublicationId;
use teigdeig_core::publication::{FailureCause, FailureCode};

use crate::config::ConfigError;
use crate::http::ApiResponse;
use crate::route::Method;

/// The prefix of the type of every problem.
pub(crate) const TYPE_PREFIX: &str = "urn:teigdeig:problem:";

/// A refusal on its way to the caller. It is passed around as the error of
/// many results, so it is one pointer wide.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Problem(Box<Parts>);

#[derive(Debug, Clone, PartialEq)]
struct Parts {
    status: u16,
    name: &'static str,
    title: &'static str,
    detail: String,
    members: Map<String, Value>,
    headers: Vec<(&'static str, String)>,
    log: Option<String>,
}

impl Problem {
    fn new(
        status: u16,
        name: &'static str,
        title: &'static str,
        detail: impl Into<String>,
    ) -> Self {
        Self(Box::new(Parts {
            status,
            name,
            title,
            detail: detail.into(),
            members: Map::new(),
            headers: Vec::new(),
            log: None,
        }))
    }

    fn member(mut self, name: &str, value: Value) -> Self {
        self.0.members.insert(name.to_owned(), value);
        self
    }

    fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.0.headers.push((name, value.into()));
        self
    }

    fn logged(mut self, text: impl Into<String>) -> Self {
        self.0.log = Some(text.into());
        self
    }

    /// The answer for a path that names nothing, and for a thing that the
    /// caller may not know of. The two are the same answer on purpose.
    pub(crate) fn not_found() -> Self {
        Self::new(
            404,
            "not-found",
            "Not found",
            "The address names nothing that this request can see.",
        )
    }

    pub(crate) fn method_not_allowed(allowed: &[Method]) -> Self {
        let allow = allowed
            .iter()
            .map(|method| method.name())
            .collect::<Vec<_>>()
            .join(", ");
        Self::new(
            405,
            "method-not-allowed",
            "Method not allowed",
            format!("This address answers to: {allow}."),
        )
        .header("allow", allow)
    }

    pub(crate) fn body_too_large() -> Self {
        Self::new(
            413,
            "body-too-large",
            "Body too large",
            format!(
                "A request may carry at most {} bytes.",
                crate::http::MAX_BODY_BYTES
            ),
        )
    }

    pub(crate) fn length_required() -> Self {
        Self::new(
            411,
            "length-required",
            "Length required",
            "A request with a body must say how long the body is, in the header Content-Length.",
        )
    }

    /// The runtime could not hand the request over.
    pub(crate) fn request_unreadable(reason: String) -> Self {
        Self::invalid_request("The request could not be read.").logged(reason)
    }

    /// The body was announced and could not be read.
    pub(crate) fn body_unreadable(reason: String) -> Self {
        Self::invalid_request("The body of the request could not be read.").logged(reason)
    }

    pub(crate) fn unsupported_media_type() -> Self {
        Self::new(
            415,
            "unsupported-media-type",
            "Unsupported media type",
            "The body of this request must be JSON, sent as application/json.",
        )
    }

    /// The request cannot be read: its syntax or its shape is wrong.
    pub(crate) fn invalid_request(detail: impl Into<String>) -> Self {
        Self::new(400, "invalid-request", "Invalid request", detail)
    }

    /// The request can be read, and these members of it are not
    /// acceptable: each by its name, with what is wrong with it.
    pub(crate) fn invalid_inputs(problems: Map<String, Value>) -> Self {
        Self::new(
            422,
            "invalid-input",
            "Invalid input",
            "One or more values are not acceptable. See the member problems.",
        )
        .member("problems", Value::Object(problems))
    }

    /// A body was refused and nothing says why: a defect of this code.
    pub(crate) fn unexplained_body() -> Self {
        Self::internal("a body was refused without a problem")
    }

    fn internal(log: impl Into<String>) -> Self {
        Self::new(
            500,
            "internal",
            "Internal error",
            "Something is wrong that repeating the request will not mend; the operator has \
             to look.",
        )
        .logged(log)
    }

    /// The publication of a request ended as failed. The site serves what
    /// it served before.
    ///
    /// The status says who can do something about it: the authors of the
    /// content (422), nobody because it was given up (409), or the operator
    /// (500). Which failure it is, and what was found, is in the
    /// publication that the answer carries; a failure of the third kind is
    /// also written to the operator's log.
    pub(crate) fn publication_failed(
        code: FailureCode,
        detail: &str,
        id: PublicationId,
        publication: Value,
    ) -> Self {
        let (status, text) = match code.cause() {
            FailureCause::Content => (
                422,
                "The publication failed because of the content that is marked ready. The site \
                 serves what it served before. Change the content and publish again, with a \
                 new Idempotency-Key.",
            ),
            FailureCause::GivenUp => (
                409,
                "The publication was given up. The site serves what it served before. Publish \
                 again with a new Idempotency-Key.",
            ),
            FailureCause::Platform => (
                500,
                "The publication failed because of what is stored, not because of the \
                 content. The site serves what it served before. The operator has to look.",
            ),
        };
        let problem = Self::new(status, "publication-failed", "Publication failed", text)
            .member("publication", publication);
        match code.cause() {
            FailureCause::Platform => problem.logged(format!(
                "the publication {id} failed: {}: {detail}",
                code.name()
            )),
            FailureCause::Content | FailureCause::GivenUp => problem,
        }
    }

    /// The publication of a request exists and is not finished: other
    /// requests moved it while this one worked on it.
    pub(crate) fn publication_not_finished(publication: Value) -> Self {
        Self::new(
            503,
            "publication-not-finished",
            "Publication not finished",
            "The publication is not finished. Nothing continues it but this request: repeat \
             it with the same Idempotency-Key.",
        )
        .header("retry-after", "1")
        .member("publication", publication)
    }

    pub(crate) fn not_signed_in(detail: &'static str) -> Self {
        Self::new(401, "not-signed-in", "Not signed in", detail)
            .header("www-authenticate", "Bearer realm=\"teigdeig studio\"")
    }

    pub(crate) fn no_sign_in() -> Self {
        Self::new(
            503,
            "sign-in-not-available",
            "Sign-in not available",
            "This version has a sign-in for development only, and this environment is not \
             a development environment.",
        )
    }

    pub(crate) fn operator_required() -> Self {
        Self::new(
            403,
            "operator-required",
            "Operator required",
            "Only the operator of the platform can do this.",
        )
    }

    pub(crate) fn misconfigured(error: &ConfigError) -> Self {
        Self::new(
            503,
            "misconfigured",
            "Misconfigured",
            "The studio is not configured correctly and answers no request.",
        )
        .logged(format!("configuration: {error}"))
    }

    /// The problem as a response.
    pub(crate) fn into_response(self) -> ApiResponse {
        let parts = *self.0;
        let mut body = Map::new();
        body.insert(
            "type".to_owned(),
            Value::String(format!("{TYPE_PREFIX}{}", parts.name)),
        );
        body.insert("title".to_owned(), Value::String(parts.title.to_owned()));
        body.insert("status".to_owned(), json!(parts.status));
        body.insert("detail".to_owned(), Value::String(parts.detail));
        body.extend(parts.members);
        let mut response = ApiResponse::new(
            parts.status,
            "application/problem+json",
            Value::Object(body).to_string().into_bytes(),
        );
        response.headers.extend(parts.headers);
        response.log = parts.log;
        response
    }
}

impl From<Conflict> for Problem {
    fn from(conflict: Conflict) -> Self {
        let problem = Self::new(409, conflict.name(), "Conflict", conflict.to_string());
        match conflict {
            Conflict::RevisionMoved { head } => problem.member("head_revision", json!(head)),
            Conflict::PublicationInProgress { publication } => {
                problem.member("publication", json!(publication.to_string()))
            }
            Conflict::TenantSlugTaken { tenant } => {
                problem.member("tenant", json!(tenant.to_string()))
            }
            Conflict::EntrySlugTaken
            | Conflict::HostnameTaken
            | Conflict::IdempotencyKeyReused
            | Conflict::ActivationStarted
            | Conflict::AlreadyPublished
            | Conflict::LastOwner => problem,
        }
    }
}

impl From<AppError> for Problem {
    fn from(error: AppError) -> Self {
        match error {
            AppError::Refused(Refusal::NotFound) => Self::not_found(),
            AppError::Refused(Refusal::Forbidden(permission)) => Self::new(
                403,
                "forbidden",
                "Forbidden",
                format!("Your role in this tenant does not include the permission {permission}."),
            )
            .member("permission", json!(permission.name())),
            AppError::Refused(Refusal::Suspended) => Self::new(
                403,
                "tenant-suspended",
                "Tenant suspended",
                "The tenant is suspended: it can be read and cannot be changed.",
            ),
            AppError::Invalid(problems) => Self::invalid_inputs(
                problems
                    .into_iter()
                    .map(|(field, problem)| (field, Value::String(problem)))
                    .collect(),
            ),
            AppError::Conflict(conflict) => conflict.into(),
            AppError::Unavailable(reason) => Self::new(
                503,
                "unavailable",
                "Temporarily unavailable",
                "A store could not be reached or did not answer. Whether the request took \
                 effect is not known.",
            )
            .header("retry-after", "5")
            .logged(reason),
            AppError::Corrupt(reason) => Self::internal(reason),
        }
    }
}
