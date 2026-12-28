#!/usr/bin/env python3
"""The guard for heavy runs.

    python3 -B tools/heavy.py -- COMMAND…

It runs a command so that it does not take the whole machine: at the lowest priority, on at
most half of the cores, one guarded run at a time, and paused while the processor is too
hot. At the end it prints what the run cost. Its exit code is the command's. An interrupt
reaches the command; the guard waits for it to end, and then ends as an interrupted program.
A stop from the keyboard stops the command and the guard, and both go on together.

The rules are for a developer's machine. They do not apply in CI.

The gate `prepush` uses the same guard, as one session for all its heavy steps.

The design is RFC 001 (rfcs/accepted/001-the-ground.md), sections 6.3 and 7.10.
"""

import sys

if sys.version_info < (3, 11):
    sys.stderr.write(
        "heavy: this script needs Python 3.11 or newer, and this is %d.%d\n" % sys.version_info[:2]
    )
    sys.exit(2)

import errno
import math
import os
import shutil
import signal
import subprocess
import tempfile
import time
from pathlib import Path

# The run is paused at the first limit, and goes on under the second. Both can be lowered
# by the environment, and neither can be raised.
PAUSE_AT = 85.0
RESUME_AT = 70.0
PAUSE_VARIABLE = "REGN_HEAVY_PAUSE_AT"
RESUME_VARIABLE = "REGN_HEAVY_RESUME_AT"

# The guard sets this for what it starts. A guard that finds it set does not guard again:
# the lock of the outer run would otherwise wait for itself. The mark is believed only
# while a guarded run holds the lock: a shell can keep the mark after its run has ended.
MARK = "REGN_HEAVY"

EVERY = 5.0  # seconds between two readings of the temperature
STALL_AFTER = 300.0  # seconds without processor time after which a run is named as stalled
REPEAT = 300.0  # seconds after which the guard says again what it waits for
LIMITED = ("CARGO_BUILD_JOBS", "RUST_TEST_THREADS")

# The names under which Linux gives the temperature of a processor.
PROCESSOR_SENSORS = ("coretemp", "k10temp", "zenpower", "zenergy", "cpu_thermal", "cpu-thermal", "soc_thermal")

POSIX = os.name == "posix"


class Refused(Exception):
    """The guard does not start, for the reason that the message gives."""


# --- the decisions: each is a function of numbers ---------------------------------------


