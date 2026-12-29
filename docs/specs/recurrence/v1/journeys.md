# recurrence: acceptance journeys (feature, v1)

## J1 Set a rule

1. A user turns "never" into "every 2 weeks on Tue, Thu, 11 times" with presses only and reads the sentence (`REC-030`,
   `REC-033`).
2. For each first date of a month, each choice of each frequency gives a valid rule (`REC-031`). The last date goes by steps
   (`REC-032`). A disabled field changes nothing (`REC-034`).

## J2 Change one date or all

1. The user moves one date; the host applies it to this one, and the others stay (`REC-010`, `REC-011`).
2. The host applies it to all; the rule and the exceptions follow (`REC-012`).

## J3 Read an agenda and a year

1. The agenda lists four weeks; the keys go through it; paging leaves no gap; an empty one says so (`REC-020` to `REC-022`).
2. The year says how many appointments a day has; a press opens the day (`REC-023`).

## J4 Rules from other calendars

1. The usual rules are read and written unchanged; unknown parts, a wrong end and numbers out of range are refused with their
   reason (`REC-004` to `REC-006`).
2. Thousands of dates are cut and said (`REC-013`); a range far away is found at once (`REC-003`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `REC-001` to `REC-006` | test | J4, model tests |
| `REC-010` to `REC-013` | test | J2 and J4, model tests |
| `REC-020` to `REC-023` | test | J3 |
| `REC-030` to `REC-034` | test | J1 |
| `REC-023`, `REC-030` | demonstration | The page `appointments` of the gallery |
