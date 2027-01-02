# distant-blocks: overview (feature, v1)

Non-normative. Requirements (`VXL-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Thousands of distant objects are drawn as a few meshes of blocks and still look right from afar (roadmap F-158).

## Scope and non-goals

The module `blocks` of `rune-kit-extended-scene`: objects become a grid of cubes, and the grid becomes meshes.

**Non-goals:** choosing the distance (the host does, for example with `large-worlds`), simplifying a single mesh, pictures on surfaces, light from blocks, building with blocks as in a game.

## Success criteria

- From the distance at which a block is smaller than three points of the view, people on the page Large world do not notice the change.
- A part of 150 m with a village or a wood becomes at most 6 meshes, in about 5 ms with blocks of 3 m and 16 ms with blocks of 1.5 m. Measured on one processor core of a server.
- The page Large world runs at 60 frames a second on the reference desktop and in a browser on it. Proof: measurement on the Mac, outstanding.

## Assumptions and dependencies

- `scene-views` draws the meshes. The host computes on a thread of its own if it has many.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Cubes of one size | fewer triangles of each mesh | joins many objects into one, whatever their meshes look like |
| Flat meshes | drawing voxels in a shader | works with the painter that is there, in a browser too |
| The color that covers most wins | mixing colors | tones follow the theme, also when it changes |

## Risks

| Risk | Level | Response |
|---|---|---|
| Thin things grow to the size of a cube or look dotted | medium | it is named; the host leaves out what is too thin |

## Open points

None.

## Release and rollback

New items; nothing existing changes. They are taken back by a release without them.
