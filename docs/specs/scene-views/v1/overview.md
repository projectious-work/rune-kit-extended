# scene-views: overview (feature, v1)

Non-normative. Requirements (`SCV-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users pan, zoom and select objects in a 2D scene (F-50), and orbit, select and inspect objects in a 3D scene with a list where 3D cannot be drawn (F-51). The selection is shared with grids, charts and plans.

## Scope and non-goals

The package `rune-kit-extended-scene`: models `flat` and `solid`, the views, cameras, picking, list of objects, texts in English and German, colors for scenes, and the painter for Rune's compositor.

**Non-goals:** an engine, an editor, materials and pictures on bodies, shadows, a drawing of 3D on the processor, more than 64 scenes at once.

## Success criteria

- Users find, choose and name an object with the keyboard alone.
- The page works at a width of 390 points and by touch.
- The figures of `scene-trial` are met on the reference desktop.

## Assumptions and dependencies

- `scene-trial` has to be measured before this contract is frozen (ADR-0008).
- Rune's `EffectRegistry` and its device; one revision of Rune for all packages.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Painting into a picture of its own that is placed in Rune's frame | drawing into Rune's pass | depth and smooth edges stay with the scene, and nothing is painted while nothing changes |
| Shaders of our own | an engine such as Bevy | ADR-0008: a second device and a second event loop |
| Names as elements of Rune | text in the scene | they are sharp, follow the theme and can be read by assistive technology |
| A list with all objects | a hidden description | everybody can use it, also where 3D is missing |
| A name that would lie on another is left out | small or moved names | the list and the pointer still give it |

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune changes its compositor | medium | one module holds everything that touches it; pictures are compared by tests |
| Large scenes are slow on small computers | medium | `scene-trial`; limits; equal bodies are drawn together |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Is it fast enough? The verdict of `scene-trial` | The owner of the library | Before the specification is frozen |

## Release and rollback

A new package; nothing existing changes. It is taken back by a release without it.
