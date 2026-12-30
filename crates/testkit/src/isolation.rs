//! Tests of the isolation between tenants.
//!
//! A member of one tenant, holding identifiers of another tenant's things,
//! reaches none of them: not by reading, not by writing, not by publishing.
//! Every statement on tenant data carries the tenant of the session that
//! ran it, and every object that a publication writes lies under the prefix
//! of its tenant.

#[cfg(test)]
mod tests;
