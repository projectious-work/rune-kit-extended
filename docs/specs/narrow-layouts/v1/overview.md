# narrow-layouts: overview (feature, v1)

Non-normative. Requirements (`NAR-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can read tables as cards, stacked dashboards and folded toolbars in a narrow window (roadmap F-67).

## Scope and non-goals

A second layout for the data grid and the dashboard, and a new toolbar that puts what has no room into a menu. Each looks at the width
that it gets itself (`RKA-099`), so a grid in a narrow panel of a wide window turns too.

**Non-goals:** cards for pivot tables, whose row fields only share a column; selecting a block of cells, or filling, in cards; arranging the panels of a stack by dragging; a
narrow layout for the tree beside a plan, whose width the host sets.

**Builds on:** `data-grid@v2`, `pivot-tables@v2` and `dashboard-layouts@v2`, whose state, events and keys stay.

## Success criteria

- A host turns each layout on with one call and changes nothing else.
- State, events and keys are those of the wide layout, so going from one to the other loses nothing.

## Assumptions and dependencies

- The first breakpoint of the design layer (`Breakpoints`) is the border between narrow and wide.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Off unless the host turns it on | always | hosts of today have tables in narrow panels that they expect to stay tables |
| Cards are the rows of the same table with one column | a list of its own | selection, keys, editing, groups and the rows of a provider stay the same code |
| The stack keeps the stored layout | a stored layout of its own | the user's arrangement comes back when there is room |
| Ranks say what stays in a toolbar | the last ones go | the last button is often the important one |

## Risks

| Risk | Level | Response |
|---|---|---|
| Cards of many columns are long | medium | hidden columns are not on the cards; the column manager hides them |
| A panel in the stack scrolls within the stack | low | the height is set by the host; a panel can fill the stack |

## Open points

None.

## Release and rollback

Nothing existing changes until a host asks for it. The feature is taken back by a release without it.
