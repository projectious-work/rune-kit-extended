# marks: acceptance journeys (feature, v1)

## RJ1 Read a contract

1. The user takes the tool for points and presses a place. It gets the number 1, and they write a comment (`MRK-001`, `MRK-010`).
2. They highlight words over two lines (`MRK-002`, `MRK-012`).
3. Somebody adds a sentence before them; the words are still highlighted (`MRK-030`).
4. The words are deleted; the conversation says so (`MRK-031`).

## RJ2 Check a list

1. The user draws around two rows (`MRK-011`).
2. They draw a frame on the empty page and give it a label (`MRK-013`).
3. They scroll and sort the list, and the marks go along (`MRK-003`, `MRK-030`).
4. They delete a row; its mark is lost (`MRK-031`).

## RJ3 Without a mouse

1. The user takes a tool, goes to a text with the down key and to its words with the right key (`MRK-020`, `MRK-021`).
2. With Shift they take one more word, and Enter marks both (`MRK-020`).
3. Escape puts the tool away (`MRK-020`).

## RJ4 An application stores the marks

1. The application refuses a mark; the user reads why, and no mark shows (`MRK-040`).
2. It takes in a mark of somebody else (`MRK-044`).
3. It writes all marks and reads them again (`MRK-042`, `MRK-043`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MRK-001`, `MRK-002`, `MRK-010` to `MRK-013`, `MRK-015` | test | `tests/marks.rs` |
| `MRK-003`, `MRK-030`, `MRK-031`, `MRK-033` | test | `tests/marks.rs` |
| `MRK-005`, `MRK-006`, `MRK-034` | test | `tests/marks_pages.rs`, `tests/marks_views.rs`, `tests/marks_pivot.rs` |
| `MRK-035`, `MRK-036` | test | `tests/marks_views.rs`, `tests/marks_planes.rs`, `tests/marks_charts.rs` |
| `MRK-001` | test | `tests/marks_everywhere.rs`, every view of the library |
| `MRK-004`, `MRK-014`, `MRK-032` | test | `tests/marks.rs` |
| `MRK-020` to `MRK-023` | test | `tests/marks.rs` |
| `MRK-040`, `MRK-041`, `MRK-044` | test | `tests/marks.rs` |
| `MRK-042`, `MRK-043`, `MRK-045`, `MRK-046` | test | `src/model/marks/tests.rs` |
| `MRK-010` to `MRK-013` | demonstration | The page Marks of the gallery in Chromium, with the mouse and with a finger |

The tests named here come from the session that wrote the code. Beside them, every requirement has contract tests in `tests/contract_*/`,
written from this specification alone.
