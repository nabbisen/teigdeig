//! Schemas, fields and their validation.
//!
//! An entry is a set of named fields that follows one version of a schema.
//! The schemas of 0.1.0 are a fixed starter pack that every tenant shares:
//! the same dough for every parcel. Schemas that a tenant defines for itself
//! are a later step, and they will use the same rules of validation.
//!
//! Validation is strict and repairs nothing: a field that the schema does not
//! name is refused, a value of the wrong type is refused, and every problem
//! of an input is reported, not only the first.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::text::{self, TextProblem};

#[cfg(test)]
mod tests;

/// The largest size, in bytes, of the stored fields of one revision.
///
/// The limits of the fields of every schema fit into it, whatever the
/// characters are: an input that keeps the limits that its schema states is
/// never refused for its size. A test holds the schemas to that.
pub const MAX_FIELDS_BYTES: usize = 256 * 1024;

/// What a field may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// Text of at most `max_chars` characters, which follows the rules of
    /// [`crate::text`]: of one line, or of several when `multiline`.
    Text { max_chars: usize, multiline: bool },
    /// A whole number from `min` to `max`.
    Integer { min: i64, max: i64 },
    /// `true` or `false`.
    Boolean,
}

impl FieldKind {
    /// A word for the kind, for messages and for the description of a schema.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Text { .. } => "text",
            Self::Integer { .. } => "integer",
            Self::Boolean => "boolean",
        }
    }
}

/// One field of a schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldDef {
    pub name: &'static str,
    pub kind: FieldKind,
    pub required: bool,
}

/// One version of a schema. A version never changes after it was used;
/// a change is a new version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schema {
    pub id: &'static str,
    pub version: u32,
    pub fields: &'static [FieldDef],
}

const fn line(name: &'static str, max_chars: usize, required: bool) -> FieldDef {
    FieldDef {
        name,
        kind: FieldKind::Text {
            max_chars,
            multiline: false,
        },
        required,
    }
}

/// The schemas that every tenant can use, newest version of each last.
pub const STARTER_PACK: &[Schema] = &[
    Schema {
        id: "article",
        version: 1,
        fields: &[
            line("title", 200, true),
            line("summary", 500, false),
            FieldDef {
                name: "body",
                kind: FieldKind::Text {
                    max_chars: 60_000,
                    multiline: true,
                },
                required: true,
            },
        ],
    },
    Schema {
        id: "event",
        version: 1,
        fields: &[
            line("title", 200, true),
            line("venue", 200, false),
            FieldDef {
                name: "seats",
                kind: FieldKind::Integer {
                    min: 0,
                    max: 1_000_000,
                },
                required: false,
            },
            FieldDef {
                name: "online",
                kind: FieldKind::Boolean,
                required: true,
            },
        ],
    },
];

/// Finds one version of a schema.
#[must_use]
pub fn find(id: &str, version: u32) -> Option<&'static Schema> {
    STARTER_PACK
        .iter()
        .find(|schema| schema.id == id && schema.version == version)
}

/// Finds the newest version of a schema.
#[must_use]
pub fn latest(id: &str) -> Option<&'static Schema> {
    STARTER_PACK
        .iter()
        .filter(|schema| schema.id == id)
        .max_by_key(|schema| schema.version)
}

/// The value of one field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FieldValue {
    Boolean(bool),
    Integer(i64),
    Text(String),
}

/// The fields of one revision, valid for the schema that they were checked
/// against. The only way to make a value of this type is [`Schema::validate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Fields(BTreeMap<String, FieldValue>);

impl Fields {
    /// The value of a field, if the revision has it.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&FieldValue> {
        self.0.get(name)
    }

    /// The fields in the order of their names.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &FieldValue)> {
        self.0.iter().map(|(name, value)| (name.as_str(), value))
    }

    /// The fields as JSON with sorted keys and no spaces. The same fields
    /// always give the same bytes.
    #[must_use]
    pub fn to_json(&self) -> String {
        // A map of strings to booleans, integers and strings cannot fail to
        // serialize; the fallback keeps this function total.
        serde_json::to_string(&self.0).unwrap_or_else(|_| String::from("{}"))
    }
}

