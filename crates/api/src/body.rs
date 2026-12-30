//! What a client sends.
//!
//! A body is one JSON object with exactly the members that its route names.
//! Two answers keep two things apart:
//!
//! - A body that is not one JSON object cannot be read at all: `400`.
//! - A body that can be read and has something wrong with a member — it is
//!   missing, it is of the wrong kind, its value is not acceptable, or the
//!   route knows no member of that name — is answered with `422`, and the
//!   answer names every such member at once.
//!
//! Nothing is guessed. An unknown member is refused, not ignored, so a
//! misspelled name cannot pass for a value that was left out. A member that
//! appears twice is refused, because two readers could take two different
//! values from it. A number is not read from text, nor text from a number.

use core::fmt;
use core::str::FromStr;

use serde::de::{DeserializeSeed, Deserializer, Error as _, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

use crate::http::{ApiRequest, MAX_BODY_BYTES};
use crate::problem::Problem;

#[cfg(test)]
mod tests;

fn is_json(content_type: &str) -> bool {
    let essence = content_type.split(';').next().unwrap_or_default().trim();
    essence.eq_ignore_ascii_case("application/json")
}

/// The length that a request declares for its body, if it declares one
/// that can be read: digits and nothing else.
fn declared_length(request: &ApiRequest<'_>) -> Option<u64> {
    let text = request.content_length?;
    (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.parse().ok())?
}

/// Reads the body of a request to a route that takes one.
///
/// The body is waited for only when the request says that it is JSON and
/// declares a length that is allowed. What arrives is measured again: the
/// declaration is a promise of the sender.
pub(crate) async fn read<B>(request: &ApiRequest<'_>, body: B) -> Result<Vec<u8>, Problem>
where
    B: Future<Output = Result<Vec<u8>, String>>,
{
    if !request.content_type.is_some_and(is_json) {
        return Err(Problem::unsupported_media_type());
    }
    let declared = declared_length(request).ok_or_else(Problem::length_required)?;
    let limit = u64::try_from(MAX_BODY_BYTES).unwrap_or(u64::MAX);
    if declared > limit {
        return Err(Problem::body_too_large());
    }
    let bytes = body.await.map_err(Problem::body_unreadable)?;
    if bytes.len() > MAX_BODY_BYTES {
        return Err(Problem::body_too_large());
    }
    Ok(bytes)
}

/// Refuses a request that announces a body where the route takes none. The
/// body itself is never read.
pub(crate) fn none(request: &ApiRequest<'_>) -> Result<(), Problem> {
    match request.content_length {
        None => Ok(()),
        Some(_) if declared_length(request) == Some(0) => Ok(()),
        Some(_) => Err(Problem::invalid_request("This address takes no body.")),
    }
}

/// Refuses a request that carries a query where the route takes none.
pub(crate) fn no_query(request: &ApiRequest<'_>) -> Result<(), Problem> {
    if request.query.is_none_or(str::is_empty) {
        Ok(())
    } else {
        Err(Problem::invalid_request("This address takes no query."))
    }
}

/// Reads the query of an address whose only query is `revision=N`.
pub(crate) fn revision_query(request: &ApiRequest<'_>) -> Result<Option<u32>, Problem> {
    let Some(query) = request.query.filter(|query| !query.is_empty()) else {
        return Ok(None);
    };
    query
        .strip_prefix("revision=")
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|digits| digits.parse::<u32>().ok())
        .filter(|number| *number >= 1)
        .map(Some)
        .ok_or_else(|| {
            Problem::invalid_request("The only query of this address is revision=N, with N from 1.")
        })
}

// ------------------------------------------------------------ strict JSON

/// Reads a JSON value, and refuses an object that has a member twice.
struct Strict;

impl<'de> DeserializeSeed<'de> for Strict {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Strict {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Value, E> {
        Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("a number that JSON does not have"))
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_string<E>(self, value: String) -> Result<Value, E> {
        Ok(Value::String(value))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = items.next_element_seed(Strict)? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut members: A) -> Result<Value, A::Error> {
        let mut object = Map::new();
        while let Some(name) = members.next_key::<String>()? {
            if object.contains_key(&name) {
                return Err(A::Error::custom("a member that appears twice"));
            }
            let value = members.next_value_seed(Strict)?;
            object.insert(name, value);
        }
        Ok(Value::Object(object))
    }
}

/// Reads bytes as one JSON object. `None` for everything else: bytes that
/// are not JSON, JSON with something after it, JSON that is not an object,
/// and an object that has a member twice, at any depth.
fn strict_object(bytes: &[u8]) -> Option<Map<String, Value>> {
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    let value = Strict.deserialize(&mut deserializer).ok()?;
    deserializer.end().ok()?;
    match value {
        Value::Object(object) => Some(object),
        _ => None,
    }
}

// ------------------------------------------------------------- the members

/// The members of a body, as a route takes them out one by one.
///
/// Each reader answers `None` when the member cannot be used, and notes
/// why. Nothing is refused until every member was asked for, so that the
/// answer names everything that is wrong, and not the first thing only.
pub(crate) struct Members {
    object: Map<String, Value>,
    problems: Map<String, Value>,
}

impl Members {
    fn wrong(&mut self, name: &str, problem: impl Into<String>) {
        self.problems
            .insert(name.to_owned(), Value::String(problem.into()));
    }

    /// Takes a member that must be there.
    fn required(&mut self, name: &str) -> Option<Value> {
        let value = self.object.remove(name);
        if value.is_none() {
            self.wrong(name, "the member is missing");
        }
        value
    }

    /// A member that is text.
    pub(crate) fn text(&mut self, name: &str) -> Option<String> {
        match self.required(name)? {
            Value::String(text) => Some(text),
            _ => {
                self.wrong(name, "the member must be text");
                None
            }
        }
    }

    /// A member that is text and spells a value, such as an identifier or
    /// a slug.
    pub(crate) fn spelled<T>(&mut self, name: &str) -> Option<T>
    where
        T: FromStr,
        T::Err: fmt::Display,
    {
        let text = self.text(name)?;
        match text.parse() {
            Ok(value) => Some(value),
            Err(error) => {
                let error: T::Err = error;
                self.wrong(name, error.to_string());
                None
            }
        }
    }

    /// A member that is text and one of a few words. `read` knows the
    /// words; `words` says them to the client.
    pub(crate) fn one_of<T>(
        &mut self,
        name: &str,
        words: &str,
        read: impl FnOnce(&str) -> Option<T>,
    ) -> Option<T> {
        let text = self.text(name)?;
        let value = read(&text);
        if value.is_none() {
            self.wrong(name, format!("the member must be one of: {words}"));
        }
        value
    }

    /// A member that is an object.
    pub(crate) fn object(&mut self, name: &str) -> Option<Map<String, Value>> {
        match self.required(name)? {
            Value::Object(object) => Some(object),
            _ => {
                self.wrong(name, "the member must be an object");
                None
            }
        }
    }

    /// A member that is the number of a revision: a whole number from 1.
    pub(crate) fn revision(&mut self, name: &str) -> Option<u32> {
        let value = self.required(name)?;
        self.revision_of(name, &value)
    }

    /// A member that is the number of a revision, or `null`. The member
    /// must be there: saying nothing is not a way of saying `null`. The
    /// outer `None` is a member that cannot be used; `Some(None)` is `null`.
    pub(crate) fn revision_or_null(&mut self, name: &str) -> Option<Option<u32>> {
        match self.required(name)? {
            Value::Null => Some(None),
            value => self.revision_of(name, &value).map(Some),
        }
    }

    fn revision_of(&mut self, name: &str, value: &Value) -> Option<u32> {
        let number = match value {
            Value::Number(number) => number
                .as_u64()
                .and_then(|number| u32::try_from(number).ok())
                .filter(|number| *number >= 1),
            _ => None,
        };
        if number.is_none() {
            self.wrong(
                name,
                "the member must be the number of a revision: a whole number from 1",
            );
        }
        number
    }

    /// A member that may be left out, and is text and spells a value when
    /// it is there. `null` is not a way of leaving it out. The outer `None`
    /// is a member that cannot be used; `Some(None)` is a member that is
    /// not there.
    pub(crate) fn spelled_if_there<T>(&mut self, name: &str) -> Option<Option<T>>
    where
        T: FromStr,
        T::Err: fmt::Display,
    {
        if self.object.contains_key(name) {
            self.spelled(name).map(Some)
        } else {
            Some(None)
        }
    }

    /// Notes a problem with a member that was read: one that only the
    /// route can see, such as two members that do not go together.
    pub(crate) fn refuse(&mut self, name: &str, problem: impl Into<String>) {
        self.wrong(name, problem);
    }
}

/// Reads the body of a request as the members that a route takes.
///
/// `take` takes every member that the route knows out of the body, and
/// builds what the route needs from them. It answers `None` when a member
/// could not be used; the readers of [`Members`] noted why.
pub(crate) fn members<T>(
    bytes: &[u8],
    take: impl FnOnce(&mut Members) -> Option<T>,
) -> Result<T, Problem> {
    let object = strict_object(bytes).ok_or_else(|| {
        Problem::invalid_request(
            "The body must be one JSON object, and no member may appear twice in an object.",
        )
    })?;
    let mut members = Members {
        object,
        problems: Map::new(),
    };
    let taken = take(&mut members);
    // What is left is what the route did not ask for.
    let unknown: Vec<String> = members.object.keys().cloned().collect();
    for name in unknown {
        members.wrong(&name, "there is no such member");
    }
    match taken {
        Some(value) if members.problems.is_empty() => Ok(value),
        _ if members.problems.is_empty() => Err(Problem::unexplained_body()),
        _ => Err(Problem::invalid_inputs(members.problems)),
    }
}
