//! The domain of teigdeig.
//!
//! Everything in this crate is plain computation: it reads no clock, makes no
//! random number and does no input or output. The result of a function depends
//! on its arguments alone, which is what lets the rest of the system test its
//! rules without a runtime (decision record 0013).
//!
//! | Module | What it defines |
//! |---|---|
//! | [`id`] | Identifiers of tenants, sites, principals, entries, publications and releases |
//! | [`time`] | A point in time, and how it is written |
//! | [`slug`] | Names for people: short, lower case, safe in a path |
//! | [`hostname`] | The one spelling of a hostname |
//! | [`digest`] | SHA-256 digests |
//! | [`text`] | What text may hold: no control character, one kind of line break |
//! | [`content`] | Schemas, fields and their validation |
//! | [`authz`] | Permissions, roles and proofs of access |
//! | [`release`] | The formats and keys of what a publication writes |
//! | [`publication`] | The states of a publication |
//! | [`render`] | Building the documents of a release |

mod macros;

pub mod authz;
pub mod content;
pub mod digest;
pub mod hostname;
pub mod id;
pub mod publication;
pub mod release;
pub mod render;
pub mod slug;
pub mod text;
pub mod time;
