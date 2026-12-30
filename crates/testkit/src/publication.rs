//! Tests of publication from end to end.
//!
//! Content is written, marked ready and published through the use cases,
//! and what the public sees is read through the public path. The tests
//! prove the promises of decision record 0006: a publication makes public
//! what was frozen with its request and nothing else; one that stops
//! anywhere changes nothing or everything; a writer that was delayed cannot
//! move a site back; and a release that does not verify is never served.

#[cfg(test)]
mod tests;
