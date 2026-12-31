//! What gives access to a store (decision record 0020).
//!
//! A store comes out of the ports sealed, as a [`Sealed`]. The seal names in
//! its type the implementation of [`Ports`] that made it, so that one
//! implementation cannot hand out, as its own, the seal that another one
//! made. Only this crate opens a seal, so that whoever holds the ports, as
//! the interface and a Worker do, cannot reach into a store.
//!
//! The test kit has examples of both attempts, for each of the three stores,
//! which the compiler has to refuse.

use core::marker::PhantomData;

use crate::ports::Ports;

/// A store of the ports `P`, which only the use cases can open.
pub struct Sealed<'p, P: ?Sized, S> {
    store: &'p S,
    ports: PhantomData<&'p P>,
}

impl<'p, P: Ports + ?Sized, S> Sealed<'p, P, S> {
    /// Seals a store of these ports. An implementation of [`Ports`] does
    /// this, to hand out a store that it holds.
    #[must_use]
    pub fn new(_ports: &'p P, store: &'p S) -> Self {
        Self {
            store,
            ports: PhantomData,
        }
    }

    /// The store. Nothing outside this crate can ask for it.
    pub(crate) fn open(self) -> &'p S {
        self.store
    }
}