/// What is wrong with one field of an input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldProblem {
    /// The schema has no field of this name.
    Unknown,
    /// The field is required and the input does not have it.
    Missing,
    /// The value is not of the field's kind.
    WrongType { expected: &'static str },
    /// The field is required and its text is empty.
    Empty,
    /// The text has more characters than the field allows.
    TooLong { max_chars: usize },
    /// The text has a character that it may not have.
    Text(TextProblem),
    /// The number is outside the field's range.
    OutOfRange { min: i64, max: i64 },
}

impl core::fmt::Display for FieldProblem {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unknown => f.write_str("the schema has no field of this name"),
            Self::Missing => f.write_str("the field is required"),
            Self::WrongType { expected } => write!(f, "the field must be of the kind {expected}"),
            Self::Empty => f.write_str("the field is required and must not be empty"),
            Self::TooLong { max_chars } => {
                write!(f, "the field may have at most {max_chars} characters")
            }
            Self::Text(problem) => write!(f, "the field {problem}"),
            Self::OutOfRange { min, max } => write!(f, "the field must be from {min} to {max}"),
        }
    }
}

/// The problems of an input, by the name of the field, in the order of the
/// names.
pub type FieldProblems = BTreeMap<String, FieldProblem>;

impl Schema {
    /// The largest size, in bytes, that the stored fields of a revision of
    /// this schema can have: every text at its limit, in the characters
    /// that take the most bytes.
    #[must_use]
    pub fn largest_stored_bytes(&self) -> usize {
        // `{` and `}`; then for each field: two quotes, a colon and a comma
        // around its name.
        let mut bytes = 2_usize;
        for field in self.fields {
            bytes = bytes.saturating_add(field.name.len()).saturating_add(4);
            bytes = bytes.saturating_add(match field.kind {
                // A character is at most four bytes of UTF-8, and no escape
                // of JSON is longer than that for one character that the
                // rules of text allow. Two quotes around the text.
                FieldKind::Text { max_chars, .. } => max_chars.saturating_mul(4).saturating_add(2),
                // The longest spelling of a 64-bit integer.
                FieldKind::Integer { .. } => 20,
                // `false`.
                FieldKind::Boolean => 5,
            });
        }
        bytes
    }

    /// Checks an input against this schema.
    ///
    /// Returns the fields when every one of them is valid, and otherwise
    /// every problem that the input has.
    pub fn validate(
        &self,
        input: &serde_json::Map<String, Value>,
    ) -> Result<Fields, FieldProblems> {
        let mut fields = BTreeMap::new();
        let mut problems = FieldProblems::new();

        for name in input.keys() {
            if !self.fields.iter().any(|field| field.name == name) {
                problems.insert(name.clone(), FieldProblem::Unknown);
            }
        }
        for field in self.fields {
            match input.get(field.name) {
                None | Some(Value::Null) => {
                    if field.required {
                        problems.insert(field.name.to_owned(), FieldProblem::Missing);
                    }
                }
                Some(value) => match check(field, value) {
                    Ok(value) => {
                        fields.insert(field.name.to_owned(), value);
                    }
                    Err(problem) => {
                        problems.insert(field.name.to_owned(), problem);
                    }
                },
            }
        }

        if problems.is_empty() {
            Ok(Fields(fields))
        } else {
            Err(problems)
        }
    }
}

fn check(field: &FieldDef, value: &Value) -> Result<FieldValue, FieldProblem> {
    let wrong_type = FieldProblem::WrongType {
        expected: field.kind.name(),
    };
    match field.kind {
        FieldKind::Text {
            max_chars,
            multiline,
        } => {
            let Value::String(text) = value else {
                return Err(wrong_type);
            };
            if field.required && text.trim().is_empty() {
                return Err(FieldProblem::Empty);
            }
            if text.chars().count() > max_chars {
                return Err(FieldProblem::TooLong { max_chars });
            }
            if let Some(problem) = text::problem(text, multiline) {
                return Err(FieldProblem::Text(problem));
            }
            Ok(FieldValue::Text(text.clone()))
        }
        FieldKind::Integer { min, max } => {
            let number = value.as_i64().ok_or(wrong_type)?;
            if number < min || number > max {
                return Err(FieldProblem::OutOfRange { min, max });
            }
            Ok(FieldValue::Integer(number))
        }
        FieldKind::Boolean => value.as_bool().map(FieldValue::Boolean).ok_or(wrong_type),
    }
}
