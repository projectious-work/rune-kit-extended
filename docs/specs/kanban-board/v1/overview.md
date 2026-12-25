# kanban-board: overview (feature, v1)

Non-normative. Requirements (`KAN-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users move cards between columns by pointer or keyboard, and the application decides about each move.

## Scope and non-goals

Module `view.patterns`, Cargo feature `patterns`: a board of host-owned columns and cards, a selection, moving a card
within and between columns, work-in-progress limits shown in text, pending and refused moves.

The architecture names no module for boards. `view.patterns` holds the components that need no time, plot or plan
model; `view.planning` draws plans over time and needs `model.time`, `model.plot` and `model.plan`, none of which a
board uses, and the roadmap gives F-39 only the dependency F-06 (navigation and states). The architecture has no
`model.*` module for boards either, so the board's data and move rules are plain Rust beside the view, in
`view/patterns/kanban/model.rs`, without any Rune type.

**Non-goals:** editing, creating or deleting cards and columns; swimlanes; moving columns; moving several cards;
filtering; collapsing columns.

## Success criteria

- A host shows its board and answers a proposed move with fewer than 200 lines of its own code; the page `board` of the
  gallery is the measure.
- Every move that is possible with the pointer is possible with keys and with buttons (journeys J2 and J3).
- The owner moves a card on the gallery page on the Mac without reading instructions beyond the line on the page.

## Assumptions and dependencies

- `navigation-and-states` (F-06) is frozen and built; its presets show a board without data.
- The host owns columns and cards, has at most about 20 columns, and answers each proposal.
- Rune reports pointer capture and scrolling as in the pinned revision.

## Decisions and alternatives

- **As `gantt-editing`:** one action, one proposal; `accept` and `reject` by number; editing is off until the host turns
  it on; locked items; a mode for keys with buttons that do the same, so that no action needs a drag (WCAG 2.2, 2.5.7).
- **A position is a neighbor**, "before card X" or "at the end", never a number: a number means something else after
  the host inserts a card.
- **A limit informs.** The board shows that a move exceeds a limit and proposes it anyway; the host decides.
- **Cards have one height**, so that only the visible ones are built and a pointer position gives a place without
  measuring.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Editing a card on the board? | Not in v1; the host opens its own form for the selected card |
| Swimlanes? | Not in v1; they change the geometry and the keys and need a version of their own |
| A later architecture version: a module `model.board` for the data and rules? | Yes, when the architecture is next revised |
| Columns are all built, cards only where visible. Virtualize columns too? | Not until a host has more columns than about 20 |
| May a card with an open proposal be moved again? | No, until the host answers (as `gantt-editing`) |
| Scroll by itself while a drag rests at an edge? | v1 scrolls only while the pointer moves there; a timer needs an animation hook |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host takes the lock of a card for a permission and does not check moves itself | medium | The security section says that the host authorizes each proposal |
| A board with many columns becomes slow, because all columns are built | low | The limit of about 20 columns is stated; columns can be virtualized later without a new interface |
| Moving a card to a far column needs several drags, because the board scrolls only while the pointer moves | low | Keys and buttons reach every column |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing, because the component is used only where a host asks for it. It is taken back by a release without it; no stored data depend on it.
