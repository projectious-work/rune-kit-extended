# headless-simulation: requirements (feature, v2)

Normative, *EARS* style. IDs `HDS-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Clock

- **HDS-001** The clock SHALL divide the real time that the host gives into steps of one length and SHALL keep the
  rest for the next call. A step SHALL last from 1 microsecond to 24 hours.
- **HDS-003** One call SHALL count at most `MAX_FRAME` of real time and SHALL ask for at most `max_steps` steps. Time
  beyond that SHALL be dropped, and `Advance` SHALL name it.
- **HDS-004** While the clock is paused, time SHALL stand still. A single step SHALL be computed at the next call. A
  new simulation SHALL be paused.
- **HDS-005** The speed SHALL change how many steps are computed, never how long a step lasts.
- **HDS-006** Simulated time SHALL never overflow; it SHALL stop at its largest value.

## Runs

- **HDS-010** Two runs with the same model, seed, step and commands SHALL give the same fingerprint at every step,
  with the same build on the same platform.
- **HDS-011** How the real time is divided into frames SHALL NOT change any step.
- **HDS-012** After each step the simulation SHALL offer a snapshot with its number, time, fingerprint and state. A
  snapshot SHALL NOT change afterwards, and the one before it SHALL stay available.
- **HDS-013** Pause, single step and speed of a simulation SHALL follow its clock. `run` SHALL compute steps without
  real time.

## Recording and replay

- **HDS-020** A simulation SHALL record its seed, the length of its steps, each command with its step, and the
  fingerprint of each step. A replay SHALL take the commands from there and end with it.
- **HDS-021** IF a step of a replay has another fingerprint, THEN `diverged` SHALL give the number of the first such
  step.
- **HDS-022** The fingerprint SHALL tell apart numbers that differ in one bit and texts that are divided differently.
- **HDS-023** IF a recording holds more commands or steps than `Limits` allows, THEN a new command SHALL be refused
  and nothing more SHALL be recorded. While replaying, commands SHALL be refused with `replaying`.
- **HDS-024** A recording from outside SHALL be checked before it is used: its version, its limits, the length of its
  steps and the order of its commands.

## Going back

- **HDS-050** WHEN a run goes back to a moment, its model, random numbers, waiting commands and step SHALL be those of
  that moment, and the recording SHALL end there. What then happens SHALL be recorded as if the later steps had never been.
- **HDS-051** `Moments` SHALL keep one moment in every so many steps and no more than its largest number, the earliest
  going first. `go_to` SHALL lead to any step from the earliest kept moment to the present one, and never
  to steps that the run left when it went back.
- **HDS-052** A replay SHALL go back and forward and SHALL keep its recording.
- **HDS-053** IF a moment does not belong to the run, THEN it SHALL be refused with `unknown_moment`, and the run SHALL
  stay as it was.
- **HDS-054** IF a step that is computed again gives another fingerprint, THEN `go_to` SHALL give `diverged` with its
  number.

## Chance

- **HDS-030** Each purpose SHALL have a stream of random numbers of its own, made from the seed and its name.
- **HDS-031** A number SHALL lie in the range that was asked for. An empty or impossible range SHALL give its start,
  never a panic.

## Package

- **HDS-040** A simulation whose model can move between threads SHALL be able to move too. The package SHALL start no
  thread, except in the steps of the physics with the option `physics-threads`.
- **HDS-041** The package SHALL depend on no crate of the Rune repository and not on `rune-kit-extended`. Options
  SHALL be off by default.

## Quality

- **Reliability (faultlessness):** 0 steps differ between a run and its replay (`HDS-020`).
- **Reliability (recoverability):** 0 steps differ after going back (`HDS-050`).
- **Performance efficiency (time behaviour):** the work of one call has an upper limit (`HDS-003`).
- **Portability (installability):** 0 packages of Rune in the dependency tree (`HDS-041`).

## Security and data

Recordings and commands come from the host or from a file, so they are untrusted. *Tampering:* `HDS-024` checks them, `HDS-021` finds a changed one. *Denial of service:* `HDS-003`, `HDS-023` and `HDS-051` bound time and memory. Errors name the kind of the problem and no content. The random numbers are not fit for secrets.
