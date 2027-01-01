# physics: overview (feature, v2)

Non-normative. Requirements (`PHY-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers add 2D or 3D physics to a simulation as an option, with everything that moves in a game: joints, figures that walk and vehicles (roadmap F-155).

## Scope and non-goals

The modules `physics::d2` and `physics::d3` with the same names for bodies, forms, contacts, searches, joints and figures, and vehicles in `d3`.

**Non-goals:** cloth and other soft bodies, fluids, meshes that fall, an engineering calculation, a physics editor, types of the physics library in our interface.

## Success criteria

- A ball that falls comes to rest on the floor within 2 millimeters.
- A figure climbs stairs, a car of 1,200 kg drives over a bridge that hangs on hinges, and a wall breaks.
- A run with 600 steps of physics repeats with the same fingerprint.

## Assumptions and dependencies

- Rapier 0.36 with `enhanced-determinism` and without its SIMD features. Its parallel feature is the option `physics-threads`.
- Steps come from `headless-simulation`.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Rapier | an own solver; Box2D and Bullet | pure Rust, permissive license, two and three dimensions, repeatable; the others need C++ |
| One interface for both dimensions | two interfaces | what one learns for one holds for the other |
| Our own types in front | passing on those of Rapier | a new version of Rapier does not break hosts |
| Wheels are rays with springs | wheels that roll as bodies | calmer and cheaper, and good enough on ground |
| A figure is moved and never pushed | a figure as a body that falls | players expect it to do what they press |
| Copies of whole worlds | undoing step by step | the solver cannot run backwards; a copy costs about as much as a step |

## Risks

| Risk | Level | Response |
|---|---|---|
| A new version of Rapier changes results | medium | the version is pinned in the lock file; recordings carry fingerprints |
| A stored world does not fit a later version | medium | it carries a version and is refused; recordings stay readable |
| Large worlds take longer than a step | medium | limit of bodies; `max_steps` of the clock |

## Open points

None.

## Release and rollback

The new items stand beside those of v1, whose names and defaults stay. One new option is off by default. It is taken back by a release without them.
