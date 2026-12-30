//! Building the documents of a release (decision record 0016).
//!
//! Building is a function of the frozen inputs and of nothing else: no
//! clock, no identifier and no order of arrival enters a document. The same
//! inputs give the same bytes, so an entry that did not change between two
//! releases is the same document, stored once.
//!
//! A public document contains what its author meant to publish: the schema,
//! the slug and the fields. It contains no internal identifier, no author,
//! no revision number and no time of editing.

use core::fmt;
use std::collections::BTreeMap;

use serde::Serialize;

use crate::content::Fields;
use crate::digest::Sha256;
use crate::release::{ContentType, DocumentPath, DocumentRef, MAX_DOCUMENTS, MAX_RELEASE_BYTES};
use crate::slug::Slug;

#[cfg(test)]
mod tests;

/// The format of the index document.
pub const INDEX_FORMAT: &str = "teigdeig.content-index/0";
/// The format of an entry document.
pub const ENTRY_FORMAT: &str = "teigdeig.content-entry/0";
/// The path of the index document.
pub const INDEX_PATH: &str = "/content/v0/index.json";

/// One entry as it goes into a release: the revision that was marked ready
/// when the publication was requested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadyEntry {
    pub schema: Slug,
    pub schema_version: u32,
    pub slug: Slug,
    pub fields: Fields,
}

/// One document of a release, with its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltDocument {
    pub path: DocumentPath,
    pub content_type: ContentType,
    pub bytes: Vec<u8>,
    pub sha256: Sha256,
}

impl BuiltDocument {
    fn new(path: DocumentPath, bytes: Vec<u8>) -> Self {
        let sha256 = Sha256::of(&bytes);
        Self {
            path,
            content_type: ContentType::Json,
            bytes,
            sha256,
        }
    }

    /// The line of the manifest for this document.
    #[must_use]
    pub fn reference(&self) -> DocumentRef {
        DocumentRef {
            sha256: self.sha256,
            bytes: u64::try_from(self.bytes.len()).unwrap_or(u64::MAX),
            content_type: self.content_type,
        }
    }
}

/// Why a release cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    /// There are more entries than a release may have documents for.
    TooManyDocuments { documents: usize, limit: usize },
    /// The documents are larger, together, than a release may be.
    TooLarge { bytes: usize, limit: usize },
    /// Two entries would be the same document.
    DuplicatePath(String),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyDocuments { documents, limit } => {
                write!(
                    f,
                    "the release would have {documents} documents, and the limit is {limit}"
                )
            }
            Self::TooLarge { bytes, limit } => {
                write!(
                    f,
                    "the documents of the release would have {bytes} bytes together, and the limit is {limit}"
                )
            }
            Self::DuplicatePath(path) => write!(f, "two entries would be the document {path}"),
        }
    }
}

impl std::error::Error for BuildError {}

#[derive(Serialize)]
struct EntryDocument<'a> {
    format: &'static str,
    schema: &'a Slug,
    schema_version: u32,
    slug: &'a Slug,
    fields: &'a Fields,
}

#[derive(Serialize)]
struct IndexLine<'a> {
    schema: &'a Slug,
    slug: &'a Slug,
    path: &'a DocumentPath,
}

#[derive(Serialize)]
struct IndexDocument<'a> {
    format: &'static str,
    entries: Vec<IndexLine<'a>>,
}

/// The path of the document of an entry.
#[must_use]
pub fn entry_path(schema: &Slug, slug: &Slug) -> String {
    format!("/content/v0/entries/{schema}/{slug}.json")
}

fn to_json<T: Serialize>(value: &T) -> Vec<u8> {
    // The documents are maps of strings, numbers and booleans, which cannot
    // fail to serialize; the fallback keeps the function total.
    serde_json::to_vec(value).unwrap_or_default()
}

/// Builds the documents of a release: one for each entry and the index, in
/// the order of their paths.
///
/// The order of `entries` does not matter. A release without entries is a
/// release with an empty index: taking everything down is a publication too.
pub fn build(entries: &[ReadyEntry]) -> Result<Vec<BuiltDocument>, BuildError> {
    let documents = entries.len().saturating_add(1);
    if documents > MAX_DOCUMENTS {
        return Err(BuildError::TooManyDocuments {
            documents,
            limit: MAX_DOCUMENTS,
        });
    }

    let mut by_path: BTreeMap<DocumentPath, &ReadyEntry> = BTreeMap::new();
    for entry in entries {
        let text = entry_path(&entry.schema, &entry.slug);
        // Two slugs always make a valid path; an error here would mean that
        // the rules of slugs and of paths have drifted apart.
        let path =
            DocumentPath::parse(&text).map_err(|_| BuildError::DuplicatePath(text.clone()))?;
        if by_path.insert(path, entry).is_some() {
            return Err(BuildError::DuplicatePath(text));
        }
    }

    let index = IndexDocument {
        format: INDEX_FORMAT,
        entries: by_path
            .iter()
            .map(|(path, entry)| IndexLine {
                schema: &entry.schema,
                slug: &entry.slug,
                path,
            })
            .collect(),
    };
    let index_path = DocumentPath::parse(INDEX_PATH)
        .map_err(|_| BuildError::DuplicatePath(INDEX_PATH.to_owned()))?;
    let index_document = BuiltDocument::new(index_path, to_json(&index));

    let mut built: Vec<BuiltDocument> = by_path
        .iter()
        .map(|(path, entry)| {
            let document = EntryDocument {
                format: ENTRY_FORMAT,
                schema: &entry.schema,
                schema_version: entry.schema_version,
                slug: &entry.slug,
                fields: &entry.fields,
            };
            BuiltDocument::new(path.clone(), to_json(&document))
        })
        .collect();
    built.push(index_document);
    built.sort_by(|left, right| left.path.cmp(&right.path));

    let bytes = built.iter().fold(0_usize, |sum, document| {
        sum.saturating_add(document.bytes.len())
    });
    if bytes > MAX_RELEASE_BYTES {
        return Err(BuildError::TooLarge {
            bytes,
            limit: MAX_RELEASE_BYTES,
        });
    }
    Ok(built)
}
