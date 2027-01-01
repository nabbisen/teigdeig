//! Tests of how much work each statement of the catalogue is.
//!
//! A request must not grow with what is stored. Each statement is run in two
//! worlds, the second with ten times as many rows as the first, and takes no
//! more steps there than a tenth more (RFC 003, part E).

#[cfg(test)]
mod tests;
