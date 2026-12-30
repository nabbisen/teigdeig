#!/usr/bin/env python3
"""Run one heavy command considerately on a shared machine.

A heavy command is one that builds or tests: it can take every core and
heat the machine for minutes. This guard runs such a command

* one at a time for this working copy (a lock file),
* only when the machine is not already busy (the load average),
* at the lowest scheduling priority (`nice`, and `ionice` where present),
* on at most half of the cores (`CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`),
* and it pauses the command while the CPU is hot, and continues it when
  the CPU has cooled down.

At the end it prints the duration and the peak temperature, which a report
of a heavy run has to state.

Usage:
    python3 -B tools/heavy.py [--timeout SECONDS] -- COMMAND [ARGUMENT...]

Environment:
    TEIGDEIG_HEAVY_JOBS  use fewer cores than half of them (never more)
    TEIGDEIG_HEAVY_HOT   pause at this temperature in degrees Celsius
                         (default 85; a higher value is refused)
    TEIGDEIG_HEAVY_COOL  continue below this temperature (default 70)
    CI                   when set, the command runs unthrottled: a runner
                         of continuous integration is not a shared desk

The exit status is the exit status of the command, 124 after a timeout,
and 2 for a wrong call.
"""

from __future__ import annotations

import fcntl
import os
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

DEFAULT_HOT = 85.0
DEFAULT_COOL = 70.0
POLL_SECONDS = 1.0  # a busy processor heats by several degrees a second
QUIET_POLL_SECONDS = 5.0

# Kernel names of the chips that report the temperature of the processor.
CPU_SENSORS = ("k10temp", "zenpower", "coretemp", "cpu_thermal")


def say(message: str) -> None:
    """Print a line of the guard itself, marked so that it is not mistaken
    for output of the command."""
    print(f"heavy: {message}", file=sys.stderr, flush=True)


def find_sensor(hwmon: Path = Path("/sys/class/hwmon")) -> Path | None:
    """Return the directory of the processor's temperature sensor."""
    try:
        chips = sorted(hwmon.iterdir())
    except OSError:
        return None
    for chip in chips:
        try:
            name = (chip / "name").read_text(encoding="ascii").strip()
        except OSError:
            continue
        if name in CPU_SENSORS:
            return chip
    return None


def read_temperature(sensor: Path | None) -> float | None:
    """Return the highest temperature that the sensor reports, in degrees
    Celsius, or None where there is no reading."""
    if sensor is None:
        return None
    highest: float | None = None
    for entry in sensor.glob("temp*_input"):
        try:
            value = int(entry.read_text(encoding="ascii").strip()) / 1000.0
        except (OSError, ValueError):
            continue
        if highest is None or value > highest:
            highest = value
    return highest


