//! code: E0624
//! message: method `open` is private
//!
//! Must not compile. The database of tenant data comes out of the ports sealed, and
//! only the crate of the use cases opens a seal, so code that holds the ports,
//! as the interface and a Worker do, cannot reach into it.

use teigdeig_app::ports::{Placement, Ports};

fn reach<P: Ports>(ports: &P) {
    let _store = ports.tenant_database(Placement::Shared).open(); //~ error
}

fn main() {}
