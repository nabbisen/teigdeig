//! The use cases of teigdeig's control, authoring and publication.
//!
//! This crate is written against [`ports`]: traits for a SQL database, for
//! the bucket of published releases, for the clock and for randomness. It
//! does not know what is behind them. In a Worker they are D1 and R2; in the
//! tests they are SQLite and a bucket in memory that can be made to fail at
//! any step (decision record 0013).
//!
//! | Module | What it holds |
//! |---|---|
//! | [`ports`] | The traits that the platform implements |
//! | [`access`] | What gives access: the seal of a store, and the sessions |
//! | [`error`] | What a use case can fail with |
//! | [`statements`] | Every SQL statement of the system, in one catalogue |
//! | [`list`] | Lists that say whether they are complete |
//! | [`registry`] | Reading and writing the registry |
//! | [`tenant_data`] | Reading and writing the data of one tenant |
//! | [`control`] | Use cases: principals, tenants, members, hostnames |
//! | [`authoring`] | Use cases: entries and revisions |
//! | [`publishing`] | Use cases: publications and releases |
//!
//! # What code outside this crate cannot do
//!
//! The use cases are the only way to the stores, and the types hold other
//! code to that. Nothing outside this crate can
//!
//! - make a [`ports::Statement`], and so run SQL of its own or bind a tenant
//!   of its own choice;
//! - open an [`access::Sealed`], and so reach into a store of the ports;
//! - hand out, as a store of its own ports, a seal that other ports made;
//! - make a [`access::TenantSession`], which is what opens the data of a
//!   tenant, in any way but [`access::open_session`];
//! - make an [`access::OperatorSession`], which every use case of the operator
//!   takes, in any way but [`access::open_operator`].
//!
//! The test kit has each of these attempts as an example, which the compiler
//! has to refuse (`crates/testkit/examples`).

pub mod access;
pub mod authoring;
pub mod control;
pub mod error;
pub mod list;
pub mod ports;
pub mod publishing;
pub mod registry;
pub mod statements;
pub mod tenant_data;
