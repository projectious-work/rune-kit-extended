# tree-diagram: requirements (feature, v2)

Normative, *EARS* style. IDs `TRD-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Hierarchy

- **TRD-010** Each card SHALL stand over the middle of those directly below it, and no card SHALL cover another one.
- **TRD-011** WHEN an entry is closed, the arrangement SHALL leave out all entries below it and use their room.
- **TRD-012** If an identity occurs twice, a parent is unknown, entries stand below themselves, or there are more
  entries than the limit, then the model SHALL refuse the hierarchy with a code. More than one entry without a parent
  SHALL be allowed.
- **TRD-013** Every hierarchy within the limit SHALL be arranged, however deep or wide it is.

## Opening and closing

- **TRD-020** WHEN the user opens or closes an entry, the view SHALL keep the place of its card on the screen and
  SHALL report the change.
- **TRD-023** WHEN an entry is closed while something below it is selected, the selection SHALL move to that entry.
- **TRD-024** One button each SHALL open and close all entries, and the view SHALL report it. WHEN the
  application gives a new hierarchy, entries that are still there SHALL stay closed or open as they were.
- **TRD-029** A closed entry SHALL say how many entries are below it.

## Moving and selecting

- **TRD-021** The keyboard SHALL reach the entry above, below and beside, SHALL open and close with Space, and SHALL
  open an entry of the application with Enter.
- **TRD-022** The arrow keys SHALL follow the direction of the drawing, to the right or down.
- **TRD-025** WHEN the user presses a card, the view SHALL select it and report that. A double press SHALL report that
  it is opened. Dragging SHALL only move the picture.
- **TRD-033** WHERE an application lets users edit the hierarchy, `GRE-022` and `GRE-029` SHALL replace what `TRD-025`
  says about a double press and about dragging.
- **TRD-031** The first look at a large hierarchy SHALL begin at its top, in a size that `NED-029` allows.
- **TRD-032** WHERE the application names a direction of its own for narrow panes, the view SHALL take it on a phone,
  and SHALL keep the direction that shows once the user has selected something, zoomed or moved the drawing.
- **TRD-027** WHERE the application draws the cards itself, their names for assistive technology SHALL stay.
- **TRD-028** The view SHALL show loading, empty and failed data as `NWL-027` says.

## Quality

- **Performance efficiency (capacity):** 10,000 entries build fewer than 1,000 elements (`TRD-026`).
- **Interaction capability (accessibility):** each entry states its level and whether it is open (`TRD-030`).

- **TRD-026** The view SHALL build only the cards in view.
- **TRD-030** The drawing SHALL be a tree for assistive technology, with the level of each entry, whether it is open,
  and whether it is selected.

## Security and data

Names and details may be personal data, for example in an organization chart. They are held in memory only and drawn
as plain text. *Denial of service:* the number of entries has a limit (`TRD-012`), and only what is in view is built
(`TRD-026`). No secrets, authentication or cryptography.
