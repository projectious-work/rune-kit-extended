# physics: overview (feature, v1)

Non-normative. Requirements (`PHY-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers add 2D or 3D physics to a simulation as an option (roadmap F-52).

## Scope and non-goals

The modules `physics::d2` and `physics::d3` with the same names for bodies, shapes, contacts and searches.

**Non-goals:** joints, vehicles, cloth, fluids, triangle meshes as bodies, a physics editor, types of the physics library in our interface.

## Success criteria

- A ball that falls comes to rest on the floor within 2 millimeters.
- A run with 600 steps of physics repeats with the same fingerprint.

## Assumptions and dependencies

- Rapier 0.36 with `enhanced-determinism` and without its SIMD and parallel features.
- Steps come from `headless-simulation`.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Rapier | an own solver; Box2D and Bullet | pure Rust, permissive license, two and three dimensions, repeatable; the others need C++ |
| One interface for both dimensions | two interfaces | what one learns for one holds for the other |
| Our own types in front | passing on those of Rapier | a new version of Rapier does not break hosts |

## Risks

| Risk | Level | Response |
|---|---|---|
| A new version of Rapier changes results | medium | the version is pinned in the lock file; recordings carry fingerprints |
| Large worlds take longer than a step | medium | limit of bodies; `max_steps` of the clock |

## Open points

None.

## Release and rollback

Two new options that are off by default. They are taken back by a release without them.
