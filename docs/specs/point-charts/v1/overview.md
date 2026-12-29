# point-charts: overview (feature, v1)

Non-normative. Requirements (`PTC-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

People compare three measures at once, see the parts of a whole, and see how many things changed between two times.

## Scope and non-goals

`Series::bubbles` and `ChartSpec::connected` extend the chart of `core-charts`. `DonutChart` and `SlopeChart` are
components of their own with the same head, table and keys.

**Non-goals:** pies without a hole, several rings, gauges, slope charts over more than two times, a legend of bubble sizes, labels on
bubbles.

## Success criteria

- The area of a bubble, not its width, is in proportion to its value.
- All parts of a whole can be read, also those that are too small to draw.
- A person can follow one line of a slope chart among many without a legend.

## Assumptions and dependencies

- `core-charts` is frozen and built; these charts are descriptions for its chart and inherit its keys, table, summary, tooltip, legend, zoom and colors.

## Decisions and alternatives

- **A ring with a list.** Angles are hard to compare; the list with values and shares is what is read, and the ring shows the whole.
- **Six pieces at most.** There are five series colors; more would repeat. The smallest parts are one gray piece and stand alone in the table.
- **Dots are points.** A dot plot is a horizontal chart of points; the one addition is the line between them.
- **Slope lines are gray unless marked.** Two hundred colored lines say nothing.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| A pie without a hole? | No; the middle shows the sum |
| Choose the number of pieces? | No in v1 |
| Labels of sizes at the bubbles? | No; the tooltip says the size |

## Risks

| Risk | Level | Response |
|---|---|---|
| A donut is used to compare parts of nearly the same size | medium | The list has the numbers; the documentation names horizontal bars for comparisons |
| Large bubbles cover small ones | low | Bubbles are seen through, and the larger ones are drawn first |

## Open points

None.

## Release and rollback

The charts come with the next minor release of the library. They show only where a host asks for them, and no stored data depend on
them, so they are taken back by a release without them. A host that matches every kind of `Mark`, `PaintRole` or `Primitive` has to add the new ones.
