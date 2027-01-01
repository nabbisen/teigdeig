//! code: E0451
//! message: of struct `OperatorSession` are private
//!
//! Must not compile. The operator's session is made where a principal is
//! compared with the one that the ports name. Its fields are private to one
//! module of the use cases, so no other code can put one together, around
//! ports of its choice.

use teigdeig_app::access::OperatorSession;
use teigdeig_app::ports::Ports;
use teigdeig_core::authz::OperatorAccess;

fn forge<P: Ports>(ports: &P, access: OperatorAccess) -> OperatorSession<'_, P> {
    OperatorSession {
        ports,  //~ error
        access, //~ error
    }
}

fn main() {}
