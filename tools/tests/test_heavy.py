"""Tests of the guard for heavy runs.

Each rule is a function of numbers, and is tested as one. The tests that start a command
start a small one, and give the guard its own lock, a quiet machine and the temperatures
that the test needs: nothing here is heavy, and nothing waits for the real machine.
"""

import os
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import gate  # noqa: E402
import heavy  # noqa: E402

SCRIPT = Path(heavy.__file__).resolve()
PYTHON = [sys.executable, "-B", "-c"]

# A command that ends when a test lets it: when the file of its first argument exists. So
# no test depends on how fast the machine is. Left alone, it gives up after a minute.
WAITING = (
    "import os, sys, time\n"
    "end = time.monotonic() + 60\n"
    "while not os.path.exists(sys.argv[1]):\n"
    "    if time.monotonic() > end:\n"
    "        sys.exit(9)\n"
    "    time.sleep(0.01)\n"
)

# A command that an interrupt ends without a word. It says which process it is, in the file
# of its first argument, when it is ready for one. Left alone, it ends by itself after a minute.
READY = (
    "import os, pathlib, signal, sys, time\n"
    "signal.signal(signal.SIGINT, signal.SIG_DFL)\n"
    "pathlib.Path(sys.argv[1]).write_text(str(os.getpid()))\n"
    "time.sleep(60)\n"
)

# A command that says which process it is, in the file of its first argument, and then ends
# when the file of its second argument exists. Left alone, it gives up after a minute.
STEADY = (
    "import os, pathlib, sys, time\n"
    "pathlib.Path(sys.argv[1]).write_text(str(os.getpid()))\n"
    "end = time.monotonic() + 60\n"
    "while not os.path.exists(sys.argv[2]):\n"
    "    if time.monotonic() > end:\n"
    "        sys.exit(9)\n"
    "    time.sleep(0.01)\n"
)


def scratch():
    """A folder for a test's own files, below the build's folder and never in the system's."""
    folder = gate.REPOSITORY / "target" / "tests"
    folder.mkdir(parents=True, exist_ok=True)
    return tempfile.TemporaryDirectory(dir=folder)


