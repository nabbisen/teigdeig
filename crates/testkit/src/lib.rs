//! Test doubles of teigdeig's ports, and the tests that cross its crates.
//!
//! Product code never depends on this crate.
//!
//! The doubles are close to the real things on purpose. The SQL port is
//! backed by SQLite itself with the project's migrations, so the tests run
//! the statements that production runs. The bucket keeps the conditions of
//! its two conditional writes as they were observed of R2 in the local
//! runtime. Both can be made to fail at any call, before or after the call
//! takes effect, which is how the tests prove that a publication that stops
//! anywhere changes nothing or everything.
//!
//! How close they are is not left to care. What a port promises is written
//! once, as checks (`teigdeig-port-contracts`). The module `contracts` asks
//! the doubles for all of it, and the probe Worker asks the adapters to D1
//! and R2 for the same in the local runtime.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`faults`] | Failures on demand, for every double |
//! | [`sqlite`] | The SQL port on SQLite in memory |
//! | [`bucket`] | The bucket port in memory |
//! | [`world`] | All ports together, with a clock and identifiers that repeat |
//!
//! The remaining modules hold tests only. Each says in its first lines what
//! its tests prove.

pub mod bucket;
pub mod faults;
pub mod sqlite;
pub mod world;

mod authoring;
mod authorization;
mod borrowed_ports;
mod catalogue;
mod contracts;
mod interface;
mod isolation;
mod provisioning;
mod publication;
mod schemas;
mod work;

#[cfg(test)]
mod fixture;

use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Runs a future to its end on the calling thread.
///
/// The doubles of this crate never wait, so a future over them is ready as
/// soon as it is polled; the loop is for completeness.
pub fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        std::thread::yield_now();
    }
}
