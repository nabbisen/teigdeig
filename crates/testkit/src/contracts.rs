//! Tests: the doubles keep what the ports promise.
//!
//! Every other test of this crate proves something about the product only
//! as far as the doubles behave like the adapters to D1 and R2. Here the
//! doubles are asked for each promise of their port, by the same checks
//! that the probe Worker runs on the adapters in the local runtime.
//!
//! The checks themselves are tried as well: each is given a double that
//! breaks one promise, and must find it.

#[cfg(test)]
mod tests;
