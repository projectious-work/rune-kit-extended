# particles: overview (feature, v1)

Non-normative. Requirements (`SPK-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers show fire, smoke, rain and splinters in flat and in solid worlds (roadmap F-157).

## Scope and non-goals

The module `particles`: emitters, bursts and flows, and the look of each particle at a time.

**Non-goals:** particles that hit something, particles that act on each other, and movement on the graphics card.

## Success criteria

- A replay shows the same particles.
- The picture at a time is the same for every rate of frames.

## Assumptions and dependencies

- Chance comes from `headless-simulation`. `scene-light` draws particles of flat worlds.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The place as a function of time | small steps | a slow window shows the same picture, and a view between two steps is free |
| One type for flat and solid worlds | two modules | the rules are the same |

## Risks

| Risk | Level | Response |
|---|---|---|
| Many particles cost time on the processor | medium | A limit of 100,000 and the oldest make room |

## Open points

None.

## Release and rollback

A new option that is off by default. It is taken back by a release without it.
