# kanban-board: overview (feature, v1)

Non-normative. Requirements (`KAN-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users move cards between columns by pointer or keyboard, and the application decides about each move.

## Scope

Module `view.patterns`, Cargo feature `patterns`: a board of host-owned columns and cards, a selection, moving a card
within and between columns, work-in-progress limits shown in text, pending and refused moves.

The architecture names no module for boards. `view.patterns` holds the components that need no time, plot or plan
model; `view.planning` draws plans over time and needs `model.time`, `model.plot` and `model.plan`, none of which a
board uses, and the roadmap gives F-39 only the dependency F-06 (navigation and states). The architecture has no
`model.*` module for boards either, so the board's data and move rules are plain Rust beside the view, in
`view/patterns/kanban/model.rs`, without any Rune type.

Not in scope: editing, creating or deleting cards and columns; swimlanes; moving columns; moving several cards;
filtering; collapsing columns.

## Design notes

- **As `gantt-editing`:** one action, one proposal; `accept` and `reject` by number; editing is off until the host turns
  it on; locked items; a mode for keys with buttons that do the same, so that no action needs a drag (WCAG 2.2, 2.5.7).
- **A position is a neighbor**, "before card X" or "at the end", never a number: a number means something else after
  the host inserts a card.
- **A limit informs.** The board shows that a move exceeds a limit and proposes it anyway; the host decides.
- **Cards have one height**, so that only the visible ones are built and a pointer position gives a place without
  measuring.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| K1 | Editing a card on the board? | Not in v1; the host opens its own form for the selected card |
| K2 | Swimlanes? | Not in v1; they change the geometry and the keys and need a version of their own |
| K3 | A later architecture version: a module `model.board` for the data and rules? | Yes, when the architecture is next revised |
| K4 | Columns are all built, cards only where visible. Virtualize columns too? | Not until a host has more columns than about 20 |
| K5 | May a card with an open proposal be moved again? | No, until the host answers (as `gantt-editing`) |
| K6 | Scroll by itself while a drag rests at an edge? | v1 scrolls only while the pointer moves there; a timer needs an animation hook |
