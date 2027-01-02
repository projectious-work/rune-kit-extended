# headless-simulation: overview (feature, v2)

Non-normative. Requirements (`HDS-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers run a simulation in fixed steps with pause, speed, snapshots, replay and a way back to earlier moments, and the same inputs give the same result (roadmap F-155).

## Scope and non-goals

The package `rune-kit-extended-sim` without its options: clock, model, snapshots, commands, recording, moments, random streams and fingerprint. Serialization with the feature `serde`.

**Non-goals:** an entity library, running the steps of the model in parallel, a promise of equal results between different platforms, storing recordings.

## Success criteria

- A run of 1,000 steps in a test repeats with the same fingerprint at every step.
- The package builds without Rune, a window and a GPU.

## Assumptions and dependencies

- The model itself uses no clock, no threads except those of the physics, and no random numbers of its own; the documentation says so.
- `realtime-simulation` of the company standards applies.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Fixed steps with a rest | steps as long as a frame | results would depend on the speed of the computer |
| A trait for the model | an entity library | it would bind every host to one library; a host can use one inside its model |
| A fingerprint of 64 bits for each step | comparing whole states | a recording stays small, and the first difference is found without storing states |
| Streams of random numbers by purpose | one stream | a new draw anywhere would change everything after it |
| Copies of the model at some steps | computing backwards; storing each step | no model can be computed backwards, and each step would cost too much memory; repeating at most `every` steps is quick |

## Risks

| Risk | Level | Response |
|---|---|---|
| A model uses hidden input, such as the order of a hash map | medium | `diverged` names the first step that differs |
| A model is large and its copies cost memory | medium | the host chooses how often and how many; the performance document names the cost of a world |
| The fingerprint misses a part of the state | low | the host writes it; the documentation gives an example |

## Open points

None.

## Release and rollback

The new items stand beside those of v1; nothing existing changes. They are taken back by a release without them.
