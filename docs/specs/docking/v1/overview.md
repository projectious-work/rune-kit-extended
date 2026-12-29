# docking: overview (feature, v1)

Non-normative. Requirements (`DKG-NNN`) are in `requirements.md`; names and formats in `interfaces.toml`.

## Goal

Users arrange the panels of a work application themselves, as they know it from editors: in tabs, side by side, floating, or in a
window of their own (`RKE-110`, roadmap F-84).

## Scope and non-goals

One controlled component in `view.workbench` (feature `workbench`) with its layout as a plain value.

**Non-goals:** opening windows (the application does that), dragging a tab into another window, panels that slide in from the edge,
two groups that fill the area at once, and a layout that is stored by the library.

## Design notes

- **The dashboard stays.** `Dashboard` shows each panel in a frame of its own; docking puts several into one place. Neither replaces the
  other, and no stored dashboard changes.
- **The host opens windows.** The layout names the groups that stand in one. The host opens and closes them on events and draws each with
  `build_window`. Rune's shared windows make this one call, as the gallery shows.
- **A narrow area does not change the layout.** It is drawn as one row of tabs. In a wider window the old arrangement is back.

## Success criteria

- A user puts a panel into each kind of place with the keyboard alone, and with the pointer alone.
- A host with windows of its own needs fewer than 60 lines for them; the page `docking` of the gallery is the measure.

## Assumptions and dependencies

- Rune keeps scroll positions and typed text of hidden elements (`El::hidden`), as in the pinned revision.
- Rune Kit's `Dock` draws the docked groups and offers the places for a drop; its `TabStrip` parts draw the tabs.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| A component of its own | tabs in `Dashboard` | its stored layout would change, and hosts rely on one frame for each panel |
| A menu on every group with all moves | keys for each move | nobody has to learn keys, and a screen reader reads the choices |
| Releasing a tab outside all windows opens a window | a drag from window to window | Rune gives a drag to one window only |
| Groups have numbers | groups are named by their first panel | a window has to stay the same when its first panel leaves |

## Risks

| Risk | Level | Response |
|---|---|---|
| A floating group is lost when the window gets smaller | low | it is drawn inside the area, whatever the layout says (`DKG-007`) |
| Rune changes `Dock` | medium | the layout is a type of its own; the tests compare results, not Rune's parts |
| Hidden panels are still built and cost time | low | they are not laid out or painted |

## Open points

| Point | Who decides | By when |
|---|---|---|
| The name of a divider is English ("Resize panes"); `Dock` takes no other | Rune | before v1.0.0 |

## Release and rollback

The feature only adds. It is taken back by a release without it; a stored layout is then not read any more.
