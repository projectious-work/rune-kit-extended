# kanban-board: overview (feature, v2)

Non-normative. Requirements (`KAN-NNN`) are in `requirements.md`; names in `interfaces.toml`; changes from v1 in `CHANGES.md`.

## Goal

Users move cards between columns by pointer or keyboard, and the application decides about each move. Teams can split a
board into rows, such as one per team (F-97).

## Scope and non-goals

Module `view.patterns`, Cargo feature `patterns`: a board of host-owned columns and cards, a selection, moving a card
within and between columns and lanes, lanes that fold, work-in-progress limits shown in text, pending and refused moves.

The architecture names no module for boards. `view.patterns` holds the components that need no time, plot or plan
model; `view.planning` draws plans over time and needs `model.time`, `model.plot` and `model.plan`, none of which a
board uses, and the roadmap gives F-39 only the dependency F-06 (navigation and states). The architecture has no
`model.*` module for boards either, so the board's data and move rules are plain Rust beside the view, in
`view/patterns/kanban/model.rs`, without any Rune type.

**Non-goals:** editing, creating or deleting cards and columns; creating, renaming or moving lanes; limits of a lane; moving columns; moving several cards;
filtering; collapsing columns.

## Success criteria

- A host shows its board and answers a proposed move with fewer than 200 lines of its own code; the page `board` of the
  gallery is the measure.
- Every move that is possible with the pointer is possible with keys and with buttons (journeys J2 and J3).
- A board without lanes and without a held card gives the same tree of names as v1.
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
- **A lane is a list of its own beside the columns.** `Board::with_lanes` takes it; `Board::new` stays. Making a lane from
  a field such as the assignee inside the board would hide which value a move changes.
- **A card without a lane is an error** on a board with lanes. A lane "without a team" made by the board would need a
  name and a meaning when a card is moved there; both belong to the host.
- **One list of lines.** Lanes are built as lines of cards with a heading and an end, so that the whole board scrolls up
  and down as one and only the lines in view are built. Columns with scroll positions of their own would hide which
  cards belong to one lane.
- **The heading stays at the left edge** of a board that scrolls sideways, so that a phone shows the lane beside each column.
- **A limit informs.** The board shows that a move exceeds a limit and proposes it anyway; the host decides.
- **Cards have one height**, so that only the visible ones are built and a pointer position gives a place without
  measuring.

- **A closed column is a list of the host, not a rule in the board.** The host gives it with each view, so it can depend on the
  card that `holding` names, such as "Done takes only cards from Doing". It informs like a lock; the host checks each move.
- **The target is blue, not in the accent**, because the accent of a brand can be red, which would say the opposite.
- **Room for the card on boards without lanes only.** The rows of a lane go through all columns, so room in one cell would push
  the cards of all others; there a line marks the place.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Editing a card on the board? | Not in v1; the host opens its own form for the selected card |
| Does a limit count for a lane? | No, for the column over all lanes, folded ones too |
| Do the arrows leave a lane? | Yes: Up and Down go on in the next open lane of the column; Page Up and Page Down go from lane to lane |
| Can a card be dropped into a folded lane? | No; the user opens it first |
| A later architecture version: a module `model.board` for the data and rules? | Yes, when the architecture is next revised |
| Columns are all built, cards only where visible. Virtualize columns too? | Not until a host has more columns than about 20 |
| May a card with an open proposal be moved again? | No, until the host answers (as `gantt-editing`) |
| Scroll by itself while a drag rests at an edge? | v1 scrolls only while the pointer moves there; a timer needs an animation hook |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host takes the lock of a card for a permission and does not check moves itself | medium | The security section says that the host authorizes each proposal |
| A board with many columns becomes slow, because all columns are built | low | The limit of about 20 columns is stated; columns can be virtualized later without a new interface |
| A host takes no notice of the lane of a proposed place and the card jumps back | medium | `CardMove` carries the lane in both places, and `applied` sets it |
| Moving a card to a far column needs several drags, because the board scrolls only while the pointer moves | low | Keys and buttons reach every column |

## Open points

None.

## Release and rollback

`Place` has the field `lane`, `BoardCard` the field `lane` and `BoardEvent` the variant `LaneFolded`; a host that writes a
`Place` or matches on every event adds them. The texts of the lanes stand in `SwimlaneMessages`, beside `Messages`. A host
that gives no lanes and closes no column sees a difference only while a card is dragged. Taking it back means giving no lanes; no stored data depend on it.
