# charts-3d: overview (feature, v1)

Non-normative. Requirements (`CHT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users turn surfaces and point clouds and read their values (roadmap F-106).

## Scope and non-goals

The module `chart` with `Chart3`, and `SceneView3::chart`.

**Non-goals:** bars, lines and ribbons in three dimensions, isolines, time as a fourth axis, export; the chart views of the crate stay in two dimensions.

## Success criteria

- Users name the highest place of a surface with its three numbers, by pointer and by keyboard.

## Assumptions and dependencies

- `scene-views` draws and turns; the chart is a scene with lines and texts.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| A chart as a scene | an own view | turning, list, touch and drawing are the same |
| Two kinds | bars and pies in three dimensions | they distort sizes and hide values |
| Texts of the axes as elements | text in the scene | always upright, sharp and in the type of the theme |

## Risks

| Risk | Level | Response |
|---|---|---|
| People misread depth | medium | numbers below the chart and in the list |

## Open points

None beyond `scene-trial`.

## Release and rollback

New items; nothing existing changes. They are taken back by a release without them.
