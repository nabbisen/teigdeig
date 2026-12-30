//! The formats and keys of what a publication writes (decision record 0006).
//!
//! The bucket of published releases holds four kinds of objects:
//!
//! | Object | Key | Changes? |
//! |---|---|---|
//! | Host binding | `v1/hosts/{hostname}.json` | Written once for a binding |
//! | Site pointer | `v1/tenants/{tenant}/sites/{site}/pointer.json` | The only object of a site that is replaced |
//! | Manifest | `v1/tenants/{tenant}/sites/{site}/releases/{release}/manifest.json` | Never |
//! | Document | `v1/tenants/{tenant}/blobs/sha256/{digest}` | Never |
//!
//! Every object names its own format, and a reader refuses a format that it
//! does not know. Everything in the bucket is public by definition: none of
//! these formats has a field for anything private.

use core::fmt;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::digest::Sha256;
use crate::hostname::Hostname;
use crate::id::{ReleaseId, SiteId, TenantId};
use crate::macros::text_value;
use crate::time::Timestamp;

#[cfg(test)]
mod tests;

/// The format of a manifest.
pub const MANIFEST_FORMAT: &str = "teigdeig.release-manifest/1";
/// The format of a site pointer.
pub const POINTER_FORMAT: &str = "teigdeig.site-pointer/1";
/// The format of a host binding.
pub const HOST_FORMAT: &str = "teigdeig.host-binding/1";

/// The largest number of documents of one release in 0.1.0. A publication
/// runs inside one request, and each document costs several operations on
/// the bucket.
pub const MAX_DOCUMENTS: usize = 201;

/// The largest size, in bytes, of all documents of one release together in
/// 0.1.0. A publication builds its release inside one request, in memory
/// that the platform limits.
pub const MAX_RELEASE_BYTES: usize = 8 * 1024 * 1024;

/// Why an object of the bucket cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    /// The bytes are not the JSON of the expected object.
    Malformed(String),
    /// The object names a format that this code does not know.
    UnknownFormat(String),
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(reason) => write!(f, "the object is malformed: {reason}"),
            Self::UnknownFormat(format) => {
                write!(f, "the object has the unknown format {format:?}")
            }
        }
    }
}

impl std::error::Error for FormatError {}

fn read<'a, T: Deserialize<'a>>(
    bytes: &'a [u8],
    expected: &str,
    format_of: impl Fn(&T) -> &str,
) -> Result<T, FormatError> {
    let value: T =
        serde_json::from_slice(bytes).map_err(|error| FormatError::Malformed(error.to_string()))?;
    let format = format_of(&value);
    if format == expected {
        Ok(value)
    } else {
        Err(FormatError::UnknownFormat(format.to_owned()))
    }
}

fn write<T: Serialize>(value: &T) -> Vec<u8> {
    // The formats of this module are maps of strings and numbers, which
    // cannot fail to serialize; the fallback keeps the function total.
    serde_json::to_vec(value).unwrap_or_default()
}

/// The path of a published document, as the public asks for it.
///
/// It starts with `/`, has no empty segment and no segment `.` or `..`, and
/// consists of lower-case letters, digits, `.`, `-` and `_` between slashes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DocumentPath(String);

/// Why a text is not the path of a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    /// The path does not start with `/`, or is only `/`.
    NotAbsolute,
    /// The path is longer than 512 characters.
    TooLong,
    /// A segment is empty, `.` or `..`.
    Segment,
    /// A character is not allowed in a path.
    Character,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotAbsolute => "the path must start with a slash and name a document",
            Self::TooLong => "the path has more than 512 characters",
            Self::Segment => "the path has an empty part or a part that is . or ..",
            Self::Character => "the path has a character that is not allowed",
        })
    }
}

impl std::error::Error for PathError {}

impl DocumentPath {
    /// The largest number of characters of a path.
    pub const MAX_LENGTH: usize = 512;

    /// Reads a path. Nothing is decoded, resolved or repaired.
    pub fn parse(text: &str) -> Result<Self, PathError> {
        let rest = text.strip_prefix('/').ok_or(PathError::NotAbsolute)?;
        if rest.is_empty() {
            return Err(PathError::NotAbsolute);
        }
        if text.len() > Self::MAX_LENGTH {
            return Err(PathError::TooLong);
        }
        for segment in rest.split('/') {
            if segment.is_empty() || segment == "." || segment == ".." {
                return Err(PathError::Segment);
            }
            let allowed = |byte: u8| {
                byte.is_ascii_lowercase()
                    || byte.is_ascii_digit()
                    || matches!(byte, b'.' | b'-' | b'_')
            };
            if !segment.bytes().all(allowed) {
                return Err(PathError::Character);
            }
        }
        Ok(Self(text.to_owned()))
    }

    /// The path as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DocumentPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

text_value!(DocumentPath, PathError);

/// The content types that a release may contain and the public Worker
/// serves. A type that is not on this list cannot be written into a manifest
/// and is not read from one (decision record 0016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentType {
    #[serde(rename = "application/json")]
    Json,
}

