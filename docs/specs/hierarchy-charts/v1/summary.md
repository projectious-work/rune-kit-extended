# Charts for shares of a whole and for flows

## In short

Three charts show what a whole consists of and where it flows: the treemap, the sunburst and the Sankey diagram. Each shows exact
values and says openly what does not add up.

## What changes

| Topic | Before | After |
|---|---|---|
| Shares on several levels | Only one level, as a pie or bars | Treemap and sunburst, with a way into each part |
| Flows between places | Not available | Sankey diagram |
| Values that do not add up | Not visible | Drawn as "Not assigned" and listed |

## What it looks like

![Treemap](design/treemap.png)

![Sunburst](design/sunburst.png)

![Sankey diagram](design/sankey.png)

## What you decide

| Point | What it means |
|---|---|
| Thin flows are widened | They stay visible, but look larger than they are; a note says how many. |
| The larger value counts | If a group states more than its parts add up to, the group's value is used and the rest is drawn as "Not assigned". |
| No circles in a flow | Data in which something flows back to its start are refused. |
| Plain numbers only | Currency signs and units come with a later version. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Terms and idea explained

- **Treemap:** a rectangle divided into smaller ones. The area shows the size.
- **Sunburst:** the same data as rings. The inner ring shows the groups, the outer ones their parts.
- **Sankey diagram:** bands between places. The width shows how much flows.

Example: of 2,160.5 spent in total, Europe has 1,095.5. In the treemap Europe covers about half of the area; opening it shows its
countries alone.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that list every text of the library | Add the new texts, or use the default for the rest. Going back means removing them. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Areas, angles and widths follow the values. | `HRC-011`, `HRC-012`, `HRC-033` |
| Missing, negative and very small values are named. | `HRC-002`, `HRC-013`, `HRC-034` |
| Sums that do not add up are shown. | `HRC-004`, `HRC-035` |
| Each exact value stands in a table. | `HRC-050`, `HRC-051` |

## The contract in prose

**Shares.** The application gives a list of items, each with a title and, where known, its group and its value. A group is as large
as its parts together, or as large as its own value if that is larger. A difference is shown in the table and in a note. Missing,
negative and impossible values take no room and are listed.

Treemap and sunburst are two pictures of the same data, and a button switches between them without losing the place. Parts stand
in order of size, and the same data always give the same picture. Parts too small to see are joined as "Other" with their number.
Names are written only where they fit. A press or Enter opens a group; a path above the picture leads back.

**Flows.** The application gives places and flows between them. Places stand in layers from left to right, and their order keeps
crossings few. One scale holds for all widths. Flows too thin to see are widened, and a note says how many. If a place passes on
more or less than it receives, the difference is striped and listed. Data with circles, unknown places or repeated names are
refused.

All three show exact values at the pointer, in a table and as text. They can be used by keyboard and differ by more than color. At
most 10,000 items, 500 places and 2,000 flows are accepted. Nothing is stored or sent.
