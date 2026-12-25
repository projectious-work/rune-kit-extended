# critical-path: acceptance journeys (feature, v1)

## J1 See what delays the end

1. The host calculates a plan and hands the marks to the network view; critical tasks and links are marked and their
   names say so (`CRP-020`, `CRP-023`, `CRP-024`, `CRP-050`).

## J2 Read the slack

1. Each task with a time has a text: critical, nearly critical, slack or finished (`CRP-022`, `CRP-051`).

## J3 Dates that break dependencies

1. The broken dependencies are listed, the earliest times keep them, and no host data change (`CRP-001`, `CRP-025`).

## J4 Bad and large data

1. A cycle through a summary, a calendar without work and a time beyond the calendar are refused; 10,000 tasks are
   calculated (`CRP-040`, `CRP-041`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CRP-001` | test | J3 |
| `CRP-010` to `CRP-014` | test | Model tests with weekends, holidays, clock changes and progress |
| `CRP-020` to `CRP-024` | test | J1, model tests with plans calculated by hand |
| `CRP-025` | test | J3 |
| `CRP-030` to `CRP-032` | test | J4, model tests of summary tasks |
| `CRP-040` | test | J4 |
| `CRP-041` | analysis | Review of the passes; J4 calculates 10,000 tasks |
| `CRP-050`, `CRP-051` | test | J1 and J2 |
| `CRP-050` | demonstration | The page `network` of the gallery |
