# stacked-charts: overview (feature, v1)

Non-normative. Requirements (`STK-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

People see how a whole is made of its parts, and read rankings whose names are long.

## Scope and non-goals

`ChartSpec` can stack bars and areas, as values or as shares of 100 percent, and can draw categories from top to bottom
with values from left to right. `ChartView` shows both without a new component.

**Non-goals:** stacks of lines or points, several stacks beside each other in one category, horizontal time axes, streamgraphs, labels
inside the bars, zoom in horizontal charts.

## Success criteria

- The end of each stack is the sum of the shown values, and the tooltip gives the value, its share and the sum.
- A person who cannot tell the colors apart can still tell the parts apart.
- The keyboard goes where the eye goes in both directions.

## Assumptions and dependencies

- `core-charts` is frozen and built; these charts are descriptions for its chart and inherit its keys, table, summary, tooltip, legend, zoom and colors.

## Decisions and alternatives

- **One property, not new components.** A host changes `stacked` or `horizontal` and keeps state, events and table.
- **Values below zero hang below zero.** A stack that adds them to the positive ones would hide both.
- **Shares need values that are zero or more.** A share of a sum with mixed signs has no meaning, so it is refused.
- **Horizontal charts are shown whole.** Ranked names are read, not zoomed; a host with hundreds of names takes a table.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| A total above each stack? | Not in v1; the tooltip and the table have it |
| Stacks beside each other (grouped and stacked)? | Later, if asked for |
| Sort the bars by the library? | No; the host gives the order |

## Risks

| Risk | Level | Response |
|---|---|---|
| Only the lowest part and the whole can be compared well by eye | medium | The tooltip and the table give each value; side by side is one property away |
| Shares hide that the whole changes | low | The table keeps the values, the tooltip the sum |

## Open points

None.

## Release and rollback

The charts come with the next minor release of the library. They show only where a host asks for them, and no stored data depend on
them, so they are taken back by a release without them.
