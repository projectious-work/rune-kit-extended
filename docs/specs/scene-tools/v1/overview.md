# scene-tools: overview (feature, v1)

Non-normative. Requirements (`SCL-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users move, cut and measure objects and see glTF models that the host provides (roadmap F-119).

## Scope and non-goals

The module `tools`, the tools of `SceneView3`, and reading of glTF 2.0.

**Non-goals:** turning and scaling by hand, filled cuts, angles and areas, writing files, pictures, bones, animations, compressed meshes.

## Success criteria

- Distance and cut are found without help on the page 3D scene.
- Each cut of a file and thousands of changed files end with an error or a result, never with a crash.

## Assumptions and dependencies

- `scene-views` draws; the camera is the one from there.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Reading glTF ourselves | the crate `gltf` | it reads files and pictures by itself and has no limits for the result |
| Three arrows | free moving | in a picture free moving has no clear depth |
| A cut without a filled face | computing the face | the meshes would have to be closed |

## Risks

| Risk | Level | Response |
|---|---|---|
| Files use parts that are not supported | medium | they are named; a required extension is refused |

## Open points

None beyond `scene-trial`.

## Release and rollback

New items; nothing existing changes. They are taken back by a release without them.
