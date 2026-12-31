# resource-scheduler: acceptance journeys (feature, v1)

## J1 Read who is taken when

1. Rows with names stay in view; bookings stand at their time in each row that they need (`RSC-010`, `RSC-011`).
2. Overlaps are marked and counted; closed hours are grey and said (`RSC-013`, `RSC-014`).
3. 3,000 resources open and scroll (`RSC-012`).

## J2 Book and move

1. Enter on a free slot asks for a booking (`RSC-016`).
2. A drag to another time and row gives one proposal; after the yes of the host the booking stands there (`RSC-020`).
3. The same by keys and buttons (`RSC-015`, `RSC-023`).

## J3 A time that is taken

1. A drag onto another booking is refused, and the reason names it (`RSC-021`).
2. By keys the user goes on to a free time (`RSC-021`).
3. A meeting with a room and a person moves only where both are free (`RSC-022`).

## J4 On a phone

1. A finger pans until a booking is chosen, then drags it; the buttons have 44 points (`RSC-024`).
2. The buttons page, go to today and change the zoom (`RSC-018`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RSC-001` | test | Model tests |
| `RSC-010` to `RSC-018` | test | J1, J2 and J4 |
| `RSC-020` to `RSC-025` | test | J2 to J4 |
| `RSC-030` | inspection | Review of texts and colors, and `cargo xtask fitness` |
| `RSC-010`, `RSC-021` | demonstration | The page `bookings` of the gallery |
