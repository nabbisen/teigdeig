//! Shared implementations for values that have exactly one spelling.

/// Implements `FromStr`, `Serialize` and `Deserialize` for a type that has
/// `fn parse(&str) -> Result<Self, E>` and `Display`.
///
/// Serialization writes the canonical spelling, and deserialization accepts
/// nothing else. What `parse` would repair for a person who types — the
/// upper case of a hostname — is refused in a stored document: this code
/// wrote the document, so another spelling means that something else did.
macro_rules! text_value {
    ($name:ty, $error:ty) => {
        impl core::str::FromStr for $name {
            type Err = $error;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                Self::parse(text)
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(self)
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text =
                    <std::borrow::Cow<'de, str> as serde::Deserialize>::deserialize(deserializer)?;
                let value = Self::parse(&text).map_err(serde::de::Error::custom)?;
                if value.to_string() == text {
                    Ok(value)
                } else {
                    Err(serde::de::Error::custom(
                        "the value is not in its canonical spelling",
                    ))
                }
            }
        }
    };
}

pub(crate) use text_value;
