# docking: requirements (feature, v1)

Normative, *EARS* style. IDs `DKG-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`. **Group** means panels that
share one place, of which one shows. **Area** means the element that `Docking::build` gives.

## Layout

- **DKG-001** `DockingLayout` SHALL be a plain value of docked groups, floating groups, groups in windows and closed panels, with a
  `schema_version`. A group SHALL have an identity that stays while the group moves.
- **DKG-002** A layout SHALL be checked whole before it is used, and an invalid one SHALL be refused as `errors` says and change nothing.
- **DKG-003** A panel SHALL be able to go into the tabs of any group at any place, beside a docked group on each of its four sides,
  to each edge of the area, into a floating group and into a window. A panel that leaves other panels behind SHALL get a new group.
- **DKG-004** The host SHALL be able to move, show and restore each panel. A panel or group that is unknown SHALL be refused with
  `unknown_id` and change nothing.
- **DKG-005** A closed panel SHALL come back into the tabs or to the side where it stood, with its former share. If the panel that it
  stood with is not shown, then it SHALL be docked at the right edge.
- **DKG-006** A whole group SHALL be able to float, to be docked and to move into a window with all its panels.
- **DKG-007** A floating group SHALL be drawn inside the area at any size of it, without a change of the layout.
- **DKG-009** Where the feature `serde` is enabled, the layout SHALL be stored and read so that what is read equals what was stored. Text
  that is no layout SHALL be an error, without panic; of another `schema_version` only the number SHALL be read, and reading SHALL
  fail with an error that names it (`RKA-018`).

## View

- **DKG-011** Each group SHALL have a tab for each of its panels. Choosing a tab SHALL show its panel; a hidden panel SHALL keep its scroll
  position. The content of a panel SHALL be built by the host from the identity of the panel.
- **DKG-012** While a tab is dragged, the area SHALL show where it would go: a gap between the tabs, or a side of a group or of the area.
  A drop there SHALL move the panel. *Escape*, and a drop where the panel is already, SHALL change nothing. Tabs of another area SHALL
  be ignored.
- **DKG-013** Each group SHALL have a menu that reaches every place of `DKG-003` that exists, and closes and maximizes. It SHALL
  work by pointer, touch and keyboard. After a move the focus SHALL be on the menu button of the group that now has the panel.
- **DKG-014** A floating group SHALL be moved by its handle and resized by its grip, both by pointer, touch and arrow keys. The group that
  has the focus SHALL be in front. A double click on a tab of a docked group SHALL let its panel float; on a tab of a floating group
  it SHALL dock the group.
- **DKG-015** One group SHALL be able to fill the area, by the menu and by `keys.maximize`; `keys.show_all` SHALL show all again. The
  others SHALL then not be reached by keyboard or assistive technology. This SHALL NOT be part of the layout.
- **DKG-016** Where the host opens windows, a tab that is released outside the application's window SHALL get a window of its own, and the
  menu SHALL offer that. A window that the user closes SHALL give its panels back to the area. Where the host opens none, panels
  that a layout keeps in a window SHALL be offered like closed ones.
- **DKG-017** While the area is narrower than `breakpoint.small` of the design layer, all panels SHALL share one row of tabs, and the
  layout SHALL stay as it is.
- **DKG-018** Each completed change by the user SHALL be reported once with the new layout, then the windows that are to be opened and
  closed. A drag SHALL report nothing until it ends, and an arrow key during it SHALL change nothing. That a floating group comes to the
  front is a change of its own, reported when it gets the focus.
- **DKG-008** A change by the host SHALL be reported by no event.
- **DKG-019** Closed panels SHALL be offered above the groups, each with its title. When no panel is docked, the area SHALL say so.

## Access and appearance

- **DKG-010** Where the `Kit` has touch sizes, every control SHALL be at least 44 points high and wide (`RKE-092`).
- **DKG-020** Tabs, handles and buttons SHALL have a role and a name; moves, maximizing and showing all SHALL be announced. Texts SHALL come
  from `WorkbenchMessages`, except the name of a divider, which Rune sets. Distances and colors SHALL come from the design layer.
  The tab that shows SHALL have the ground of its panel, SHALL meet it without a gap, and SHALL have a line in the accent color.

## Quality

- **Interaction capability (accessibility):** each move of `DKG-003` works with the keyboard alone and with a finger alone (`DKG-013`).
- **Reliability (recoverability):** a stored arrangement that names unknown panels leaves the current one in place (`DKG-002`).
- **Compatibility (coexistence):** the stored layout of `dashboard-layouts` does not change.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** a stored layout is untrusted input. *Tampering* and *denial of service:* reading it is
bounded and does not nest, and it is checked whole, with a limit of 64 panels, before it replaces the current one (`DKG-002`, `DKG-009`);
the host limits the size of the text that it reads. *Elevation of privilege:* a layout names only panels that the host declared.
*Information disclosure:* errors name identities and limits only (`RKA-060`). *Spoofing* and *repudiation* do not apply.

**Data and class:** the arrangement of panels; class set by the host. **Retention and deletion:** the library stores nothing.
**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
