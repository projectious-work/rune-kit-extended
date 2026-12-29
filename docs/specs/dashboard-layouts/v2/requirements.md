# dashboard-layouts: requirements (feature, v2)

Normative, *EARS* style. IDs `DSH-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`.

## Layout

- **DSH-001** `DashboardLayout` SHALL be a plain value of splits, panels and closed panels with a `schema_version`.
- **DSH-002** Applying a layout with an unknown `schema_version` SHALL return `unsupported_version`; one that names a
  panel the state does not know, `unknown_id`; one that names a panel twice, `duplicate_id`; a split ratio outside
  0 to 1, or a share of a closed panel outside 0 to 1, `invalid_domain`; more than 64 panels, `limit_exceeded`. The
  state SHALL stay unchanged.
- **DSH-003** A closed panel SHALL be restored beside the panel it sat beside, with its former share. If that panel is
  not shown, then it SHALL go to the right of all panels.

- **DSH-004** Where the feature `serde` is enabled, `DashboardLayout` SHALL be stored and read, as
  `stored_dashboard_layout` says, so that what is read equals what was stored, for a layout that passes `check`.
  Unknown fields of version 1 are ignored.
- **DSH-005** Reading SHALL refuse with an error, without panic, what is no layout: a wrong form, parts that make no
  tree, more than 127 parts or 64 closed panels. Of a layout with another `schema_version` only the number SHALL be
  read, and reading SHALL fail with an error that names `unsupported_version` and that number (`RKA-018`), so that no
  empty layout takes the place of a newer file. Applying what was read SHALL check it as `DSH-002` says.

## View

- **DSH-010** The user SHALL be able to move, resize, close and restore panels by pointer and by keyboard.
- **DSH-011** Each completed change SHALL emit `LayoutChanged` once. A drag of a divider SHALL emit nothing until it
  ends, and nothing if it ends where it began or is cancelled. A release outside the dashboard SHALL be reported no later
  than the next pointer movement over it; a drag of a finger no later than the next touch of the dashboard.
- **DSH-012** The content of a panel SHALL be built by the host from the panel identity. The dashboard SHALL NOT
  depend on a data view.
- **DSH-016** Panel content SHALL keep the distance `space.panel` of the design layer from the edges of its panel.
- **DSH-013** A panel SHALL take only drops of panels of its own dashboard.
- **DSH-014** Texts SHALL come from `Messages`, except the name of a divider, which Rune sets. The host SHALL name each
  dashboard; each panel SHALL be a region with its title as its name. The focus SHALL stay on a control after a move,
  a close and a restore.
- **DSH-015** When all panels are closed, the dashboard SHALL say so and still offer to restore them.

## Maximizing a panel

- **DSH-030** The user SHALL be able to let one shown panel fill the dashboard, and to show all panels again, with the
  button in the header of the panel, with a double click on that header, and with the key of `keys.maximize` from
  anywhere in the panel. `keys.show_all` SHALL show all panels again. A key that a control inside the panel uses itself
  SHALL stay with that control.
- **DSH-031** While a panel is maximized it SHALL take the whole area of the dashboard. The other panels, the dividers,
  the closed panels and the move handle SHALL NOT be shown and SHALL NOT be reached by keyboard or assistive technology.
- **DSH-032** Maximizing and showing all panels again SHALL change neither the layout nor its shares nor the closed panels.
  The other panels SHALL come back with their scroll positions. The maximized panel SHALL keep its scroll position as far
  as its content is still longer than its area.
- **DSH-033** The focus SHALL stay on the control that was used. After a double click, and after the key on the move
  handle, which is not shown then, it SHALL be on the button of the header. Each change by the user SHALL be announced.
- **DSH-034** Each change by the user SHALL emit `MaximizedChanged` once and no `LayoutChanged`. Closing a maximized panel
  SHALL emit `LayoutChanged`, then `MaximizedChanged` with no panel, and show the others.
- **DSH-035** The host SHALL be able to read and set the maximized panel; that emits nothing. A panel that is not shown
  SHALL be refused with `unknown_id` and change nothing. Applying a layout SHALL keep a maximized panel that the layout
  shows, and otherwise show all panels.
- **DSH-036** Where only one panel is shown and it is not maximized, the button SHALL NOT be shown, and double click and key
  SHALL do nothing.
- **DSH-037** The maximized panel SHALL NOT be part of `DashboardLayout` or of a stored layout.

## Linking

- **DSH-020** `LinkContext` SHALL hold filters by field, a selection and a viewport.
- **DSH-021** A change SHALL give one `LinkEvent` that names its source; a call that changes nothing SHALL give none.
- **DSH-022** A viewport or range filter that is not finite, or not increasing, SHALL be refused with `non_finite` or
  `invalid_domain` and change nothing.

## Quality

- **Interaction capability (accessibility):** each of the two actions, maximize and show all, works by pointer and by
  keyboard, and the button has a name that says what it does next (`DSH-030`, `DSH-014`).
- **Reliability (recoverability):** after maximizing and showing all panels again, the pages Analytics and Project of the
  gallery look the same to the pixel, for panels whose content still scrolls or never did (`DSH-032`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** a stored layout is untrusted input. *Tampering* and *denial of
service:* reading it is bounded and does not nest (`DSH-005`), and it is checked whole, with a limit of 64 panels,
before it replaces the current one (`DSH-002`); the host limits the size of the text it reads. *Elevation
of privilege:* a layout names only panels that the host has declared, so it cannot show another one; a drop from
another dashboard is ignored (`DSH-013`). *Information disclosure:* errors name identities and limits only
(`RKA-060`). *Spoofing* and *repudiation* do not apply.

**New in v2:** a maximized panel is named by the user or the host among the panels that are shown (`DSH-035`); no input from
outside can set it.

**Data and class:** the arrangement of panels, and in `LinkContext` the filters and selection, which may hold values
of the host; class set by the host. **Retention and deletion:** the library stores nothing; the host may store a
layout. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
