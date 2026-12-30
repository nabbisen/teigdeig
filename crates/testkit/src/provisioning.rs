//! Tests of what the operator does: tenants and hostnames.
//!
//! Both are written to two stores, one after the other. The tests stop
//! every call of both, before and after it takes effect, and hold the
//! result to what the design promises: a site that exists has its pointer,
//! a hostname serves the site that holds it and no other, and the same
//! request, made again, finishes what stopped.

#[cfg(test)]
mod tests;