class Decisions(unittest.TestCase):
    """The rules of the guard, as functions of numbers."""

    # holds: PU-8
    def test_half_of_the_cores_and_at_least_one(self):
        self.assertEqual([heavy.half(cores) for cores in (1, 2, 3, 32)], [1, 1, 1, 16])

    # holds: PU-8
    def test_a_lower_number_that_is_already_set_is_kept(self):
        self.assertEqual(heavy.jobs(32, None), 16)
        self.assertEqual(heavy.jobs(32, "4"), 4)
        self.assertEqual(heavy.jobs(32, "16"), 16)
        self.assertEqual(heavy.jobs(32, "64"), 16)
        self.assertEqual(heavy.jobs(1, "8"), 1)
        for other in ["default", "", "0", "-2", "1.5"]:
            self.assertEqual(heavy.jobs(32, other), 16, other)

    # holds: PU-8
    def test_the_run_waits_while_the_load_is_above_half_of_the_cores(self):
        self.assertFalse(heavy.must_wait(15.9, 32))
        self.assertFalse(heavy.must_wait(16.0, 32))
        self.assertTrue(heavy.must_wait(16.1, 32))
        self.assertTrue(heavy.must_wait(0.6, 1))

    # holds: PU-8
    def test_the_run_is_paused_at_the_first_limit_and_goes_on_under_the_second(self):
        self.assertIsNone(heavy.heat(84.9, False, 85, 70))
        self.assertEqual(heavy.heat(85.0, False, 85, 70), "pause")
        self.assertEqual(heavy.heat(99.0, False, 85, 70), "pause")
        self.assertIsNone(heavy.heat(99.0, True, 85, 70))
        self.assertIsNone(heavy.heat(77.0, True, 85, 70))
        self.assertIsNone(heavy.heat(70.0, True, 85, 70))
        self.assertEqual(heavy.heat(69.9, True, 85, 70), "go on")
        self.assertIsNone(heavy.heat(69.9, False, 85, 70))

    # holds: PU-8
    def test_without_a_reading_nothing_changes(self):
        self.assertIsNone(heavy.heat(None, False, 85, 70))
        self.assertIsNone(heavy.heat(None, True, 85, 70))

    # holds: PU-8
    def test_a_limit_can_be_lowered_and_never_raised(self):
        self.assertEqual(heavy.limits({}), (85.0, 70.0))
        self.assertEqual(heavy.limits({heavy.PAUSE_VARIABLE: "", heavy.RESUME_VARIABLE: " "}), (85.0, 70.0))
        self.assertEqual(heavy.limits({heavy.PAUSE_VARIABLE: "80"}), (80.0, 70.0))
        self.assertEqual(heavy.limits({heavy.RESUME_VARIABLE: "60.5"}), (85.0, 60.5))
        self.assertEqual(heavy.limits({heavy.PAUSE_VARIABLE: "75", heavy.RESUME_VARIABLE: "60"}), (75.0, 60.0))
        self.assertEqual(heavy.limits({heavy.PAUSE_VARIABLE: "85", heavy.RESUME_VARIABLE: "70"}), (85.0, 70.0))
        refused = [
            {heavy.PAUSE_VARIABLE: "86"},
            {heavy.PAUSE_VARIABLE: "200"},
            {heavy.RESUME_VARIABLE: "70.5"},
            {heavy.PAUSE_VARIABLE: "70"},
            {heavy.PAUSE_VARIABLE: "60"},
            {heavy.PAUSE_VARIABLE: "75", heavy.RESUME_VARIABLE: "75"},
            {heavy.PAUSE_VARIABLE: "hot"},
            {heavy.PAUSE_VARIABLE: "nan"},
            {heavy.RESUME_VARIABLE: "inf"},
        ]
        for environment in refused:
            with self.assertRaises(heavy.Refused, msg=environment):
                heavy.limits(environment)

    # holds: PU-8
    def test_a_run_stalls_after_five_minutes_without_processor_time(self):
        self.assertFalse(heavy.stalls(100, 100, 299.9))
        self.assertTrue(heavy.stalls(100, 100, 300.0))
        self.assertTrue(heavy.stalls(100, 100, 3000.0))
        self.assertFalse(heavy.stalls(100, 101, 3000.0))
        self.assertFalse(heavy.stalls(100, 90, 3000.0))

    # holds: PU-8
    def test_the_exit_code_is_the_commands(self):
        self.assertEqual([heavy.exit_code(code) for code in (0, 1, 3, 101)], [0, 1, 3, 101])
        self.assertEqual([heavy.exit_code(code) for code in (-2, -9, -15)], [130, 137, 143])

    # holds: PU-8
    def test_the_sentence_of_the_cost(self):
        self.assertEqual(heavy.cost_of(83.4, 12.0, 71.6), "the run took 83 s, of which 12 s paused; the highest temperature was 72 °C")
        self.assertEqual(heavy.cost_of(1.0, 0.0, None), "the run took 1 s, of which 0 s paused; no temperature could be read")

    # holds: PU-8
    def test_the_mark_is_believed_only_while_a_guarded_run_holds_the_lock(self):
        self.assertEqual(heavy.MARK, "REGN_HEAVY")
        with scratch() as folder:
            lock = Path(folder) / "lock"
            self.assertFalse(heavy.inside_a_guarded_run({}, lock))
            self.assertFalse(heavy.inside_a_guarded_run({heavy.MARK: "1"}, lock))
            held, why = heavy.try_lock(lock)
            self.assertIsNone(why)
            try:
                self.assertTrue(heavy.inside_a_guarded_run({heavy.MARK: "1"}, lock))
                self.assertFalse(heavy.inside_a_guarded_run({heavy.MARK: ""}, lock))
                self.assertFalse(heavy.inside_a_guarded_run({}, lock))
                self.assertFalse(gate.guard_wanted({heavy.MARK: "1"}, lock))
            finally:
                os.close(held)
            self.assertFalse(heavy.inside_a_guarded_run({heavy.MARK: "1"}, lock))
            # A lock that cannot be asked: the mark is all there is, and it is believed.
            self.assertTrue(heavy.inside_a_guarded_run({heavy.MARK: "1"}, Path(folder) / "no-such-folder" / "lock"))

    # holds: PU-8
    def test_a_lock_that_is_held_is_told_from_one_that_cannot_be_taken(self):
        with scratch() as folder:
            lock = Path(folder) / "lock"
            first, why = heavy.try_lock(lock)
            self.assertEqual((first is not None, why), (True, None))
            self.assertEqual(heavy.try_lock(lock), (None, "held"))
            os.close(first)
            again, why = heavy.try_lock(lock)
            self.assertEqual((again is not None, why), (True, None))
            os.close(again)
            nothing, why = heavy.try_lock(Path(folder) / "no-such-folder" / "lock")
            self.assertIsNone(nothing)
            self.assertNotIn(why, (None, "held"))


