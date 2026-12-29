# log-view: acceptance journeys (feature, v1)

## J1 Keep lines

1. Add more lines than the limit: the oldest are gone, the numbers go on, the counts of the levels fit (`LOG-001`, `LOG-002`).
2. Set a level, a source and a query one after the other, before and after lines arrive: the same lines are shown (`LOG-003`,
   `LOG-004`).
3. Add texts with colours, titles, unfinished sequences, tabs, hidden signs and 60,000 characters: the text is clean, and what was
   cut is counted (`LOG-010` to `LOG-012`).

## J2 Follow and look back

1. Lines arrive: the newest is in view, also when old lines are dropped (`LOG-030`, `LOG-031`).
2. Scroll up while lines arrive: the lines stay where they are, and a button counts the new ones. Press it: the view follows
   again (`LOG-030`, `LOG-032`).

## J3 Find and read

1. Choose `Errors`: only errors are left, and the count says so (`LOG-023`, `LOG-025`).
2. Search for a word and press `Enter` three times: the selection goes from match to match and starts over (`LOG-022`).
3. Move by arrow keys, page keys, `Home` and `End`. Press a row and go on by keys (`LOG-024`).
4. Read the details, copy them, narrow the log to the source and end that (`LOG-021`, `LOG-023`).

## J4 Narrow window, texts and load

1. At 390 points nothing is cut off, and there is room for lines beside the details (`LOG-042`).
2. Replace the messages: the names in the tree change (`LOG-040`).
3. Draw 20,000 lines with a search, and one hostile line with open details (`LOG-013`, `LOG-041`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `LOG-001` to `LOG-004` | test | J1, model tests in `src/model/log/tests.rs` |
| `LOG-010` to `LOG-013`, `LOG-050` | test | J1 and J4, model tests and `tests/log_view.rs` |
| `LOG-020` to `LOG-025` | test | J3, `tests/log_view.rs` |
| `LOG-030` to `LOG-032` | test | J2, `tests/log_view.rs` |
| `LOG-040` to `LOG-042` | test | J4, `tests/log_view.rs` |
| `LOG-020`, `LOG-030` | demonstration | The page `logs` of the gallery |
