//! Ports of somebody's own making, with a registry that says "owner" to
//! everybody (decision record 0020).
//!
//! Code that holds the ports of the product can wrap them in ports of its
//! own and open sessions on those. Such a session reaches the stores of the
//! ports that it was opened on, and the real stores are not asked anything.

#[cfg(test)]
mod tests;
