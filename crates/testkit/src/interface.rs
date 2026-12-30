//! Tests of the studio's HTTP interface from end to end.
//!
//! Requests go through routing, sign-in, authorization and the use cases,
//! against real SQL, and the answers are checked as a client sees them.

#[cfg(test)]
mod tests;