def jobs_for(cores: int, requested: str | None) -> int:
    """Half of the cores at most, and never fewer than one."""
    half = max(1, cores // 2)
    if not requested:
        return half
    try:
        wanted = int(requested)
    except ValueError as error:
        raise SystemExit(f"heavy: TEIGDEIG_HEAVY_JOBS is not a number: {requested!r}") from error
    if wanted < 1:
        raise SystemExit("heavy: TEIGDEIG_HEAVY_JOBS must be 1 or more")
    return min(wanted, half)


def limits() -> tuple[float, float]:
    """Read the two temperatures; refuse a pause temperature above the default."""
    try:
        hot = float(os.environ.get("TEIGDEIG_HEAVY_HOT", DEFAULT_HOT))
        cool = float(os.environ.get("TEIGDEIG_HEAVY_COOL", DEFAULT_COOL))
    except ValueError as error:
        raise SystemExit(f"heavy: a temperature limit is not a number: {error}") from error
    if hot > DEFAULT_HOT:
        raise SystemExit(f"heavy: TEIGDEIG_HEAVY_HOT may be lower than {DEFAULT_HOT:g}, never higher")
    if cool >= hot:
        raise SystemExit("heavy: TEIGDEIG_HEAVY_COOL must be below TEIGDEIG_HEAVY_HOT")
    return hot, cool


def wait_until_quiet(cores: int, sensor: Path | None, hot: float, cool: float) -> None:
    """Wait while another heavy run keeps the machine busy or hot."""
    announced = False
    waiting_for_cool = False
    while True:
        load = os.getloadavg()[0]
        temperature = read_temperature(sensor)
        if temperature is not None and temperature >= hot:
            waiting_for_cool = True
        if temperature is None or temperature < cool:
            waiting_for_cool = False
        busy = load > cores / 2
        if not busy and not waiting_for_cool:
            return
        if not announced:
            reason = []
            if busy:
                reason.append(f"load {load:.1f} is above {cores / 2:g}")
            if waiting_for_cool:
                reason.append(f"the CPU is at {temperature:.0f} °C")
            say("waiting to start: " + ", ".join(reason))
            announced = True
        time.sleep(QUIET_POLL_SECONDS)


def command_line(command: list[str]) -> list[str]:
    """Put the command behind the lowest priorities that the system offers."""
    prefix: list[str] = []
    if shutil.which("ionice"):
        prefix += ["ionice", "-c", "3"]
    if shutil.which("nice"):
        prefix += ["nice", "-n", "19"]
    return prefix + command


def run_guarded(command: list[str], timeout: float | None) -> int:
    cores = os.cpu_count() or 1
    jobs = jobs_for(cores, os.environ.get("TEIGDEIG_HEAVY_JOBS"))
    hot, cool = limits()
    sensor = find_sensor()

    lock_directory = ROOT / ".tools"
    lock_directory.mkdir(exist_ok=True)
    with open(lock_directory / "heavy.lock", "w", encoding="ascii") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            say("waiting to start: another heavy run of this working copy is going on")
            fcntl.flock(lock, fcntl.LOCK_EX)

        wait_until_quiet(cores, sensor, hot, cool)

        environment = dict(os.environ)
        environment["CARGO_BUILD_JOBS"] = str(jobs)
        environment["RUST_TEST_THREADS"] = str(jobs)

        started = time.monotonic()
        process = subprocess.Popen(  # noqa: S603 - the caller names the command
            command_line(command), env=environment, start_new_session=True
        )

        def forward(signum: int, _frame: object) -> None:
            try:
                os.killpg(process.pid, signal.SIGCONT)
                os.killpg(process.pid, signum)
            except ProcessLookupError:
                pass

        signal.signal(signal.SIGINT, forward)
        signal.signal(signal.SIGTERM, forward)

        peak = read_temperature(sensor)
        paused_for = 0.0
        paused_at: float | None = None
        timed_out = False
        while True:
            try:
                process.wait(timeout=POLL_SECONDS)
                break
            except subprocess.TimeoutExpired:
                pass
            temperature = read_temperature(sensor)
            if temperature is not None:
                peak = temperature if peak is None else max(peak, temperature)
                if paused_at is None and temperature >= hot:
                    os.killpg(process.pid, signal.SIGSTOP)
                    paused_at = time.monotonic()
                    say(f"paused at {temperature:.0f} °C, until below {cool:g} °C")
                elif paused_at is not None and temperature < cool:
                    os.killpg(process.pid, signal.SIGCONT)
                    paused_for += time.monotonic() - paused_at
                    paused_at = None
                    say(f"continued at {temperature:.0f} °C")
            running_for = time.monotonic() - started - paused_for
            if timeout is not None and paused_at is None and running_for > timeout:
                say(f"stopped: no end after {timeout:g} s")
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
                timed_out = True
                break

        duration = time.monotonic() - started
        heat = "no CPU temperature sensor" if peak is None else f"peak {peak:.0f} °C"
        say(f"done in {duration:.1f} s, {heat}, {jobs} of {cores} cores, paused {paused_for:.0f} s")
        if timed_out:
            return 124
        return process.returncode if process.returncode >= 0 else 128 - process.returncode


def main(arguments: list[str]) -> int:
    timeout: float | None = None
    if arguments[:1] == ["--timeout"]:
        if len(arguments) < 2:
            print(__doc__, file=sys.stderr)
            return 2
        try:
            timeout = float(arguments[1])
        except ValueError:
            print(__doc__, file=sys.stderr)
            return 2
        arguments = arguments[2:]
    if arguments[:1] != ["--"] or len(arguments) < 2:
        print(__doc__, file=sys.stderr)
        return 2
    command = arguments[1:]
    if os.environ.get("CI"):
        return subprocess.call(command)  # noqa: S603 - the caller names the command
    return run_guarded(command, timeout)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
