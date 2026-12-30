//! The clock and the random generator, tried in the runtime.

use teigdeig_core::time::Timestamp;
use teigdeig_port_contracts::report::Report;
use teigdeig_worker_adapters::runtime;

/// 1 January 2026, in milliseconds: no clock that works says an earlier
/// time than the year in which this was written.
const NOT_BEFORE: i64 = 1_767_225_600_000;

/// Tries the clock and the random generator. Returns the time at which it
/// did, for [`observe_since`].
pub(crate) fn check(report: &mut Report) -> Option<Timestamp> {
    report.about("runtime");
    let now = runtime::now();
    report.check(
        "the clock tells a time of this age",
        now.is_some_and(|now| now.as_millis() > NOT_BEFORE),
        &now.map(Timestamp::as_millis),
    );
    let (first, second) = (runtime::random(), runtime::random());
    report.check(
        "the random generator gives 80 bits, and other ones each time",
        matches!((first, second), (Some(a), Some(b)) if a != b && a >> 80 == 0 && b >> 80 == 0),
        &(first.is_some(), second.is_some(), first != second),
    );
    now
}

/// Says how far the clock moved since a time. In a Worker the clock stands
/// still while a request computes and moves when the request waits for a
/// store; nothing rests on by how much.
pub(crate) fn observe_since(began: Option<Timestamp>, report: &mut Report) {
    report.about("runtime");
    let moved = runtime::now()
        .zip(began)
        .map(|(now, began)| now.as_millis() - began.as_millis());
    report.observe(
        "milliseconds by which the clock moved while the stores were asked",
        &moved,
    );
}