class Machine(unittest.TestCase):
    """What the guard reads from the system, on folders that a test prepares."""

    # holds: PU-8
    def test_the_temperature_is_the_highest_of_the_processors_sensors(self):
        with scratch() as folder:
            sensors = Path(folder)
            for chip, name, readings in [
                ("hwmon0", "nvme", {"temp1_input": "95000"}),
                ("hwmon1", "k10temp", {"temp1_input": "61500", "temp3_input": "72250", "temp4_input": "not a number", "temp1_max": "99000"}),
                ("hwmon2", "coretemp", {"temp2_input": "66000"}),
                ("hwmon3", "", {}),
            ]:
                (sensors / chip).mkdir()
                if name:
                    (sensors / chip / "name").write_text(name + "\n", encoding="utf-8")
                for file, text in readings.items():
                    (sensors / chip / file).write_text(text + "\n", encoding="utf-8")
            self.assertEqual(heavy.temperature(sensors), 72.25)
            self.assertIsNone(heavy.temperature(sensors / "hwmon0"))
            self.assertIsNone(heavy.temperature(sensors / "no-such-folder"))

    # holds: PU-8
    def test_the_processor_time_of_a_group_is_summed(self):
        def stat(process, name, group, times):
            head = f"{process} ({name}) S 1 {group} {group} 0 -1 4194304 10 0 0 0"
            return f"{head} {' '.join(str(time) for time in times)} 20 0 1 0 100 1000 100\n"

        with scratch() as folder:
            processes = Path(folder)
            for process, name, group, times in [
                (100, "cargo", 100, (5, 2, 30, 4)),
                (101, "rustc (a) b", 100, (7, 1, 0, 0)),
                (200, "other", 200, (1000, 1000, 0, 0)),
            ]:
                (processes / str(process)).mkdir()
                (processes / str(process) / "stat").write_text(stat(process, name, group, times), encoding="utf-8")
            (processes / "self").mkdir()
            (processes / "300").mkdir()
            self.assertEqual(heavy.processor_time(100, processes), 49)
            self.assertEqual(heavy.processor_time(200, processes), 2000)
            self.assertEqual(heavy.processor_time(999, processes), 0)
            self.assertIsNone(heavy.processor_time(100, processes / "self"))
            self.assertIsNone(heavy.processor_time(100, processes / "no-such-folder"))

    # holds: PU-8
    def test_the_lock_is_the_users_and_not_the_folders(self):
        with scratch() as folder:
            path = heavy.lock_path({"XDG_RUNTIME_DIR": folder})
            self.assertEqual(path.parent, Path(folder))
            self.assertTrue(path.name.startswith("regn-heavy-") and path.name.endswith(".lock"))
            self.assertEqual(heavy.lock_path({"XDG_RUNTIME_DIR": folder + "/no-such-folder"}).parent, Path(tempfile.gettempdir()))


class Readings:
    """Temperatures for a test: the given ones in their order, then the last one for ever."""

    def __init__(self, *values):
        self.values = list(values)

    def __call__(self):
        return self.values.pop(0) if len(self.values) > 1 else self.values[0]


def plain_environment():
    """The environment of the test, without what a person may have set for the guard."""
    own = (heavy.MARK, heavy.PAUSE_VARIABLE, heavy.RESUME_VARIABLE, *heavy.LIMITED)
    return {name: value for name, value in os.environ.items() if name not in own}


class Interrupting:
    """Temperatures that send the guard a signal, once, when the command says that it is ready.

    With `hot`, the processor is hot from then on, and the signal comes one reading later:
    it finds a run that is paused. A run that has not ended after many readings is ended,
    so that a fault of the guard fails a test and does not hold it for ever.
    """

    def __init__(self, ready, hot=False, number=signal.SIGINT):
        self.ready, self.hot, self.number, self.readings = ready, hot, number, 0

    def __call__(self):
        if not self.ready.exists() or not self.ready.read_text():
            return 50.0
        self.readings += 1
        if self.readings == (2 if self.hot else 1):
            os.kill(os.getpid(), self.number)
        if self.readings == 600:
            os.killpg(int(self.ready.read_text()), signal.SIGKILL)
        return 90.0 if self.hot else 50.0


