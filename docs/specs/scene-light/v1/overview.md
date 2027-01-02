# scene-light: overview (feature, v1)

Non-normative. Requirements (`SLT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers light flat scenes with lamps that throw shadows, and show tile maps and particles in them (roadmap F-157).

## Scope and non-goals

`Lighting` for `Scene2`, the figures `Tiles` and `Sparks`, and the page Cave of the example.

**Non-goals:** light in solid scenes, soft shadows, light that bounces, and height maps for figures.

## Success criteria

- Shadows agree with the line of sight.
- A scene looks the same with and without a graphics card.
- Scenes without lamps look and cost as before.

## Assumptions and dependencies

- Extends `scene-views`. Maps come from `tile-maps` and particles from `particles`, but only as plain numbers: the package does not depend on them.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Shadows from the outlines, computed on the processor | shadow maps on the graphics card | exact edges, the same picture without a graphics card, and few lamps are usual |
| A picture of the light that all figures look up | light for each figure | the cost of a figure does not grow with the number of lamps |
| The first opaque tile on the way is lit | the light ends at its edge | walls would be black |
| Lamps that add up to more than white are scaled | each color is cut off at its end | orange would turn green |

## Risks

| Risk | Level | Response |
|---|---|---|
| Many lamps with many edges cost time | medium | 256 lamps, 4,096 edges for each; those further away are left out |
| Crossing outlines give a wrong edge | low | The nearest edge wins; the error is smaller than one part of the circle |

## Open points

None.

## Release and rollback

The new fields of an object are off by default. It is taken back by a release without it.
