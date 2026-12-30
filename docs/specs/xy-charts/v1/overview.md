# xy-charts: overview (feature, v1)

Non-normative. Requirements (`XYC-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users plot any pairs of numbers, functions and vector fields on two number axes, and look closer by moving and zooming
(roadmap F-123).

## Scope and non-goals

1. **Model** (`model.chart`): series of points, functions, courses and cumulative shares; formulas as text; vector fields and their streamlines.
2. **View** (`view.charts`): two more kinds of `SpecialChart`, with a plane that moves and zooms.

**Non-goals:** symbolic mathematics such as derivatives; units inside formulas; surfaces in three dimensions (F-106).

## Comparison with Matplotlib

The types and the gallery of Matplotlib were compared with the charts of this library on 2026-12-30.

| Matplotlib | Here |
|---|---|
| plot, scatter, bar, step, fill between, stack, error bars, histogram, box, violin, pie, heatmap, hexagons, contours, spectrogram, polar, Sankey, 3D | Exist in other charts of the library |
| plot in any order, functions, stem, ecdf, log axes, axes through zero, ticks in π, equal axes | New in this feature |
| quiver, streamplot | New in this feature |
| eventplot | New in `range-charts@v1` |
| Wind barbs, triangulated grids, symlog and logit axes, confidence ellipses, histograms at the edges | Left out: rare outside of research, or possible with two charts |
| Two different vertical axes in one chart | Left out: they suggest a relation that depends only on the choice of the scales |

## Success criteria

- Every tested function with poles or jumps has no line where it has no value.
- A user writes a formula and sees its curve at once, and an error says where it is.

## Assumptions and dependencies

- Architecture v7 names the Cargo feature `charts-special`.
- `SpecialChart` of scientific-charts v1 gives readout, table, keys and events.

## Decisions and alternatives

- **A new chart, not a change of `core-charts`.** Core charts have rising places along one axis and series with shared
  places; a curve that goes back does not fit there, and core-charts is built on that rule.
- **Functions are asked where they are looked at.** A list of points made beforehand becomes angular when zoomed.
- **A small own reader for formulas.** It knows numbers and a fixed list of functions and nothing of the host. A script
  language would be able to do more than compute, and would be a new dependency.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| What does `log` mean? | The logarithm of base 10; `ln` is the natural one (`XYC-020`) |
| What is `-x^2`? | The negative of the square, as in mathematics (`XYC-020`) |
| How far can one zoom? | A millionth of the data, and a thousand times beyond them (`XYC-040`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| A function of the host is slow | medium | The number of evaluations is bounded, and the picture is kept until something changes |
| Text from a stranger as a formula | medium | Limits for length and depth, a fixed list of functions, tests with hostile texts |
| Very narrow peaks are missed | low | More evaluations where the curve bends; zooming shows them |

## Open points

None.

## Release and rollback

All items are new. It is taken back by a release without the feature; no stored data depend on it.
