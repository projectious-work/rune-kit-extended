# lit-scenes: overview (feature, v1)

Non-normative. Requirements (`LSC-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users see scenes with pictures on their bodies, sun, lamps and shadows, so that a place looks like a place and not like a drawing (F-156).

## Scope and non-goals

The package `rune-kit-extended-scene`: materials, places in pictures and colors at corners, one sun, up to 256 lamps and spots, shadows, sky, haze and sprites that face the camera.

**Non-goals:** mirrors of other bodies, light that bounces between bodies, soft shadows of large lamps, water, an editor for materials. Sorting out what does not show and simpler forms for distant bodies are the topic of `scene-speed` (F-161).

## Success criteria

- A scene without light of its own looks as before, to the pixel.
- The figures in the section Quality are met on the reference desktop.
- The same scene shows on macOS, Windows, Linux and in a browser with WebGPU.

## Assumptions and dependencies

- `scene-views@v1` stays as it is; everything here is added to it.
- Rune's translator for shaders and its device; one revision of Rune for all packages.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Light is opt-in by `Lighting` | light for every scene | plans, twins and charts stay even and readable |
| Lamps sorted into 2,304 parts of the view | a second pass over stored surfaces | smooth edges by several samples stay, and see-through bodies get the same light |
| Lists in textures and uniforms | storage buffers and compute shaders | they work on every GPU that Rune reaches |
| Three shadow pictures for the sun, twelve for lamps | one large picture | shadows are fine near the camera, and the memory has an upper limit |
| Directions of pictures from the screen | a direction for each corner | files and hosts need not give more data |

## Risks

| Risk | Level | Response |
|---|---|---|
| The colors differ between GPUs | low | tests look at brightness with room; pictures are compared by people |
| Many lamps with shadows cost time | medium | at most twelve shadow pictures; each is computed anew only if something changed |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Are the figures of the section Quality met on the reference desktop? | Bernhard, by running `scene-speed` on the Mac | Before the contract is frozen |

## Release and rollback

Additions to a package that is not released yet. They are taken back by a release without them.
