# tally-and-lens: overview (feature, v1)

Non-normative. Requirements (`TAL-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users see every counted thing as a segment of a ring, look closer at a part of a chart without losing the whole, and read a
third value from the color of a line (roadmap F-140).

## Scope and non-goals

1. **Tally:** one more kind of `SpecialChart`, a ring with one segment for each thing.
2. **Part shown larger and magnifier:** for the plane of `xy-charts@v1`.
3. **Color along a line:** for one series of an XY chart.

**Non-goals:** several parts in one chart; a magnifier over charts without a plane that zooms; shares that are not
counted things, for which the donut exists.

## Comparison with the TikZ and PGFPlots manuals

Patterns and measures were taken from the manuals of PGF/TikZ 3.1.10 and PGFPlots, no code and no pictures.

| There | Here |
|---|---|
| Ring of segments with names beside it (TikZ, chapter 7.6) | Tally; full, light and empty segments mean strong, weak and no answer |
| `spy` with outlines and connected frames (TikZ, chapter 72) | A part shown larger, with axes, so that values can be read in it |
| Magnifying glass on top of the picture (TikZ, chapter 72.5) | Magnifier that follows pointer, finger and keyboard |
| Everything is magnified, also line widths and text | Only the distances are, so that things that lie on each other come apart |
| `mesh` plots of one dimension (PGFPlots, chapter 4.5.13) | Color along a line |

## Success criteria

- The names of a survey with six answers are read without a legend, also at 360 points.
- The ringing in the first 7 % of a curve can be counted without zooming.

## Assumptions and dependencies

- Architecture v7 names the Cargo feature `charts-special`.
- `xy-charts@v1` gives the plane, its zoom and its keys.

## Decisions and alternatives

- **A kind of its own beside the donut.** The donut compares shares and joins small parts; a tally shows single things
  and an order from good to bad.
- **The part has axes and stands beside the chart.** Inside the chart it would cover data.
- **One series with a value as color.** Two scales in one picture need two legends and cannot be told apart.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Is the height as color said in the legend? | No, the axis says it already (`TAL-032`) |
| How much larger is the magnifier? | Four times (`TAL-020`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| Red and green look alike to some people | medium | The name stands beside each group, and strength differs too |
| The magnifier covers what is around it | low | It is off at first, and one key turns it off |

## Open points

None.

## Release and rollback

All items are new. It is taken back by a release without the feature; no stored data depend on it.
