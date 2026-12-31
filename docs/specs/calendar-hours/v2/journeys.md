# calendar-hours: acceptance journeys (feature, v2)

## J1 Read a week

1. A week opens at the hours of work; appointments stand at their times, overlapping ones beside each other, long ones above
   (`CHR-010` to `CHR-012`).
2. The present is a line; today is marked (`CHR-015`). Another zone moves the times, not the instants (`CHR-016`).
3. A crowded hour says how many more there are and opens the day (`CHR-014`, `CHR-023`).

## J2 Go through it by keyboard

1. Arrows, Page keys, Home, End, T, N and P go to days, times and appointments, and each place is said (`CHR-020`).
2. Enter chooses, then opens; on a free slot it asks for an appointment (`CHR-021`, `CHR-022`).

## J3 Move an appointment

1. A drag shows the new time; its end gives one proposal; the host refuses it with a reason (`CHR-030`).
2. The end goes by its handle (`CHR-031`); keys and buttons do the same (`CHR-033`); Escape gives up (`CHR-034`).
3. A locked one stays and says why (`CHR-035`). A schedule that changes meanwhile ends the change (`CHR-037`).

## J4 On a phone

1. 390 points show three days with buttons of 44 points (`CHR-013`, `CHR-041`).
2. A finger scrolls until an appointment is chosen, then drags it (`CHR-032`).
3. A month has dots and the list of the chosen day (`CHR-017`).

## J5 Look at what matters

1. The work week shows the working days, and the arrows leave out the others (`CHR-050`). The number of the week is said
   (`CHR-051`).
2. A finer time scale gives short appointments room and stays at the same time of day (`CHR-052`).
3. The small month goes to a day, a category is hidden, and the search goes from match to match (`CHR-060` to `CHR-062`).
4. Ctrl+G asks for a date (`CHR-063`).

## J6 Draw a new time

1. A drag over three slots asks for an appointment of that length (`CHR-053`).
2. The start of an appointment goes by its handle and its button (`CHR-038`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CHR-001` to `CHR-003` | test | Model tests, J1 |
| `CHR-010` to `CHR-019` | test | J1 and J4 |
| `CHR-020` to `CHR-024` | test | J2 |
| `CHR-030` to `CHR-037` | test | J3 and J4 |
| `CHR-038`, `CHR-050` to `CHR-053`, `CHR-060` to `CHR-063` | test | J5 and J6 |
| `CHR-040`, `CHR-041` | test | J2 and J4 |
| `CHR-042` | inspection | Review of texts and colors, and `cargo xtask fitness` |
| `CHR-010`, `CHR-041` | demonstration | The page `appointments` of the gallery |
