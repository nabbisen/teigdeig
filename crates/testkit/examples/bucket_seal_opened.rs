//! code: E0624
//! message: method `open` is private
//!
//! Must not compile. The bucket of published releases comes out of the ports sealed, and
//! only the crate of the use cases opens a seal, so code that holds the ports,
//! as the interface and a Worker do, cannot reach into it.

use teigdeig_app::ports::Ports;

fn reach<P: Ports>(ports: &P) {
    let _store = ports.published().open(); //~ error
}

fn main() {}
