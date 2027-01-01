//! Who a request acts for (decision record 0014).
//!
//! Version 0.1.0 has the development sign-in and no other. A request shows
//! the development key, and names the principal that it acts for: whoever
//! holds the key can act for anybody. That is what makes it a tool for
//! development and nothing else, and why it exists only in an environment
//! that calls itself `development`.

use teigdeig_app::access::{self, OperatorSession, TenantSession};
use teigdeig_app::control;
use teigdeig_app::error::AppError;
use teigdeig_app::list::Listed;
use teigdeig_app::ports::Ports;
use teigdeig_app::registry::TenantMembership;
use teigdeig_core::digest::Sha256;
use teigdeig_core::id::{PrincipalId, TenantId};

use crate::config::{ApiConfig, SignIn};
use crate::http::ApiRequest;
use crate::problem::Problem;

#[cfg(test)]
mod tests;

/// Who a request acts for, on the ports that the sign-in asked.
///
/// Its fields are private to this file, so [`caller`] is all that makes one:
/// no other file of the crate can say whom a request acts for. It opens a
/// tenant's session and lists the tenants for the principal that it names, on
/// the ports that said who that is, and hands neither of the two out to be
/// put beside something else.
pub(crate) struct Caller<'p, P: ?Sized> {
    ports: &'p P,
    principal: PrincipalId,
    operator: Option<OperatorSession<'p, P>>,
}

impl<'p, P: ?Sized> Caller<'p, P> {
    /// The principal that the request acts for.
    pub(crate) const fn principal(&self) -> PrincipalId {
        self.principal
    }

    /// The operator's session, if the caller is the operator.
    pub(crate) const fn operator(&self) -> Option<&OperatorSession<'p, P>> {
        self.operator.as_ref()
    }
}

impl<'p, P: Ports> Caller<'p, P> {
    /// Opens the caller's session of a tenant.
    pub(crate) async fn session(&self, tenant: TenantId) -> Result<TenantSession<'p, P>, AppError> {
        access::open_session(self.ports, self.principal, tenant).await
    }

    /// The tenants that the caller is a member of.
    pub(crate) async fn tenants(&self) -> Result<Listed<TenantMembership>, AppError> {
        control::tenants_of(self.ports, self.principal).await
    }
}

/// The token of an `Authorization` header with the scheme `Bearer`.
fn bearer(header: &str) -> Option<&str> {
    let (scheme, token) = header.split_once(' ')?;
    let plain = !token.is_empty() && token.chars().all(|character| character.is_ascii_graphic());
    (scheme.eq_ignore_ascii_case("bearer") && plain).then_some(token)
}

/// Compares two digests without stopping at the first difference. The keys
/// themselves are never compared: only their digests are, so the time that
/// the comparison takes says nothing about the key.
fn same(left: &Sha256, right: &Sha256) -> bool {
    left.as_bytes()
        .iter()
        .zip(right.as_bytes())
        .fold(0_u8, |difference, (one, other)| difference | (one ^ other))
        == 0
}

/// Whether a request shows the development key.
fn shows_key(request: &ApiRequest<'_>, key: &Sha256) -> bool {
    request
        .authorization
        .and_then(bearer)
        .is_some_and(|token| same(&Sha256::of(token.as_bytes()), key))
}

/// Finds out who a request acts for, or refuses it.
pub(crate) async fn caller<'p, P: Ports>(
    ports: &'p P,
    config: &ApiConfig,
    request: &ApiRequest<'_>,
) -> Result<Caller<'p, P>, Problem> {
    let SignIn::Development { key, .. } = &config.sign_in else {
        return Err(Problem::no_sign_in());
    };
    // Until the key is shown, a request learns nothing more than this.
    if !shows_key(request, key) {
        return Err(Problem::not_signed_in(
            "The request must show the development key: Authorization: Bearer <key>.",
        ));
    }
    let principal: PrincipalId = request
        .principal
        .and_then(|text| text.parse().ok())
        .ok_or_else(|| {
            Problem::not_signed_in(
                "The header Teigdeig-Principal must name the principal that the request acts for.",
            )
        })?;
    let operator = access::open_operator(ports, principal).ok();
    // The operator is named by the configuration. Everybody else is a
    // principal that the registry knows.
    if operator.is_none() && control::find_principal(ports, principal).await?.is_none() {
        return Err(Problem::not_signed_in("There is no such principal."));
    }
    Ok(Caller {
        ports,
        principal,
        operator,
    })
}
