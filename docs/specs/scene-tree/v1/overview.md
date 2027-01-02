# scene-tree: overview (feature, v1)

Non-normative. Requirements (`STG-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers say what belongs together in a world, such as the wheels to a car, and move it as one (roadmap F-155).

## Scope and non-goals

The module `tree`: nodes with a name, a place and data of the host, in two and three dimensions, and frames of them for views.

**Non-goals:** drawing, meshes and materials, scripts at nodes, an editor, an entity library.

## Success criteria

- A figure gets into a car, rides with it and gets out without a jump.
- The renderer and the building blocks of the engine read the same frame.

## Assumptions and dependencies

- The tree belongs to the model of `headless-simulation`; views read frames only.
- `libm` for sine and arc tangent, so that all platforms compute the same.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The host gives the type of the data | fixed kinds of nodes as in Godot | the tree needs to know nothing of meshes, lights or sounds |
| Identities with a generation | references between nodes | a tree can be copied and stored, and an old identity is noticed |
| Nothing to refresh | marks for what has changed | a forgotten refresh is a common mistake; a frame is quick enough |
| Places as point, turn and size | a free matrix | turns can be blended and stay free of errors that add up |

## Risks

| Risk | Level | Response |
|---|---|---|
| Uneven sizes above a turned node would shear | low | `hand_to` and `follow` take the nearest place without shear |
| Very large trees | medium | limit of nodes; large worlds come in parts |

## Open points

None.

## Release and rollback

A new option that is off by default. It is taken back by a release without it.
