//! What was found when a port was asked for what it promises.

use core::fmt::Debug;

/// How much of what was found is written into the report.
const SHOWN: usize = 400;

/// One promise of a port, and whether it held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    /// The port that the promise belongs to.
    pub port: &'static str,
    /// The promise.
    pub name: String,
    /// Whether it held.
    pub holds: bool,
    /// What was found, for the reader of a report.
    pub found: String,
}

/// Something that was seen and that no promise rests on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub port: &'static str,
    pub name: String,
    pub found: String,
}

/// The report of one run.
#[derive(Debug, Default)]
pub struct Report {
    port: &'static str,
    /// Every promise that was asked for, in order.
    pub checks: Vec<Check>,
    /// What was merely seen.
    pub observations: Vec<Observation>,
}

fn shown(found: &dyn Debug) -> String {
    let text = format!("{found:?}");
    if text.chars().count() <= SHOWN {
        text
    } else {
        let mut cut: String = text.chars().take(SHOWN).collect();
        cut.push('…');
        cut
    }
}

impl Report {
    /// An empty report.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// What follows is about this port.
    pub fn about(&mut self, port: &'static str) {
        self.port = port;
    }

    /// Records whether a promise held.
    pub fn check(&mut self, name: &str, holds: bool, found: &dyn Debug) {
        self.checks.push(Check {
            port: self.port,
            name: name.to_owned(),
            holds,
            found: shown(found),
        });
    }

    /// Records whether what was found is what was promised.
    pub fn same<T: PartialEq + Debug>(&mut self, name: &str, found: &T, promised: &T) {
        self.check(name, found == promised, found);
    }

    /// Records something that no promise rests on.
    pub fn observe(&mut self, name: &str, found: &dyn Debug) {
        self.observations.push(Observation {
            port: self.port,
            name: name.to_owned(),
            found: shown(found),
        });
    }

    /// The promises that did not hold.
    #[must_use]
    pub fn broken(&self) -> Vec<&Check> {
        self.checks.iter().filter(|check| !check.holds).collect()
    }
}
