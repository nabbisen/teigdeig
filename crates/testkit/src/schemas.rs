//! Tests of the released versions of the schemas.
//!
//! A version of a schema never changes after it was used: what is stored
//! was checked against it. Each version is kept in a fixed form in the
//! folder `schemas/` of the repository. The tests write the same form from
//! the code and compare; the check of releases holds the digest of each
//! file.

#[cfg(test)]
mod tests;
