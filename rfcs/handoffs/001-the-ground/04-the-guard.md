# Unit 001/04 — The guard for heavy runs

| | |
|---|---|
| **RFC** | [RFC 001](../../accepted/001-the-ground.md), sections 6.3 and 7.10. |
| **Requirements** | PU-8. |
| **Depends on** | 001/03. |

## Purpose

`tools/heavy.py`, which runs a command so that it does not take the whole machine: at the lowest priority, on half of the cores, one at a time, and paused while the processor is hot.

## Change scope

Created: `tools/heavy.py`, `tools/tests/test_heavy.py`. Changed: `tools/gate.py`, where `prepush` calls the guard.

## What to build

**The call.** `python3 -B tools/heavy.py -- COMMAND…`. Its exit code is the command's. Without a command it prints how it is called and ends with 2.

**The rules** are those of section 7.10. Each decision is a function of numbers, so that a test needs nothing heavy:

| Decision | Function of |
|---|---|
| How many jobs and test threads | the number of cores, and a value that is already set: half of the cores, at least one, and never more than what is set |
| Whether to wait before the start | the load average and the number of cores |
| Whether to pause, to go on, or to change nothing | the temperature, whether the run is paused now, and the two limits |
| Which limits hold | the defaults of 85 and 70, and the environment variables `REGN_HEAVY_PAUSE_AT` and `REGN_HEAVY_RESUME_AT`: a lower value is taken, a higher one is refused with a sentence, and so is a pause limit that is not above the limit to go on |
| Whether the run stalls | the processor time that the run has used, read at two moments, and the time between them |

**The run.** The command starts in a process group of its own, and gets no input. The guard holds a lock for the user for the time of the run, and waits for it with a sentence when another guarded run holds it. It reads the temperature every five seconds. It prints one line when it waits, pauses, goes on, or finds a stall. At the end it prints the cost: the duration, the time paused, and the highest temperature.

**The session.** The guard is also a module for the gate script. A session takes the lock and waits for the machine once, runs any number of commands under the rules, and gives the cost of all of them. The command line is a session with one command. `prepush` opens one session for `lint`, `test` and `proof`, so that no step waits for the load that the step before it left behind.

**The mark.** The guard sets `REGN_HEAVY=1` for what it starts. A guard that finds it set runs its command as it is, and says so in one line.

**Where the system gives less.** On Linux: `nice`, `ionice` where the program exists, the load average, the sensors under `/sys`, signals to the process group, processor time from `/proc`. Elsewhere the guard does what the system allows, and says once what it could not do. It never fails a run because a sensor is missing.

**An interrupt** from the keyboard reaches the command, and the guard waits for it to end. A paused run is let go, so that it sees the signal. A request to end is passed on in the same way. The guard then ends as the signal would have ended it. A session that passed a signal on keeps its number and starts nothing more; the gate script reads it, says that it was interrupted, runs no further step, and ends in the same way.

## Tests

`tools/tests/test_heavy.py`, each rule as a function: the cores for 1, 2, 3 and 32, with and without a value that is set; the wait at, below and above half; the pause at 85, the hold between 70 and 85, the going on below 70; a lower limit taken and a higher one refused; a stall after five minutes and none before. The tests that start a command start a small one, and give the session its own lock, a quiet machine and the temperatures that the test needs: the exit code and the cost; a pause and its end; a start that waits for heat, for the load, and for another guarded run; a stall that is named and not ended; an interrupt that reaches a running command and a paused one, after which the session starts nothing. A command of a test ends when the test lets it, so that no test depends on how fast the machine is. *holds: PU-8.*

The gate `proof` runs them.

## Documentation

`docs/src/project/development.md`: how a heavy run is started, what the guard prints, and the two variables.

## Not allowed

- Ending a run for heat, or for a stall. The guard reports, and the person decides.
- A limit that can be raised.

## Known risks

Pausing by stopping the process group was not tried with cargo on macOS or Windows. On Windows there is no such signal: the guard says so and does not pause.

## Acceptance criteria

1. The tests pass, through `proof`.
2. One guarded run of `gate.py test` on Linux prints its cost.
3. `prepush` runs its heavy steps through the guard, and a guard inside a guard does not wait for itself.

## Evidence to bring back

The run of criterion 2 with its three numbers; the run of criterion 3.

## Corrected after the reading of the whole

On 2026-12-29 RFC 001 was changed after the reading of units 01 to 06 (the handoff's section 7). Where this unit says otherwise, the RFC holds, in its section 7.10:

- **A hang-up and a quit reach the command** as an interrupt does. A signal that was ignored where the guard was started stays ignored.
- **A stop from the keyboard stops the run with the guard**, and both go on together.
- **The mark is believed only while a guarded run holds the lock.**
- **A lock that cannot be taken for another reason than being held is not waited for:** the guard says so and runs.
- **A reading that fails during a pause changes nothing**, and a pause or a wait that lasts is said again every five minutes.
- **What a guard that is killed outright leaves behind** is stated, and was measured on Linux.

## Corrected after the second reading

On 2026-12-29 RFC 001 was changed again, after a second reading of the corrections (the handoff's section 7). Where this unit says otherwise, the RFC holds, in its section 7.10:

- **The lowest priority is niceness 19, and not `nice -n 19`:** `nice` adds to what it finds, so the guard asks for the difference. It reads the niceness of the run afterwards, and says so once where it is another.
- **The mark names its run**, and so does the file of the lock. It is believed only where the two agree: a leftover mark is no longer believed while another guarded run holds the lock.
- **A sentence that the guard cannot say ends neither the guard nor the run.** A pause is said again every five minutes with a reading or without one.
- **A stop from the keyboard** that comes while the command is being started is kept until the run can be stopped with the guard, and a pause for heat is written down before the run is stopped.
- **The guard of `prepush` is switched off where `CI` holds `true`**, and by no other text.
