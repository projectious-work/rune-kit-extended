# soft-bodies: overview (feature, v1)

Non-normative. Requirements (`SFT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Ropes, cloth and things that give way move in the same world as the rigid bodies (roadmap F-158).

## Scope and non-goals

Soft bodies in the worlds of two and three dimensions of the package `rune-kit-extended-sim`.

**Non-goals:** liquids, smoke, hair, meshes of the host as soft bodies, clothes on figures, cutting along a line that the host gives, drawing.

## Success criteria

- A flag, a rope with a load, a cushion, a balloon and a sheet that tears run together on the page Soft bodies.
- 400 points take less than 5 ms a step on a processor of a server with four cores. Measured there: 121 points 0.7 ms, 441 points 2.2 ms, 1,681 points 11 ms, 5,041 points 30 ms.
- The page Soft bodies runs at 60 frames a second on the reference desktop and in a browser on it. Proof: measurement on the Mac, outstanding.

## Assumptions and dependencies

- `physics` gives the world, its step and its identities. Rapier 0.36 computes soft bodies in the same solver.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Soft bodies of Rapier | a solver of our own | both kinds push each other correctly, and nothing new has to be kept |
| Four forms with a spacing | free meshes | the spacing bounds the cost, and a form cannot be broken |
| Cloth bends thirty times more easily than it stretches | one stiffness for both | with one it stood upright like a board |

## Risks

| Risk | Level | Response |
|---|---|---|
| Large cloth is too slow | medium | the limit counts points; the documentation names the measured times |
| Cloth folds through itself | medium | it is named; a smaller spacing helps |

## Open points

None.

## Release and rollback

New items behind the existing options `physics-2d` and `physics-3d`; nothing existing changes. They are taken back by a release without them.
