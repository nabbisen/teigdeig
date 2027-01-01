//! What the studio is configured with.
//!
//! The configuration is checked once, when the Worker starts to answer. A
//! configuration that cannot be used is an error, and the Worker then
//! refuses every request: nothing is guessed and nothing is defaulted.

use core::fmt;

use teigdeig_app::control::ReservedHostnames;
use teigdeig_core::digest::Sha256;
use teigdeig_core::hostname::Hostname;
use teigdeig_core::id::PrincipalId;

#[cfg(test)]
mod tests;

/// The name of the environment in which the development sign-in works.
pub const DEVELOPMENT: &str = "development";

/// The smallest length of the development key, in characters.
pub const MIN_KEY_CHARS: usize = 32;

/// The largest length of the development key, in characters.
pub const MAX_KEY_CHARS: usize = 256;

/// The values of the configuration as text, as a runtime provides them.
/// The names of the variables are in [`names`].
///
/// One of the values is a secret. The `Debug` output says whether the key
/// is there and never what it is.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct ConfigValues<'a> {
    pub environment: Option<&'a str>,
    pub studio_hosts: Option<&'a str>,
    pub reserved_suffixes: Option<&'a str>,
    pub development_key: Option<&'a str>,
    pub operator: Option<&'a str>,
}

impl fmt::Debug for ConfigValues<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigValues")
            .field("environment", &self.environment)
            .field("studio_hosts", &self.studio_hosts)
            .field("reserved_suffixes", &self.reserved_suffixes)
            .field(
                "development_key",
                &self.development_key.map(|_| "[not shown]"),
            )
            .field("operator", &self.operator)
            .finish()
    }
}

/// The names of the variables that the Worker reads.
pub mod names {
    /// The environment. Only `development` has a sign-in in 0.1.0.
    pub const ENVIRONMENT: &str = "TEIGDEIG_ENVIRONMENT";
    /// The hostnames that the studio answers on, separated by commas.
    pub const STUDIO_HOSTS: &str = "TEIGDEIG_STUDIO_HOSTS";
    /// Hostnames under which no site can be bound, separated by commas.
    pub const RESERVED_SUFFIXES: &str = "TEIGDEIG_RESERVED_SUFFIXES";
    /// The key of the development sign-in. A secret.
    pub const DEVELOPMENT_KEY: &str = "TEIGDEIG_DEVELOPMENT_KEY";
    /// The principal that is the operator of the platform.
    pub const OPERATOR: &str = "TEIGDEIG_OPERATOR";
}

/// Why a configuration cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// No hostname of the studio is configured.
    NoStudioHost,
    /// A hostname of the studio or a reserved suffix is not a hostname.
    Hostname {
        variable: &'static str,
        value: String,
    },
    /// The environment is `development` and there is no key, or the key is
    /// too short, too long or not printable ASCII without spaces.
    DevelopmentKey,
    /// The operator is not the identifier of a principal.
    Operator,
    /// The Worker has no binding of this name.
    Binding(&'static str),
    /// The runtime lacks something that the studio cannot work without.
    Runtime(&'static str),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoStudioHost => write!(f, "{} names no hostname", names::STUDIO_HOSTS),
            Self::Hostname { variable, value } => {
                write!(f, "{variable} contains {value:?}, which is not a hostname")
            }
            Self::DevelopmentKey => write!(
                f,
                "{} must have {MIN_KEY_CHARS} to {MAX_KEY_CHARS} printable ASCII characters \
                 without spaces",
                names::DEVELOPMENT_KEY
            ),
            Self::Operator => {
                write!(
                    f,
                    "{} is not the identifier of a principal",
                    names::OPERATOR
                )
            }
            Self::Binding(name) => write!(f, "the binding {name} is missing"),
            Self::Runtime(what) => write!(f, "the runtime has no usable {what}"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// How a request can sign in.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum SignIn {
    /// With the development key. The key itself is not kept, only its
    /// digest.
    Development { key: Sha256 },
    /// Not at all: the environment is not `development`, and 0.1.0 has no
    /// other sign-in.
    Unavailable,
}

impl fmt::Debug for SignIn {
    /// Not even the digest of the key is shown: nobody needs it to find
    /// out what is configured.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Development { .. } => f
                .debug_struct("Development")
                .field("key", &"[not shown]")
                .finish(),
            Self::Unavailable => f.write_str("Unavailable"),
        }
    }
}

/// The configuration of the studio, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiConfig {
    hosts: Vec<Hostname>,
    pub(crate) sign_in: SignIn,
    pub(crate) reserved: ReservedHostnames,
}

fn hostnames(variable: &'static str, text: Option<&str>) -> Result<Vec<Hostname>, ConfigError> {
    let mut found = Vec::new();
    for part in text.unwrap_or_default().split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let hostname = Hostname::parse(part).map_err(|_| ConfigError::Hostname {
            variable,
            value: part.to_owned(),
        })?;
        if !found.contains(&hostname) {
            found.push(hostname);
        }
    }
    Ok(found)
}

/// The principal that the configuration names as the operator of the
/// platform: a value of development, as the sign-in is. Outside development,
/// and where the variable is not set or blank, nobody. Whoever makes the ports
/// asks this; the ports are what say who the operator is, and the
/// configuration of the studio does not hold it.
///
/// # Errors
///
/// Fails when the value is not the identifier of a principal.
pub fn operator(values: &ConfigValues<'_>) -> Result<Option<PrincipalId>, ConfigError> {
    if values.environment != Some(DEVELOPMENT) {
        return Ok(None);
    }
    values
        .operator
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| text.parse().map_err(|_| ConfigError::Operator))
        .transpose()
}

impl ApiConfig {
    /// Checks the values of a configuration.
    ///
    /// # Errors
    ///
    /// Fails when a value is missing or malformed. Nothing is defaulted: a
    /// studio that answers on the wrong hostname or signs in with a weak
    /// key is worse than one that does not answer.
    pub fn from_values(values: ConfigValues<'_>) -> Result<Self, ConfigError> {
        let hosts = hostnames(names::STUDIO_HOSTS, values.studio_hosts)?;
        if hosts.is_empty() {
            return Err(ConfigError::NoStudioHost);
        }
        let suffixes = hostnames(names::RESERVED_SUFFIXES, values.reserved_suffixes)?;

        let sign_in = if values.environment == Some(DEVELOPMENT) {
            let key = values.development_key.unwrap_or_default();
            let length = key.chars().count();
            let printable = key.chars().all(|character| character.is_ascii_graphic());
            if !(MIN_KEY_CHARS..=MAX_KEY_CHARS).contains(&length) || !printable {
                return Err(ConfigError::DevelopmentKey);
            }
            // A value that is no principal makes the whole configuration
            // unusable, though the ports are what keep the operator.
            operator(&values)?;
            SignIn::Development {
                key: Sha256::of(key.as_bytes()),
            }
        } else {
            SignIn::Unavailable
        };

        Ok(Self {
            reserved: ReservedHostnames {
                exact: hosts.clone(),
                suffixes,
            },
            hosts,
            sign_in,
        })
    }

    /// Whether the studio answers on this hostname.
    #[must_use]
    pub fn answers_on(&self, host: &str) -> bool {
        Hostname::parse(host).is_ok_and(|hostname| self.hosts.contains(&hostname))
    }

    /// Whether a request can sign in at all.
    #[must_use]
    pub const fn has_sign_in(&self) -> bool {
        matches!(self.sign_in, SignIn::Development { .. })
    }
}
