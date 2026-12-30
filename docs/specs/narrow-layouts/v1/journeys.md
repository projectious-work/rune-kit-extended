# narrow-layouts: acceptance journeys (feature, v1)

All windows are headless, 390 points wide unless said otherwise.

## J1 A table on a phone

1. The grid shows cards with title, columns and values; at 900 points it shows the table (`NAR-001`, `NAR-002`).
2. Tap a card, then a value twice: it can be edited, and the change is reported. Make the window wide: the row is still selected (`NAR-002`, `NAR-003`).
   Press "Edit" on a card: its values stand as fields, and one tap opens the editor; "Done" makes the card dense again (`NAR-003`).
3. Go through values and cards with the arrow keys and edit with Enter (`NAR-003`).
4. Choose an order above the cards: they change their order, and the button names the column (`NAR-004`).
5. Group the rows and fold a group (`NAR-005`). Turn on boxes and select several cards and all (`NAR-006`).
6. Open a row that has rows below it, and the details of another (`NAR-007`).

7. A pivot table with two row fields shows them in one column at 360 points, the second one further in; the keys and events are those at
   900 points, where each has its column (`NAR-008`).

## J2 A dashboard on a phone

1. The panels stand below each other in the order of the layout; when wide they stand beside each other as before (`NAR-010`, `NAR-011`).
2. Fold a panel by a tap and by Enter, open it again (`NAR-012`). Fill the stack with one, then close one (`NAR-013`).

## J3 A toolbar without room

1. At 200 points two tools show and the others stand in the menu; at 600 all show and the button is gone (`NAR-020`, `NAR-021`).
2. Turn a switch on in the menu: its event comes, and the menu shows its state (`NAR-022`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `NAR-001` to `NAR-007` | test | J1, `tests/narrow_layouts.rs`, which also counts the cards that are built (Quality) |
| `NAR-008` | test | J1, `tests/pivot_tables.rs` |
| `NAR-010` to `NAR-013` | test | J2, `tests/narrow_dashboard.rs` |
| `NAR-020` to `NAR-022` | test | J3, `tests/narrow_dashboard.rs` |
| `NAR-030` | test | names and sizes in J1 to J3 |
