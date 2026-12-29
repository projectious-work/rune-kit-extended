# purposeful-motion: overview (feature, v1)

Non-normative. Requirements (`MOT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can follow what changes on the screen: what came, what left, what belongs to a line and where a card went (roadmap F-118).

## Scope and non-goals

Four movements for any element, in `view.patterns` (feature `patterns`). Rune moves the elements; this feature gives the movements names,
and takes their values from the design layer, so that a theme changes them for all components.

**Non-goals:** decoration, such as confetti or shimmering borders; movements that repeat; page transitions with shared elements.

## Success criteria

- New components take these movements, so that they share their durations and a theme changes them in one place. Components from
  before this feature change with their next version.
- With reduced motion nothing slides or grows.

## Assumptions and dependencies

- Rune replaces movement by a short fade or nothing when reduced motion is asked for; tests check it.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Four movements with a purpose each | a toolbox of effects | effects without a purpose distract, and every application would look different |
| Curves from the design layer | the springs that Rune uses by default | a theme such as projectious.work brings its own durations and curves |
| Leaving is faster than coming | both the same | what leaves is no longer of interest |

## Risks

| Risk | Level | Response |
|---|---|---|
| Movements slow down large lists | low | rows of the grid do not use them |
| A focus inside a part that closes gets lost | medium | the caller knows the control and moves the focus there; the documentation says so |

## Open points

None.

## Release and rollback

Nothing existing changes. The feature is taken back by a release without it.
