# appointment-editing: acceptance journeys (feature, v2)

## J1 Change with the menu

1. The second button on an appointment opens its menu; so do the menu key and the button "More actions" (`APE-001`).
2. It is shown as tentative, gets another category and a reminder, and becomes private (`APE-002`, `APE-040`).
3. For a stand-up that repeats, the view asks which dates are meant (`APE-004`).
4. The host refuses an edit; the reason stands above the calendar, or in the form with what was typed (`APE-009`).

## J2 Add, copy and delete

1. A free time offers a new appointment; the form opens with the time (`APE-006`).
2. Ctrl+C, a press on another day and Ctrl+V give a copy there (`APE-007`).
3. Delete takes an appointment away, or some of its dates (`APE-005`).

## J3 Fill in the form

1. Title, place and guests are typed; Enter saves (`APE-020`, `APE-025`).
2. An end before the start is said, and nothing is lost (`APE-023`).
3. A rule makes dates; a change from Thursday on leaves the dates before as they were (`APE-012`, `APE-024`).

4. Someone else changes the place meanwhile; saving another title keeps it (`APE-028`).
5. An invitation has a very long note. The form shows its beginning; another place is saved, and the note stays (`APE-029`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `APE-001` to `APE-009` | test | J1 and J2 |
| `APE-010` to `APE-016`, `APE-030` | test | Model tests |
| `APE-020` to `APE-029`, `APE-031` | test | J3 |
| `APE-040` | test | J1 |
| `APE-041` | inspection | Review of texts and colors, and `cargo xtask fitness` |
| `APE-001`, `APE-020` | demonstration | The page `appointments` of the gallery |
