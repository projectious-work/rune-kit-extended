# kanban-board: acceptance journeys (feature, v2)

## J1 Read a board

1. Three columns, one with a limit, one empty: the tree has a list per column with its count, the empty one says so
   (`KAN-010`, `KAN-011`, `KAN-040`). Repeated and unknown identities are refused (`KAN-002`).
2. 5,000 cards in 6 columns build no more card elements than 60 cards in the same window (`KAN-013`).

## J2 By keyboard

1. Arrows select a card: one `CurrentChanged` per change (`KAN-020`).
2. Enter, Right, Down, Enter: one `Proposed` with from and to; the card stays and says that it waits. Accept, apply and
   set the board: it is in the new column (`KAN-024`, `KAN-030`). Drop at the same place and Escape: no event.
3. Exceed a limit: the column says over the limit, the move is proposed (`KAN-023`, `KAN-025`). Reject: the reason shows
   (`KAN-031`). A locked card says why (`KAN-021`).

## J3 By pointer and buttons

1. Drag a card into another column between two cards: one `Proposed` with "before" the lower card (`KAN-022`).
2. Escape during a drag: no event. A click selects. The buttons move without a drag.

3. While dragging, the card is at the pointer, the column has an edge and the cards below make room (`KAN-060`, `KAN-061`). A
   finger that rests on a card does the same.
4. A closed column: a drop there reports nothing and says why; Right goes past it; its own cards can leave (`KAN-062`).

## J4 Late updates

1. During a drag the host deletes the card, removes the target column or the neighbor: a message, no `Proposed`
   (`KAN-032`). A proposal of a deleted card is gone.

## J5 Lanes

1. Three lanes, one of them empty: each heading says its count, and the columns count all lanes (`KAN-050`, `KAN-051`).
   A card without a lane and a repeated lane are refused.
2. Down at the end of a cell goes to the next lane; Page Up and Page Down go from lane to lane (`KAN-052`).
3. Pick up, Page Down, Enter: one `Proposed` whose places differ in the lane. The buttons and a drag into an empty cell
   do the same (`KAN-053`).
4. Fold a lane: one `LaneFolded`; its cards are gone, its count stays, and the keys pass it by (`KAN-055`).
5. 5,000 cards in 20 lanes build only the lines in view (`KAN-054`). At 390 points width the board scrolls sideways and
   the headings stay (`KAN-056`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `KAN-001` to `KAN-003` | test | J1, model tests of the board |
| `KAN-010` to `KAN-013` | test | J1, view tests with the tree of names |
| `KAN-020` to `KAN-025` | test | J2 and J3 |
| `KAN-030` to `KAN-032` | test | J2 and J4 |
| `KAN-040`, `KAN-041` | test | J1 and J2 |
| `KAN-050` to `KAN-056` | test | J5 |
| `KAN-060` to `KAN-062` | test | J3 |
| `KAN-010`, `KAN-022`, `KAN-031`, `KAN-053`, `KAN-060` to `KAN-062` | demonstration | The page `board` of the gallery |