def letting_go(lines, words, file):
    """What a session says goes to `lines`, and the sentence with `words` lets a waiting command end."""

    def say(sentence):
        lines.append(sentence)
        if words in sentence:
            Path(file).write_text("", encoding="utf-8")

    return say


def session(folder, lines, say=None, **options):
    """A session of the guard with its own lock, on a machine that is quiet and cool."""
    given = {"lock": Path(folder) / "lock", "read_load": lambda: 0.0, "read_temperature": lambda: 50.0, "every": 0.05}
    return heavy.Session(say or lines.append, plain_environment(), **{**given, **options})


@unittest.skipUnless(heavy.POSIX, "the guard pauses a run by a signal to its process group")
class Runs(unittest.TestCase):
    """The guard around a small command."""

    # holds: PU-8
    def test_a_run_keeps_its_exit_code_and_gets_its_limits_and_the_mark(self):
        with scratch() as folder:
            lines, seen = [], Path(folder) / "seen"
            code = (
                "import os, sys\n"
                "seen = [os.environ['REGN_HEAVY'], os.environ['CARGO_BUILD_JOBS'], os.environ['RUST_TEST_THREADS']]\n"
                "seen += [str(os.getpgrp() == os.getpid()), repr(sys.stdin.read())]\n"
                f"open({str(seen)!r}, 'w', encoding='utf-8').write(' '.join(seen))\n"
                "sys.exit(3)\n"
            )
            with session(folder, lines) as guard:
                ended = guard.run([*PYTHON, code], env={**plain_environment(), "CARGO_BUILD_JOBS": "2"})
                sentence = guard.cost()
            printed = seen.read_text(encoding="utf-8").split()
        half = heavy.half(heavy.cores())
        self.assertEqual(ended, 3)
        self.assertEqual(printed, ["1", str(min(2, half)), str(half), "True", "''"])
        self.assertRegex(sentence, r"^the run took \d+ s, of which 0 s paused; the highest temperature was 50 °C$")
        self.assertEqual([line for line in lines if "nice" not in line], [])

    # holds: PU-8
    def test_a_command_that_cannot_be_started_is_said_and_is_no_pass(self):
        with scratch() as folder:
            lines = []
            with session(folder, lines) as guard:
                code = guard.run(["no-such-command-of-regn"])
        self.assertEqual(code, 127)
        self.assertIn("`no-such-command-of-regn` cannot be started: no such program is on the path", lines)

    # holds: PU-8
    def test_a_hot_processor_pauses_the_run_and_never_ends_it(self):
        with scratch() as folder:
            lines, free = [], Path(folder) / "free"
            readings = Readings(50.0, 90.0, 90.0, 80.0, 60.0)
            say = letting_go(lines, "the run goes on after", free)
            with session(folder, lines, say, read_temperature=readings) as guard:
                code = guard.run([*PYTHON, WAITING, str(free)])
                sentence = guard.cost()
        said = "\n".join(lines)
        self.assertEqual(code, 0)
        self.assertIn("the run is paused until it is under 70 °C", said)
        self.assertIn("the run goes on after", said)
        self.assertGreater(guard.paused, 0.05)
        self.assertIn("the highest temperature was 90 °C", sentence)
        self.assertIsNone(guard.interrupted)

    # holds: PU-8
    def test_a_processor_that_is_hot_before_the_start_delays_the_start(self):
        with scratch() as folder:
            lines, slept = [], []
            readings = Readings(90.0, 80.0, 69.0, 50.0)
            with session(folder, lines, read_temperature=readings, sleep=slept.append) as guard:
                code = guard.run([*PYTHON, "pass"])
        self.assertEqual(code, 0)
        self.assertEqual(len(slept), 2)
        self.assertIn("the processor is at 90 °C: the run starts when it is under 70 °C", "\n".join(lines))

    # holds: PU-8
    def test_a_busy_machine_delays_the_start(self):
        with scratch() as folder:
            lines, slept = [], []
            loads = Readings(float(heavy.cores()), float(heavy.cores()), 0.0)
            with session(folder, lines, read_load=loads, sleep=slept.append) as guard:
                code = guard.run([*PYTHON, "pass"])
        said = "\n".join(lines)
        self.assertEqual(code, 0)
        self.assertEqual(len(slept), 2)
        self.assertIn("waiting for it to fall", said)
        self.assertIn("the run starts after", said)

    # holds: PU-8
    def test_a_run_that_stalls_is_named_and_not_ended(self):
        with scratch() as folder:
            lines, free = [], Path(folder) / "free"
            say = letting_go(lines, "may have stalled", free)
            with session(folder, lines, say, read_processor_time=lambda group: 7, stall_after=0.2) as guard:
                code = guard.run([*PYTHON, WAITING, str(free)])
        named = [line for line in lines if "may have stalled" in line]
        self.assertEqual(code, 0)
        self.assertEqual(len(named), 1)
        self.assertIn("The guard does not end it", named[0])

    # holds: PU-8
    def test_an_interrupt_reaches_the_command_and_the_session_starts_nothing_more(self):
        with scratch() as folder:
            lines, ready, later = [], Path(folder) / "ready", Path(folder) / "later"
            before = {number: signal.getsignal(number) for number in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP, signal.SIGQUIT, signal.SIGTSTP)}
            with session(folder, lines, read_temperature=Interrupting(ready)) as guard:
                code = guard.run([*PYTHON, READY, str(ready)])
                after = guard.run([*PYTHON, "import pathlib, sys; pathlib.Path(sys.argv[1]).write_text('')", str(later)])
            started_later = later.exists()
        self.assertEqual(code, 130)
        self.assertEqual(guard.interrupted, signal.SIGINT)
        self.assertEqual(after, 130)
        self.assertFalse(started_later)
        self.assertEqual(guard.started, 1)
        self.assertEqual([signal.getsignal(number) for number in before], list(before.values()))

    # holds: PU-8
    def test_a_hang_up_and_a_quit_reach_the_command_as_an_interrupt_does(self):
        for number in (signal.SIGHUP, signal.SIGQUIT, signal.SIGTERM):
            with scratch() as folder:
                lines, ready = [], Path(folder) / "ready"
                with session(folder, lines, read_temperature=Interrupting(ready, number=number)) as guard:
                    code = guard.run([*PYTHON, READY, str(ready)])
            self.assertEqual((code, guard.interrupted), (128 + number, number), number)

    # holds: PU-8
    def test_a_signal_that_was_ignored_stays_ignored(self):
        before = signal.signal(signal.SIGHUP, signal.SIG_IGN)
        try:
            with scratch() as folder:
                lines, ready, free = [], Path(folder) / "ready", Path(folder) / "free"

                def readings():
                    if ready.exists() and ready.read_text() and not free.exists():
                        os.kill(os.getpid(), signal.SIGHUP)
                        free.write_text("", encoding="utf-8")
                    return 50.0

                with session(folder, lines, read_temperature=readings) as guard:
                    code = guard.run([*PYTHON, STEADY, str(ready), str(free)])
                self.assertEqual(signal.getsignal(signal.SIGHUP), signal.SIG_IGN)
        finally:
            signal.signal(signal.SIGHUP, before)
        self.assertEqual((code, guard.interrupted), (0, None))

    # holds: PU-8
    @unittest.skipUnless(Path("/proc/self/stat").exists(), "the test reads the state of a process as Linux gives it")
    @unittest.skipIf(signal.getsignal(signal.SIGTSTP) == signal.SIG_IGN, "a stop from the keyboard is ignored here")
    def test_a_stop_from_the_keyboard_stops_the_run_with_the_guard_and_both_go_on(self):
        with scratch() as folder:
            lines, ready, free, seen = [], Path(folder) / "ready", Path(folder) / "free", []

            def stop():
                # Stands for the time in which the guard is stopped: the run must be stopped by then.
                process, state, end = ready.read_text(), "", time.monotonic() + 10
                while state != "T" and time.monotonic() < end:
                    state = Path(f"/proc/{process}/stat").read_text().rpartition(")")[2].split()[0]
                    time.sleep(0.01)
                seen.append(state)
                free.write_text("", encoding="utf-8")

            before = signal.getsignal(signal.SIGTSTP)
            with session(folder, lines, read_temperature=Interrupting(ready, number=signal.SIGTSTP), stop=stop) as guard:
                code = guard.run([*PYTHON, STEADY, str(ready), str(free)])
            self.assertEqual(signal.getsignal(signal.SIGTSTP), before)
        self.assertEqual(seen, ["T"])
        self.assertEqual((code, guard.interrupted), (0, None))

    # holds: PU-8
    def test_a_reading_that_fails_during_a_pause_changes_nothing(self):
        with scratch() as folder:
            lines, free = [], Path(folder) / "free"
            readings = Readings(50.0, 90.0, None, None, 90.0, 60.0)
            say = letting_go(lines, "the run goes on after", free)
            with session(folder, lines, say, read_temperature=readings) as guard:
                code = guard.run([*PYTHON, WAITING, str(free)])
        said = "\n".join(lines)
        self.assertEqual(code, 0)
        self.assertEqual(said.count("the run is paused until it is under 70 °C"), 1)
        self.assertEqual(said.count("the temperature cannot be read just now: the run waits until it can be"), 1)
        self.assertEqual(said.count("the run goes on after"), 1)
        self.assertNotIn("no sensor of the processor can be read here", said)

    # holds: PU-8
    def test_a_long_pause_is_said_again(self):
        kept, heavy.REPEAT = heavy.REPEAT, 0.0
        try:
            with scratch() as folder:
                lines, free = [], Path(folder) / "free"
                readings = Readings(50.0, 90.0, 80.0, 60.0)
                say = letting_go(lines, "the run goes on after", free)
                with session(folder, lines, say, read_temperature=readings) as guard:
                    code = guard.run([*PYTHON, WAITING, str(free)])
        finally:
            heavy.REPEAT = kept
        self.assertEqual(code, 0)
        self.assertIn("the processor is at 80 °C: the run stays paused until it is under 70 °C", lines)

    # holds: PU-8
    def test_an_interrupt_lets_a_paused_run_go_so_that_it_can_end(self):
        with scratch() as folder:
            lines, ready = [], Path(folder) / "ready"
            with session(folder, lines, read_temperature=Interrupting(ready, hot=True)) as guard:
                code = guard.run([*PYTHON, READY, str(ready)])
        self.assertIn("the run is paused until it is under 70 °C", "\n".join(lines))
        self.assertEqual(code, 130)
        self.assertEqual(guard.interrupted, signal.SIGINT)
        self.assertGreater(guard.paused, 0.0)

    # holds: PU-8
    def test_a_second_guarded_run_waits_for_the_first(self):
        with scratch() as folder:
            first_lines, second_lines, slept = [], [], []
            with session(folder, first_lines) as first:

                def release(_seconds):
                    slept.append(1)
                    first.__exit__(None, None, None)

                with session(folder, second_lines, sleep=release) as second:
                    code = second.run([*PYTHON, "pass"])
        self.assertEqual(code, 0)
        self.assertEqual(slept, [1])
        self.assertIn("another guarded run holds the lock: waiting for it to end", second_lines)
        self.assertEqual([line for line in first_lines if "lock" in line], [])


