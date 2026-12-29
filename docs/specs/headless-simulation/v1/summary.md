# Run a simulation in fixed steps and repeat it exactly

## In short

Developers write the rules of a small world, such as parcels in a depot. The package runs them step by step, with pause, single step and speed, and records what happened. The same start and the same commands give the same run again, on a server or in a test, without a window.

## What changes

| Topic | Before | After |
|---|---|---|
| Simulated time | Each application builds its own | One clock with steps of one length, pause, single step and speed |
| Repeating a run | Not possible | From the seed and the list of commands, checked step by step |
| What views read | The running state itself | A finished picture of one step that nobody can change |

## What it looks like

A small model that counts parcels runs for 1,000 steps and is repeated from its recording:

```rust
let settings = Settings::new(Duration::from_millis(10))?.seed(7);
let mut depot = Simulation::new(Depot { parcels: 0 }, settings);
depot.run(1000);

let mut again = Simulation::replay(Depot { parcels: 0 }, depot.recording().clone())?;
again.run(1000);
assert_eq!(again.latest().state, depot.latest().state);
```

This package draws nothing. The digital twin and the game show it at work.

## What you decide

| Point | What it means |
|---|---|
| The application says how much time has passed | The package reads no clock, so that a test takes milliseconds and not minutes. |
| Slow computers fall behind instead of skipping | Time that cannot be computed is dropped and counted; no step gets longer. |
| Equal means: same build on the same kind of computer | Between different computers the package promises nothing. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that simulate | Write the model, hand over real time, and store recordings themselves. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The same start and the same commands give the same run. | `HDS-010`, `HDS-020` |
| If a repeated run differs, the package names the first step. | `HDS-021` |
| A recording from outside cannot crash or flood the application. | `HDS-023`, `HDS-024` |
| An application without simulation gets none of it. | `HDS-041` |

## The contract in prose

The host gives a model: how one step changes it, what the views see, and which numbers make up its fingerprint. It then hands over real time. The clock divides it into steps of one length and keeps the rest for the next time.

Commands wait for the next step and are recorded with its number. A repeated run takes them from the recording and refuses others. After each step the views get a snapshot with the number of the step, the simulated time and the state; older snapshots stay valid while somebody holds them.

Random numbers come from one stream for each purpose, so that a new use of chance in one place does not change all others.
