# dashboard-layouts: overview (feature, v2)

Non-normative. Requirements (`DSH-NNN`) are in `requirements.md`; names and formats in `interfaces.toml`.

## Goal

Users arrange grids, charts and plans in resizable panels that share a filter and a selection (`RKE-067`). New in v2: one panel can fill the dashboard for a while (F-60).

## Parts

1. **Model** (`model.base`): `LinkContext`, the shared filter, selection and viewport, with who changed them.
2. **View** (`view.workbench`): `DashboardLayout` (a plain value), `DashboardState`, `Dashboard` on Rune Kit's `Dock`,
   and recipes on `SplitView` and `MasterDetail`.

## Design notes

- **Panels are identities.** The host builds the content of a panel; the dashboard knows no grid, chart or plan.
- **The layout is the dashboard's own type**, not Rune's `DockLayout`, so a stored layout does not depend on a Rune
  revision. It is converted for drawing and for every move.
- **A drag of a divider is a preview** until the pointer is released; then one event is emitted.
- **A link change is reported once.** A call that changes nothing returns no event, so panels that write back what
  they received do not loop.

- **Maximized is a state, not a layout.** It is kept beside the layout, so a stored layout and `schema_version` stay as
  they are, and a reload starts with all panels. A host that wants otherwise keeps the panel of `MaximizedChanged` and
  sets it again.
- **The other panels are hidden, not taken away.** `Dock` can draw one panel alone, but then every element gets another place
  in the tree: measured with Rune `6e57ad774e94`, each list was back at its top and the focus was lost. So the
  dashboard keeps the tree and hides what lies beside the way to the panel.

## Scope and non-goals

In scope: arranging, closing and maximizing panels, stored layouts, linked filters and selection. Not in scope: tabbed panels,
two maximized panels at once, a panel over the whole window or screen, and keeping the maximized panel in a stored layout.

## Success criteria

- A user enlarges a panel and gets back to the former view without moving a divider.
- A host gets this without a line of its own code.

## Assumptions and dependencies

- Rune keeps scroll positions and typed text of hidden elements (`El::hidden`), as in the pinned revision; tests notice a
  change.
- `design-layer@v4` allows one more button in the header of a panel.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Alt+Enter as the key | F11, a letter with Ctrl | browsers take F11 and most letters with Ctrl; no view of this library uses Alt+Enter |
| Escape goes to the control inside first | Escape always shows all panels | grids, charts and plans use Escape to clear or cancel; the second press then reaches the dashboard |
| The move handle is not shown while maximized | a handle that moves the hidden arrangement | nobody would see what it does |
| An event of its own | a field in `LayoutChanged` | hosts store that layout, and nothing in it changed |

## Risks

| Risk | Level | Response |
|---|---|---|
| A user does not find the way back | low | the button stays at its place with another sign and name; Escape and double click work too |
| Hidden panels are still built and cost time in each frame | low | they are not laid out or painted; a dashboard has a handful of panels |
| Two presses of Escape are needed when something is selected | low | the first one clears the selection, as everywhere else |

## Open points

None. The questions for the owner below come from v1 and are answered by their proposals.

## Release and rollback

`Messages` gets six more fields. A host that writes out all of them ends the list with `..Messages::default()`. Nobody else has
to do anything. Stored layouts can be read by the version before and after. It is taken back by a release without it.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| S1 | The dividers are named "Resize panes" in English: `Dock` gives no way to pass a name. | Keep; ask Rune for `Dock::divider_label` |
| S2 | Closed: can a layout be stored? | Yes, with the feature `serde` (`DSH-004`, `RKA-018`) |
| S3 | A link filter holds texts or a number range, not the cell values of the grid (`model.base` cannot use `model.grid`). | Accept; the host maps between them |
| S4 | No tabbed panels. Closed for maximizing, which v2 brings. | Leave out |
| S5 | `Dock` does not say when a divider drag ends, and the views may not read the pointer (`RKA-006`). The dashboard uses a hover notice that Rune holds back until the release. A finger gets no such notice: its resize is reported at the next touch, so a host that saves right away misses it. | Accept for desktop; ask Rune for `Dock::on_ratio_change_end` before touch is a target |
| S6 | Closed: is there a story (`RKA-052`)? | Yes, `workbench.dashboard.columns`: a picture with its own layout that takes no input |
| S7 | The sidebar toggle of `SplitView` takes only `&'static str` names. | The host sets them on the returned `SplitView` |
