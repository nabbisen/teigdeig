//! Tests of authorization across the use cases.
//!
//! Every use case is called in every role, and the answer is compared with
//! the table of roles: a use case asks for exactly the permission that it
//! is documented to need, and a suspended tenant can be read and cannot be
//! changed (decision record 0010).

#[cfg(test)]
mod tests;
