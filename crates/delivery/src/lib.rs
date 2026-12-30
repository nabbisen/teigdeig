//! The public path of teigdeig (decision records 0005, 0007 and 0016).
//!
//! This crate turns a request from the public into an answer, by reading the
//! small objects of the bucket of published releases: the binding of the
//! hostname, the pointer of the site, and the manifest of the release that
//! the pointer names. It does not read the document itself: it says which
//! object to send and what the bucket must say about it, and the Worker
//! checks that and streams the object.
//!
//! The crate depends on the domain and on nothing else. It knows no
//! database, no principal and no draft, and the `policy` gate keeps it that
//! way: the public cannot reach what this code cannot name.

mod answer;

pub use answer::{
    Answer, Body, Method, PublicRequest, PublishedReader, ReadError, answer, is_document,
    unavailable,
};
