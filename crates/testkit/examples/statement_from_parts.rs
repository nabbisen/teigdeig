//! code: E0451
//! message: of struct `Statement` are private
//!
//! Must not compile. A statement is a value that only the catalogue makes:
//! its fields are private, so code that uses the crate of the use cases
//! cannot put one together. It cannot run SQL that is not in the catalogue,
//! or bind a tenant of its own choice.

use teigdeig_app::ports::Statement;
use teigdeig_app::statements::ENTRIES;

fn main() {
    let _forged = Statement {
        sql: &ENTRIES,      //~ error
        values: Vec::new(), //~ error
    };
}
