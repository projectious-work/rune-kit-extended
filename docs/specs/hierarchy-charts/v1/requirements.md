# hierarchy-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `HRC-NNN` are unique in this slug and never reused.

## Data and values

- **HRC-001** A hierarchy SHALL be built from a flat list of items, each with identity, title, optional parent and
  optional value. A repeated identity SHALL give `duplicate_id`, an unknown parent `unknown_id`, a chain of parents
  that returns to itself `dependency_cycle`, and more items or levels than `limits` `limit_exceeded`.
- **HRC-002** A value SHALL be classified as a number of zero or more, missing, negative or not finite. Only numbers
  above zero take area. The others SHALL be listed with what they are, never silently left out.
- **HRC-003** The size of an item without children SHALL be its value; of a parent, the sum of the sizes of its
  children, or its own value where that is larger.
- **HRC-004** If a parent's own value differs from that sum by more than one part in 10^9, the difference SHALL be
  shown in the table and counted in the note below the chart; a positive difference SHALL also be drawn as a part
  "Not assigned".
- **HRC-005** If a sum is not finite, building SHALL return `overflow`.

## Treemap and sunburst

- **HRC-010** Parts SHALL be ordered by size, largest first, ties as given. The same data and size SHALL give the same
  layout.
- **HRC-011** A treemap SHALL be squarified: the areas of the parts of one level are proportional to their sizes, the
  parts do not overlap and lie inside their parent. It shows the children of the focus and, where there is room, their
  children under a band with the group's name.
- **HRC-012** A sunburst SHALL give each part an angle proportional to its size inside the angle of its parent, one ring
  per level, at most `limits.rings` rings, starting at the top and clockwise.
- **HRC-013** A part smaller than the smallest size of `smallest_sizes` (treemap: the area of a square of that side; sunburst: that arc
  length at the middle of its ring) SHALL be merged with others of its parent into "Other (n)", which grows by the next
  smallest part until it is large enough. The note below the chart SHALL say how many parts are merged.
- **HRC-014** A label SHALL be drawn only where it fits its part.
- **HRC-015** Treemap and sunburst SHALL share one state: data, focus, current part. A button switches between them.
- **HRC-016** A click or Enter on a group SHALL make it the focus and report `FocusChanged` once; on another part it
  SHALL report `Activated`; on "Other" it SHALL show the table. Backspace, Escape, the centre of a sunburst and the path
  SHALL lead back. The path from all data to the focus SHALL be shown.

## Sankey

- **HRC-030** A flow graph SHALL refuse repeated node identities (`duplicate_id`), links to unknown nodes
  (`unknown_id`), cycles including a link from a node to itself (`dependency_cycle`), sums that are not finite
  (`overflow`) and more than the `limits`.
- **HRC-031** Link values SHALL be classified as in HRC-002; only numbers above zero are drawn, the others listed.
- **HRC-032** A node's layer SHALL be the longest path of drawn links to it. The order within layers SHALL reduce
  crossings deterministically and never have more of them than the order as given. Links over several layers SHALL take
  room in the layers between.
- **HRC-033** Link widths SHALL be proportional to values with one scale for all; a node is as high as the larger of
  what enters and what leaves. Nodes of one layer do not overlap.
- **HRC-034** A link that would be thinner than the smallest width of `smallest_sizes` SHALL be drawn with that width, and the note SHALL
  say how many. Where links and gaps do not fit the height, the smallest width and the gaps SHALL shrink until they do.
- **HRC-035** If links enter and leave a node and the two sums differ by more than one part in 10^9, the difference
  (in minus out) SHALL be shown: striped on the node, in the readout, in the table and in the note.

## Reading and input

- **HRC-050** Given values SHALL be written in full and computed sums to at least eleven decimals, in the readout, the
  table and the accessibility text.
- **HRC-051** Each component SHALL have a readout at the pointer or current part, a table in the place of the drawing
  (key T) with every item, and a text summary.
- **HRC-052** Every action SHALL be possible by keyboard as `interfaces.keys` says, and a new current part SHALL be
  announced.
- **HRC-053** Parts SHALL be told apart by more than color: borders and names; stripes for "Other", "Not assigned" and
  differences.
- **HRC-054** Each completed user action SHALL be one event; the components change no host data.
- **HRC-055** Layouts SHALL be computed when data, focus or size change, not each frame.

## Quality

- **Functional suitability (correctness):** computed sums are written to at least eleven decimals, and a difference above
  one part in 10^9 is shown (`HRC-004`, `HRC-050`).
- **Performance efficiency (capacity):** 10,000 items with 32 levels, and 500 nodes with 2,000 links, are accepted; more
  are refused (`HRC-001`, `HRC-030`).
- **Interaction capability (accessibility):** 100 % of the items stand in the table and can be reached by keyboard
  (`HRC-051`, `HRC-052`).

## Security and data

Input is the host's and may be hostile: size limits, cycles, huge and non-finite numbers are refused or listed
(`HRC-001` to `HRC-005`, `HRC-030`); no walk over parents recurses. Titles are shown as text only. Identities are escaped
where they become part of an element key. Nothing is read, written, sent or logged.
