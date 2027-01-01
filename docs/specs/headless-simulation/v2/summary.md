# Run a simulation in fixed steps, repeat it exactly and go back in it

## In short

Developers write the rules of a small world, such as parcels in a depot. The package runs them step by step, with pause, single step and speed, and records what happened. The same start and the same commands give the same run again, on a server or in a test, without a window. New: a run can go back to an earlier moment and go on from there in another way.

## What changes

| Topic | Before | After |
|---|---|---|
| A mistake in a run | Start again | Go back to any step that is kept, and do something else |
| Watching a repeated run | Forward only | Back and forward |
| What is recorded after going back | Not possible | Only the run as it went on |
| Threads | Never | Never, unless the option for several processor cores is on |

## What it looks like

The model that counts parcels keeps a moment every 50 steps and goes back to step 720:

```rust
let mut moments = Moments::new(50, 100);
for _ in 0..1000 {
    depot.run(1);
    moments.note(&depot);
}
moments.go_to(&mut depot, 720)?;
assert_eq!(depot.latest().tick, 720);
```

This package draws nothing. The digital twin, the game and the playground show it at work.

## What you decide

| Point | What it means |
|---|---|
| The application says how much time has passed | The package reads no clock, so that a test takes milliseconds and not minutes. |
| Slow computers fall behind instead of skipping | Time that cannot be computed is dropped and counted; no step gets longer. |
| The model must be able to copy itself | Going back uses copies. The application chooses how many it keeps. |
| Equal means: same build on the same kind of computer | Between different computers the package promises nothing. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that simulate already | Nothing. |
| Applications that want to go back | Make the model able to copy itself, and keep moments after each call. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The same start and the same commands give the same run. | `HDS-010`, `HDS-020` |
| After going back, the run is as if the later steps had never been. | `HDS-050` |
| If a repeated run differs, the package names the first step. | `HDS-021` |
| A recording from outside cannot crash or flood the application. | `HDS-023`, `HDS-024` |
| An application without simulation gets none of it. | `HDS-041` |

## The contract in prose

The host gives a model: how one step changes it, what the views see, and which numbers make up its fingerprint. It then hands over real time. The clock divides it into steps of one length and keeps the rest for the next time.

Commands wait for the next step and are recorded with its number. A repeated run takes them from the recording and refuses others. After each step the views get a snapshot with the number of the step, the simulated time and the state; older snapshots stay valid while somebody holds them.

Random numbers come from one stream for each purpose, so that a new use of chance in one place does not change all others.

A moment is a copy of the model with its random numbers and waiting commands. Going back puts it in place and forgets the steps after it. To reach a step between two moments, the run takes the earlier one and repeats the recorded commands up to that step.
