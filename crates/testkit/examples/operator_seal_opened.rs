//! code: E0624
//! message: method `open` is private
//!
//! Must not compile. Which principal is the operator comes out of the ports
//! sealed, as a store does, and only the crate of the use cases opens a seal,
//! so code that holds the ports cannot read it and make something of it.

use teigdeig_app::ports::Ports;

fn reach<P: Ports>(ports: &P) {
    let _operator = ports.operator().open(); //~ error
}

fn main() {}