impl ContentType {
    /// The value of the `Content-Type` header.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Json => "application/json",
        }
    }
}

/// One document of a release: where its bytes are and what they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentRef {
    pub sha256: Sha256,
    pub bytes: u64,
    pub content_type: ContentType,
}

/// The table of contents of a release: every path that it answers, and the
/// document for each.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    format: String,
    pub tenant: TenantId,
    pub site: SiteId,
    pub release: ReleaseId,
    pub created_at_ms: Timestamp,
    pub documents: BTreeMap<DocumentPath, DocumentRef>,
}

impl Manifest {
    /// Makes the manifest of a release.
    #[must_use]
    pub fn new(
        tenant: TenantId,
        site: SiteId,
        release: ReleaseId,
        created_at: Timestamp,
        documents: BTreeMap<DocumentPath, DocumentRef>,
    ) -> Self {
        Self {
            format: MANIFEST_FORMAT.to_owned(),
            tenant,
            site,
            release,
            created_at_ms: created_at,
            documents,
        }
    }

    /// The bytes of the manifest. The same manifest always gives the same
    /// bytes, so its digest identifies it.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        write(self)
    }

    /// Reads a manifest and refuses an unknown format.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, FormatError> {
        read(bytes, MANIFEST_FORMAT, |manifest: &Self| &manifest.format)
    }
}

/// The release that a site serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActiveRelease {
    pub release: ReleaseId,
    pub manifest_sha256: Sha256,
    pub manifest_bytes: u64,
}

/// The pointer of a site: the one object that says which release is served.
///
/// It is written once when the site is created, with no release, and from
/// then on only replaced, each time on the condition that it is still the
/// version that the writer read. `generation` counts the replacements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SitePointer {
    format: String,
    pub tenant: TenantId,
    pub site: SiteId,
    pub generation: u64,
    pub active: Option<ActiveRelease>,
    pub updated_at_ms: Timestamp,
}

impl SitePointer {
    /// The pointer of a site that has published nothing yet.
    #[must_use]
    pub fn initial(tenant: TenantId, site: SiteId, now: Timestamp) -> Self {
        Self {
            format: POINTER_FORMAT.to_owned(),
            tenant,
            site,
            generation: 0,
            active: None,
            updated_at_ms: now,
        }
    }

    /// The pointer that follows this one and serves `active`.
    #[must_use]
    pub fn advanced(&self, active: ActiveRelease, now: Timestamp) -> Self {
        Self {
            format: POINTER_FORMAT.to_owned(),
            tenant: self.tenant,
            site: self.site,
            generation: self.generation.saturating_add(1),
            active: Some(active),
            updated_at_ms: now,
        }
    }

    /// The bytes of the pointer.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        write(self)
    }

    /// Reads a pointer and refuses an unknown format.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, FormatError> {
        read(bytes, POINTER_FORMAT, |pointer: &Self| &pointer.format)
    }
}

/// The copy of a registry's binding that the public Worker reads: which
/// site answers on a hostname.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostBinding {
    format: String,
    pub hostname: Hostname,
    pub tenant: TenantId,
    pub site: SiteId,
}

impl HostBinding {
    /// Makes the copy of a binding.
    #[must_use]
    pub fn new(hostname: Hostname, tenant: TenantId, site: SiteId) -> Self {
        Self {
            format: HOST_FORMAT.to_owned(),
            hostname,
            tenant,
            site,
        }
    }

    /// The bytes of the binding.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        write(self)
    }

    /// Reads a binding and refuses an unknown format.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, FormatError> {
        read(bytes, HOST_FORMAT, |binding: &Self| &binding.format)
    }
}

/// The keys of the objects in the bucket.
///
/// Every part of a key is an identifier, a canonical hostname or a digest,
/// none of which can contain a slash, so a key cannot be made to point
/// outside the prefix of its tenant.
pub mod keys {
    use super::{Hostname, ReleaseId, Sha256, SiteId, TenantId};

    /// The key of the binding of a hostname.
    #[must_use]
    pub fn host(hostname: &Hostname) -> String {
        format!("v1/hosts/{hostname}.json")
    }

    /// The key of the pointer of a site.
    #[must_use]
    pub fn pointer(tenant: TenantId, site: SiteId) -> String {
        format!("v1/tenants/{tenant}/sites/{site}/pointer.json")
    }

    /// The key of the manifest of a release.
    #[must_use]
    pub fn manifest(tenant: TenantId, site: SiteId, release: ReleaseId) -> String {
        format!("v1/tenants/{tenant}/sites/{site}/releases/{release}/manifest.json")
    }

    /// The key of a document of a tenant. Documents are never shared
    /// between tenants, even when their bytes are the same.
    #[must_use]
    pub fn blob(tenant: TenantId, digest: &Sha256) -> String {
        format!("v1/tenants/{tenant}/blobs/sha256/{digest}")
    }
}
