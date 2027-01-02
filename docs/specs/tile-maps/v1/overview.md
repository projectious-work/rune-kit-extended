# tile-maps: overview (feature, v1)

Non-normative. Requirements (`TLM-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers build worlds from tiles and read maps that were drawn with the editor Tiled (roadmap F-157).

## Scope and non-goals

The modules `tiles` and, with the feature `tiled`, the reader for Tiled's JSON files.

**Non-goals:** an own editor, maps without end, six-sided and slanted cells, compressed layers, tilesets in files of their own, and animated tiles.

## Success criteria

- A map from Tiled shows, blocks and lets light through as its author meant it.
- A file with something that is not supported says what it is.

## Assumptions and dependencies

- Ways come from `pathfinding`, bodies from `physics`, and pictures from `scene-light`. The host reads files.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Cells in the form of Tiled | an own form | layers pass from the file to the scene without a change |
| Rectangles for bodies | one body for each tile | fewer bodies, and nothing catches on the seams |
| Own reader for the common form | the crate `tiled` | it reads files by itself and brings XML and compression along |

## Risks

| Risk | Level | Response |
|---|---|---|
| People save maps in a form that is not read | medium | The error names the setting in Tiled |

## Open points

None.

## Release and rollback

A new option that is off by default. It is taken back by a release without it.
