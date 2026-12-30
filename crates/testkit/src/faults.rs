//! Failures on demand.
//!
//! Every call to a double passes through one counter. A test arms the
//! counter to make one call fail, either before the call takes effect or
//! after it: the second is the lost answer, where the store did what it was
//! asked and the caller never learns it.

use std::cell::RefCell;

/// When an armed call fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultMode {
    /// The call fails and has no effect.
    Before,
    /// The call takes effect, and the caller is told that it failed.
    After,
}

/// What a double does with the call that it is about to make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Proceed,
    FailBefore,
    FailAfter,
}

/// Which call fails.
#[derive(Debug)]
enum Armed {
    /// The call with this number, counting from zero since arming.
    Number(usize),
    /// The next call with this name.
    Name(String),
}

#[derive(Debug, Default)]
struct State {
    calls: usize,
    armed: Option<(Armed, FaultMode)>,
    fired: bool,
    log: Vec<String>,
}

/// The counter of calls that the doubles of one world share.
#[derive(Debug, Default)]
pub struct Faults {
    state: RefCell<State>,
}

impl Faults {
    fn set(&self, armed: Armed, mode: FaultMode) {
        let mut state = self.state.borrow_mut();
        state.calls = 0;
        state.fired = false;
        state.armed = Some((armed, mode));
    }

    /// Makes the call with the number `at` fail, counting from zero from
    /// now on. Every other call succeeds.
    pub fn arm(&self, at: usize, mode: FaultMode) {
        self.set(Armed::Number(at), mode);
    }

    /// Makes the next call with this name fail. Every other call succeeds.
    ///
    /// The name of a bucket call is `bucket.head`, `bucket.get`,
    /// `bucket.create` or `bucket.replace`; the name of a statement is its
    /// name in the catalogue; the name of a batch is `batch:` followed by
    /// the name of its last statement.
    pub fn arm_named(&self, name: &str, mode: FaultMode) {
        self.set(Armed::Name(name.to_owned()), mode);
    }

    /// Lets every call succeed again. Returns whether a call failed since
    /// the counter was armed.
    pub fn disarm(&self) -> bool {
        let mut state = self.state.borrow_mut();
        state.armed = None;
        state.fired
    }

    /// The names of the calls since the log was last taken.
    pub fn take_log(&self) -> Vec<String> {
        core::mem::take(&mut self.state.borrow_mut().log)
    }

    /// Counts a call and says what the double does with it.
    pub fn enter(&self, name: &str) -> Decision {
        let mut state = self.state.borrow_mut();
        let number = state.calls;
        state.calls += 1;
        state.log.push(name.to_owned());
        let hit = match &state.armed {
            Some((Armed::Number(at), _)) => *at == number,
            Some((Armed::Name(armed), _)) => armed == name,
            None => false,
        };
        if !hit {
            return Decision::Proceed;
        }
        state.fired = true;
        match state.armed.take() {
            Some((_, FaultMode::After)) => Decision::FailAfter,
            _ => Decision::FailBefore,
        }
    }
}
