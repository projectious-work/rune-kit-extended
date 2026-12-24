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
