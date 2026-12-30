//! Tests of the catalogue of SQL statements against the real schema.
//!
//! Every statement is accepted by the database that it belongs to and
//! refused by the other one, so no statement can name tables of both
//! (decision records 0008 and 0009).

#[cfg(test)]
mod tests;
