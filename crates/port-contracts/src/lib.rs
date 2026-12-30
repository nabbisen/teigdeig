//! What the ports of teigdeig's use cases promise, as checks.
//!
//! The use cases are tested natively against stand-ins of their ports:
//! SQLite in memory and a bucket in memory. In production they run on
//! adapters to D1 and R2, which cannot run outside the runtime. What the
//! tests prove is true of production only as far as the stand-ins and the
//! adapters keep the same promises.
//!
//! This crate is those promises, written once, as code that asks whatever
//! stands behind a port for each of them and records what it found:
//!
//! - the test kit asks its stand-ins, natively, in the `test` gate;
//! - the probe Worker asks the adapters, in the local runtime, in the `e2e`
//!   gate.
//!
//! Nothing of either may fail. The test kit also asks stand-ins that it
//! broke on purpose, one promise each, and each must be found: a check that
//! cannot fail proves nothing.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`sql`] | The promises of the SQL port |
//! | [`bucket`] | The promises of the bucket port |
//! | [`report`] | What was found |
//!
//! Product code never depends on this crate.

pub mod bucket;
pub mod report;
pub mod sql;
