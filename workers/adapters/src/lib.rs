//! The ports of teigdeig's use cases on the Workers runtime.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`database`] | The SQL port on D1 |
//! | [`bucket`] | The bucket port on R2 |
//! | [`runtime`] | The clock and the random generator |
//!
//! Nothing here decides anything about the product. An adapter turns what a
//! port asks for into calls of the runtime, and what the runtime answers
//! into what the port promises — and where the runtime answers with
//! something that the port has no word for, it says so and guesses nothing.
//!
//! This code cannot run outside the runtime, so no native test reaches it.
//! The probe Worker (`workers/probe`) runs it in the local runtime, call by
//! call, against the contracts of the ports, and the `e2e` gate reads its
//! report. The same gate then takes the whole way through the studio, which
//! uses these adapters and no others.

pub mod bucket;
pub mod database;
pub mod runtime;