def half(cores):
    """Half of the cores, and at least one."""
    return max(1, cores // 2)


def jobs(cores, already):
    """How many jobs, or test threads, a guarded run may use.

    Half of the cores. Where a lower number is already set, that number.
    """
    try:
        value = int(already)
    except (TypeError, ValueError):
        return half(cores)
    return min(half(cores), value) if value >= 1 else half(cores)


def must_wait(load, cores):
    """Says whether the machine is too busy to start a heavy run: its load is above half of its cores."""
    return load > cores / 2


def limits(environment):
    """The two limits of temperature that hold: where the run is paused, and under which it goes on."""
    held = []
    for variable, highest in ((PAUSE_VARIABLE, PAUSE_AT), (RESUME_VARIABLE, RESUME_AT)):
        text = environment.get(variable)
        if text is None or not text.strip():
            held.append(highest)
            continue
        try:
            value = float(text)
        except ValueError:
            value = float("nan")
        if not math.isfinite(value):
            raise Refused(f"{variable} is `{text}`, which is not a number")
        if value > highest:
            raise Refused(f"{variable} is {text}: a limit can be lowered, and never raised above {highest:.0f}")
        held.append(value)
    if held[0] <= held[1]:
        raise Refused(
            f"the run would be paused at {held[0]:.0f} and go on under {held[1]:.0f}: "
            f"the first limit must be above the second. Set {PAUSE_VARIABLE} and {RESUME_VARIABLE} together"
        )
    return held[0], held[1]


def heat(temperature, paused, pause_at, resume_at):
    """What the temperature asks for: "pause", "go on", or None for no change.

    Where no temperature can be read, nothing changes: a run is not paused, and a paused
    run stays paused until a reading says that it may go on.
    """
    if temperature is None:
        return None
    if not paused and temperature >= pause_at:
        return "pause"
    if paused and temperature < resume_at:
        return "go on"
    return None


def stalls(used_before, used_now, seconds, after=STALL_AFTER):
    """Says whether a run stalls: it has used no processor time for five minutes."""
    return used_now == used_before and seconds >= after


def exit_code(returncode):
    """The exit code that the guard ends with: the command's, or 128 and the signal that ended it."""
    return returncode if returncode >= 0 else 128 - returncode


def cost_of(seconds, paused, highest):
    """The sentence that says what a run cost."""
    heat_part = "no temperature could be read" if highest is None else f"the highest temperature was {highest:.0f} °C"
    return f"the run took {seconds:.0f} s, of which {paused:.0f} s paused; {heat_part}"


# --- what the system gives --------------------------------------------------------------


def cores():
    """The cores that this process may use."""
    try:
        return len(os.sched_getaffinity(0))
    except (AttributeError, OSError):
        return os.cpu_count() or 1


def load():
    """The load of the machine over the last minute; None where it cannot be read."""
    try:
        return os.getloadavg()[0]
    except (AttributeError, OSError):
        return None


def temperature(sensors=Path("/sys/class/hwmon")):
    """The temperature of the processor in degrees Celsius; None where no sensor can be read."""
    highest = None
    try:
        chips = sorted(sensors.iterdir())
    except OSError:
        return None
    for chip in chips:
        try:
            if (chip / "name").read_text(encoding="utf-8").strip() not in PROCESSOR_SENSORS:
                continue
            readings = sorted(chip.glob("temp*_input"))
        except OSError:
            continue
        for reading in readings:
            try:
                value = int(reading.read_text(encoding="utf-8").strip()) / 1000
            except (OSError, ValueError):
                continue
            highest = value if highest is None else max(highest, value)
    return highest


def processor_time(group, processes=Path("/proc")):
    """The processor time that the processes of a group have used, in clock ticks.

    None where it cannot be read. The time of a process that has ended is counted with the
    process that waited for it, so the number can fall when a process of the group ends:
    the guard only asks whether it has changed.
    """
    try:
        entries = [entry for entry in processes.iterdir() if entry.name.isdigit()]
    except OSError:
        return None
    if not entries:
        return None
    total = 0
    for entry in entries:
        try:
            # Behind the name, which stands in brackets: the state, the parent, the group,
            # and at the places 11 to 14 the times of the process and of its ended children.
            fields = (entry / "stat").read_text(encoding="utf-8", errors="replace").rpartition(")")[2].split()
            if int(fields[2]) == group:
                total += sum(int(field) for field in fields[11:15])
        except (OSError, ValueError, IndexError):
            continue
    return total


def lock_path(environment):
    """Where the lock of the user is: one guarded run at a time, whatever the folder it runs in."""
    runtime = environment.get("XDG_RUNTIME_DIR")
    folder = Path(runtime) if runtime and Path(runtime).is_dir() else Path(tempfile.gettempdir())
    user = os.getuid() if POSIX else environment.get("USERNAME", "user")
    return folder / f"regn-heavy-{user}.lock"


def try_lock(path):
    """Tries to take a lock without waiting: the descriptor that holds it, or None and why not.

    The reason is "held" where another process holds the lock, and otherwise what the
    system said: a lock that cannot be asked is not taken for a lock that is held.
    """
    try:
        descriptor = os.open(path, os.O_RDWR | os.O_CREAT | getattr(os, "O_NOFOLLOW", 0), 0o600)
    except OSError as error:
        return None, str(error)
    try:
        if POSIX:
            import fcntl

            fcntl.flock(descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
        else:
            import msvcrt

            msvcrt.locking(descriptor, msvcrt.LK_NBLCK, 1)
    except OSError as error:
        os.close(descriptor)
        held = isinstance(error, BlockingIOError) if POSIX else error.errno in (errno.EACCES, errno.EDEADLK)
        return None, "held" if held else str(error)
    return descriptor, None


def inside_a_guarded_run(environment, lock=None):
    """Says whether this process runs inside a guarded run: the mark is set, and a guarded run holds the lock.

    The mark alone is not believed. A shell that was started inside a guarded run keeps the
    mark after that run has ended, and nothing that it starts would ever be guarded.
    """
    if not environment.get(MARK):
        return False
    descriptor, _ = try_lock(lock_path(environment) if lock is None else lock)
    if descriptor is None:
        return True  # Held, as the mark says. Or the lock cannot be asked, and the mark is all there is.
    os.close(descriptor)
    return False


def stop_self():
    """Stops this process as a stop from the keyboard does, and returns when it goes on."""
    before = signal.signal(signal.SIGTSTP, signal.SIG_DFL)
    os.kill(os.getpid(), signal.SIGTSTP)
    signal.signal(signal.SIGTSTP, before)


def priority():
    """How a command is started at the lowest priority: what stands before it, and what could not be done."""
    before, missing = [], []
    if POSIX:
        if shutil.which("nice"):
            before += ["nice", "-n", "19"]
        else:
            missing.append("`nice` is not installed: the run keeps its priority for the processor")
        if not shutil.which("ionice"):
            missing.append("`ionice` is not installed: the run keeps its priority for the disk")
        elif subprocess.run(["ionice", "-c", "3", "true"], check=False, capture_output=True).returncode == 0:
            before += ["ionice", "-c", "3"]
        else:
            missing.append("`ionice` is refused here: the run keeps its priority for the disk")
    return before, missing


def end_by(number):
    """Ends this program as the signal would have ended it.

    What started the program then sees an interrupted program, and not one that ended by
    itself: a shell that runs it in a loop stops the loop.
    """
    if POSIX:
        signal.signal(number, signal.SIG_DFL)
        os.kill(os.getpid(), number)
    sys.exit(128 + number)


# --- a guarded run ----------------------------------------------------------------------


class Session:
    """One guarded piece of work. It holds the lock of the user, and keeps what the work cost.

    The readers of the machine, the pause between two readings and the place of the lock
    can be given, so that a test needs neither a hot processor nor a busy machine.
    """

    def __init__(
        self,
        say,
        environment=None,
        *,
        lock=None,
        read_load=load,
        read_temperature=temperature,
        read_processor_time=processor_time,
        sleep=time.sleep,
        every=EVERY,
        stall_after=STALL_AFTER,
        stop=stop_self,
    ):
        self.say = say
        self.environment = dict(os.environ if environment is None else environment)
        self.pause_at, self.resume_at = limits(self.environment)
        self.lock = lock_path(self.environment) if lock is None else lock
        self.read_load, self.read_temperature, self.read_processor_time = read_load, read_temperature, read_processor_time
        self.sleep, self.every, self.stall_after, self.stop = sleep, every, stall_after, stop
        self.cores = cores()
        self.before, missing = priority()
        self.said = set()
        self.held = None
        self.began = None
        self.paused = 0.0
        self.highest = None
        self.started = 0  # the commands that this session has started
        self.interrupted = None  # the signal that was passed on to a run, once there was one
        for sentence in missing:
            self.once(sentence)

    def once(self, sentence):
        """Says a thing that the guard could not do, and says it once."""
        if sentence not in self.said:
            self.said.add(sentence)
            self.say(sentence)

    def __enter__(self):
        try:
            self.take_lock()
            self.wait_for_the_load()
        except BaseException:
            self.__exit__()
            raise
        self.began = time.monotonic()
        return self

    def __exit__(self, *_):
        if self.held is not None:
            os.close(self.held)
            self.held = None

    def take_lock(self):
        """Holds the lock of the user, and waits for it while another guarded run holds it."""
        waiting = False
        while True:
            self.held, why = try_lock(self.lock)
            if self.held is not None:
                return
            if why != "held":
                self.once(f"the lock cannot be taken ({why}): this run does not wait for another guarded run")
                return
            if not waiting:
                waiting = True
                self.say("another guarded run holds the lock: waiting for it to end")
            self.sleep(self.every)

    def wait_for_the_load(self):
        """Waits while the machine is too busy."""
        began, told = time.monotonic(), None
        while True:
            now = self.read_load()
            if now is None:
                self.once("the load of the machine cannot be read here: the run does not wait for it")
                return
            if not must_wait(now, self.cores):
                if told is not None:
                    self.say(f"the load is {now:.1f}: the run starts after {time.monotonic() - began:.0f} s of waiting")
                return
            if told is None or time.monotonic() - told >= REPEAT:
                told = time.monotonic()
                self.say(f"the load is {now:.1f}, above half of the {self.cores} cores: waiting for it to fall")
            self.sleep(self.every)

    def degrees(self, paused=False):
        """Reads the temperature, and keeps the highest."""
        now = self.read_temperature()
        if now is None and paused:
            self.once("the temperature cannot be read just now: the run waits until it can be")
        elif now is None:
            self.once("no sensor of the processor can be read here: the run is not paused for heat")
        elif self.highest is None or now > self.highest:
            self.highest = now
        return now

    def run(self, command, cwd=None, env=None):
        """Runs one command under the rules of the guard, and returns its exit code.

        An interrupt, a request to end, a hang-up and a quit reach the command, and the
        guard waits for the command to end. `interrupted` then holds the signal, and the
        session starts nothing more: what follows is for the caller to decide. A stop from
        the keyboard stops the command and then the guard, and both go on together.
        """
        if self.interrupted is not None:
            return 128 + self.interrupted
        environment = dict(self.environment if env is None else env)
        environment[MARK] = "1"
        for variable in LIMITED:
            environment[variable] = str(jobs(self.cores, environment.get(variable)))

        waiting, told = False, 0.0
        while True:
            now = self.degrees(waiting)
            asked = heat(now, waiting, self.pause_at, self.resume_at)
            if asked == "pause":
                waiting, told = True, time.monotonic()
                self.say(f"the processor is at {now:.0f} °C: the run starts when it is under {self.resume_at:.0f} °C")
            elif asked == "go on" or not waiting:
                break
            elif now is not None and time.monotonic() - told >= REPEAT:
                told = time.monotonic()
                self.say(f"the processor is at {now:.0f} °C: the run still waits for it to be under {self.resume_at:.0f} °C")
            began = time.monotonic()
            self.sleep(self.every)
            self.paused += time.monotonic() - began

        if not os.path.dirname(command[0]) and shutil.which(command[0], path=environment.get("PATH")) is None:
            self.say(f"`{command[0]}` cannot be started: no such program is on the path")
            return 127
        options = {"process_group": 0} if POSIX else {"creationflags": subprocess.IDLE_PRIORITY_CLASS}
        state = {"group": None, "paused_since": None, "passed": False, "quiet_since": time.monotonic(), "told": 0.0}
        kept = self.pass_signals_on(state)
        try:
            try:
                process = subprocess.Popen([*self.before, *command], cwd=cwd, env=environment, stdin=subprocess.DEVNULL, **options)
            except OSError as error:
                self.say(f"`{command[0]}` cannot be started: {error}")
                return 127
            self.started += 1
            if POSIX:
                state["group"] = process.pid
                if self.interrupted is not None and not state["passed"]:
                    # The signal came while the command was being started.
                    self.pass_on(state, self.interrupted)
            return exit_code(self.watch(process, state))
        finally:
            for number, handler in kept.items():
                signal.signal(number, handler)

    def pass_signals_on(self, state):
        """Lets the signals that end or stop a program reach the run in place of the guard.

        A signal that was ignored where the guard was started stays ignored, for the guard
        and so for the command. Returns what the signals did before, to be put back when
        the run has ended.
        """
        kept = {}
        if not POSIX:
            return kept

        def signalled(number, _frame):
            self.interrupted = number
            self.pass_on(state, number)

        def stopped(_number, _frame):
            self.stop_with(state)

        ending = (signal.SIGINT, signal.SIGTERM, signal.SIGHUP, signal.SIGQUIT)
        for number, handler in (*((number, signalled) for number in ending), (signal.SIGTSTP, stopped)):
            try:
                if signal.getsignal(number) == signal.SIG_IGN:
                    continue
                kept[number] = signal.signal(number, handler)
            except ValueError:
                pass  # Not in the main thread: the signal keeps what it does.
        return kept

    @staticmethod
    def pass_on(state, number):
        """Gives a signal to the processes of a run.

        It also lets them go, whether the guard has stopped them or not: a stopped process
        does not see a signal, and this can be called at any moment of a pause.
        """
        if state["group"] is None:
            return
        state["passed"] = True
        try:
            os.killpg(state["group"], number)
            os.killpg(state["group"], signal.SIGCONT)
        except OSError:
            pass  # The run has ended.

    def stop_with(self, state):
        """Answers a stop from the keyboard: the run is stopped, then the guard, and both go on together.

        Without this the guard alone would stop, and the run would go on with nobody
        reading the temperature.
        """
        group = state["group"]
        if group is not None:
            try:
                os.killpg(group, signal.SIGSTOP)
            except OSError:
                pass  # The run has ended.
        self.stop()
        # Here the guard goes on. The time it stood still was no stall of the run.
        state["quiet_since"] = time.monotonic()
        if group is not None and state["paused_since"] is None:
            try:
                os.killpg(group, signal.SIGCONT)
            except OSError:
                pass  # The run has ended.

    def let_go(self, state, now):
        """Ends a pause: the processes of the run go on, and the time of the pause is kept."""
        if state["paused_since"] is None:
            return
        self.paused += now - state["paused_since"]
        state["paused_since"] = None
        try:
            os.killpg(state["group"], signal.SIGCONT)
        except OSError:
            pass  # The run has ended.

    def watch(self, process, state):
        """Waits for a run to end; pauses it for heat, and names it when it stalls."""
        group = state["group"]
        if group is None:
            self.once("this system gives the guard no way to pause a run or to see a stall: the run goes on as it is")
        used, named, reading = None, False, 0
        state["quiet_since"] = time.monotonic()
        try:
            while True:
                try:
                    return process.wait(timeout=self.every)
                except subprocess.TimeoutExpired:
                    pass
                except KeyboardInterrupt:
                    # Only where the guard cannot pass a signal on. There the system gave
                    # the interrupt to the command as well, and the guard waits for it.
                    self.interrupted = signal.SIGINT
                    return process.wait()
                now = time.monotonic()
                if self.interrupted is not None:
                    # The run is ending: it is not held back any more, and not measured.
                    self.let_go(state, now)
                    continue
                paused = state["paused_since"] is not None
                degrees = self.degrees(paused)
                if group is None:
                    continue
                asked = heat(degrees, paused, self.pause_at, self.resume_at)
                if asked == "pause":
                    try:
                        os.killpg(group, signal.SIGSTOP)
                    except OSError:
                        continue  # The run has ended.
                    state["paused_since"], state["told"] = now, now
                    self.say(f"the processor is at {self.pause_at:.0f} °C or above: the run is paused until it is under {self.resume_at:.0f} °C")
                    if self.interrupted is not None:
                        self.let_go(state, time.monotonic())  # An interrupt came in between.
                elif asked == "go on":
                    self.say(f"the run goes on after {now - state['paused_since']:.0f} s of pause")
                    self.let_go(state, now)
                    state["quiet_since"] = now
                elif paused and degrees is not None and now - state["told"] >= REPEAT:
                    state["told"] = now
                    self.say(f"the processor is at {degrees:.0f} °C: the run stays paused until it is under {self.resume_at:.0f} °C")
                reading += 1
                if state["paused_since"] is not None or reading % 6:
                    continue
                now_used = self.read_processor_time(group)
                if now_used is None:
                    self.once("the processor time of the run cannot be read here: a stall would not be seen")
                elif now_used != used:
                    used, named = now_used, False
                    state["quiet_since"] = now
                elif not named and stalls(used, now_used, now - state["quiet_since"], self.stall_after):
                    named = True
                    self.say(
                        f"the run has used no processor time for {now - state['quiet_since']:.0f} s, and may have stalled. "
                        f"Its process group is {group}. The guard does not end it: that is yours to decide"
                    )
        finally:
            self.let_go(state, time.monotonic())

    def cost(self):
        """The sentence that says what the work of this session cost."""
        return cost_of(time.monotonic() - (self.began or time.monotonic()), self.paused, self.highest)


def say(sentence):
    """One line of the guard, apart from what the command prints."""
    try:
        print(f"heavy: {sentence}", file=sys.stderr, flush=True)
    except OSError:
        pass  # Nobody is there to read it, as after a hang-up. The run is what matters.


def usage():
    print("usage: python3 -B tools/heavy.py -- COMMAND…", file=sys.stderr)
    print(file=sys.stderr)
    print("Runs the command at the lowest priority, on at most half of the cores, one guarded", file=sys.stderr)
    print("run at a time, and pauses it while the processor is too hot. A lower limit:", file=sys.stderr)
    print(f"  {PAUSE_VARIABLE}=80 {RESUME_VARIABLE}=65 python3 -B tools/heavy.py -- COMMAND…", file=sys.stderr)
    return 2


def main(arguments):
    if arguments[:1] != ["--"] or len(arguments) < 2:
        return usage()
    command = arguments[1:]
    if inside_a_guarded_run(os.environ):
        say("this is inside a guarded run: the command runs as it is")
        try:
            return exit_code(subprocess.run(command, check=False).returncode)
        except OSError as error:
            say(f"`{command[0]}` cannot be started: {error}")
            return 127
        except KeyboardInterrupt:
            end_by(signal.SIGINT)
    if os.environ.get(MARK):
        say("the mark of a guarded run is set, and no guarded run holds the lock: the mark is a leftover, and this run is guarded")
    try:
        session = Session(say)
    except Refused as refusal:
        say(f"{refusal}. The command was not started")
        return 2
    try:
        with session:
            code = session.run(command)
            say(session.cost())
    except KeyboardInterrupt:
        say("interrupted" if session.started else "interrupted while it waited: the command was not started")
        end_by(signal.SIGINT)
    if session.interrupted is not None:
        end_by(session.interrupted)
    return code


if __name__ == "__main__":
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(errors="backslashreplace")  # No character ends the guard for want of an encoding.
    sys.exit(main(sys.argv[1:]))
