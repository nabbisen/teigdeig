//! code: E0423
//! message: cannot initialize a tuple struct which contains private fields
//!
//! Must not compile. A store comes out of the ports with a key that only the
//! crate of the use cases can make, so code that holds the ports, as the
//! interface and a Worker do, cannot reach into a store itself.

use teigdeig_app::ports::{Ports, UseCaseKey};

fn reach<P: Ports>(ports: &P) {
    let _bucket = ports.published(UseCaseKey(())); //~ error
}

fn main() {}