class Command(unittest.TestCase):
    """The guard as a command."""

    def guard(self, arguments, **environment):
        done = subprocess.run(
            [sys.executable, "-B", str(SCRIPT), *arguments],
            env={**plain_environment(), **environment},
            check=False,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            encoding="utf-8",
        )
        return done.returncode, done.stdout, done.stderr

    # holds: PU-8
    def test_without_a_command_it_says_how_it_is_called(self):
        for arguments in ([], ["--"], ["echo", "a"], ["--help"]):
            code, out, err = self.guard(arguments)
            self.assertEqual((code, out), (2, ""), arguments)
            self.assertIn("usage: python3 -B tools/heavy.py -- COMMAND", err)

    # holds: PU-8
    def test_a_guard_inside_a_guard_does_not_guard_again(self):
        with scratch() as folder:
            # The guard looks for its lock here. The test holds it, as an outer guard would.
            held, why = heavy.try_lock(heavy.lock_path({"XDG_RUNTIME_DIR": folder}))
            self.assertIsNone(why)
            try:
                code, out, err = self.guard(["--", *PYTHON, "import sys; print('done'); sys.exit(4)"], **{heavy.MARK: "1", "XDG_RUNTIME_DIR": folder})
            finally:
                os.close(held)
        self.assertEqual((code, out), (4, "done\n"))
        self.assertEqual(err, "heavy: this is inside a guarded run: the command runs as it is\n")

    # holds: PU-8
    def test_a_limit_that_is_raised_is_refused_before_anything_is_started(self):
        code, out, err = self.guard(["--", *PYTHON, "print('started')"], **{heavy.PAUSE_VARIABLE: "95"})
        self.assertEqual((code, out), (2, ""))
        self.assertIn("a limit can be lowered, and never raised above 85", err)
        self.assertIn("The command was not started", err)


if __name__ == "__main__":
    unittest.main()
