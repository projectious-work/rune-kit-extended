# gantt-view: acceptance journeys (feature, v2)

## J1 Read a plan

1. A plan with two phases, tasks, a milestone and dependencies of all four types. The tree shows titles and dates; the
   phases span their tasks and show their weighted progress (`GNT-004`, `GNT-005`, `GNT-020`, `GNT-021`).
2. Each row names title, kind, dates, progress and dependencies (`GNT-041`, `GNT-043`).
3. With a work calendar and today, weekends are shaded and today has a line; without them neither (`GNT-023`,
   `GNT-024`).

## J2 By keyboard

1. Tab to the rows; Down, End, Home: the current row moves and is announced (`GNT-030`, `GNT-042`).
2. Left folds a phase: its rows and lines go, one `Folded`. Right opens it. Space does both.
3. `+`, `-` change the zoom; Shift+Right pans; Enter goes to the task; T goes to today (`GNT-025`, `GNT-026`,
   `GNT-031`).

## J3 By pointer

1. Press a row or a bar: it becomes current. Press the triangle: fold.
2. Drag the axis: both sides move; one `ViewportChanged` at the end. The wheel over the tree scrolls both
   (`GNT-020`, `GNT-032`).
3. The zoom buttons and "Go to task" do what the keys do.

## J4 Many tasks

1. 10,000 tasks: only the shown rows are built. Go to the last task: it is shown and current (`GNT-026`, `GNT-027`).

## J5 Bad data and states

1. Each error of `errors` is returned with its code; a chain of 100,000 parents does not overflow (`GNT-001`,
   `GNT-007`, `GNT-008`).
2. Loading, empty and failed show their presets (`GNT-029`).

## J6 Compare with a baseline

1. The host sets a baseline: the rows of the dated tasks say the planned dates and the deviation in days, and gray
   bars stand behind theirs, with a legend; a task without planned dates shows nothing (`GNT-050`, `GNT-052`).
2. The button hides and shows it, one `BaselineShown` each time (`GNT-051`). Another plan leaves it (`GNT-014`).

## J7 See what delays the end

1. The host gives rules: the rows of the critical tasks say so, the others say their slack; bars, arrows and the lines of
   the slack stand on the axis (`GNT-060`, `GNT-061`, `GNT-065`). Without rules nothing of it is there.
2. The button hides and shows it, one `CriticalShown` each time (`GNT-062`).
3. An accepted change makes another task critical (`GNT-063`). A circle through a summary task: the view says that there
   is no critical path (`GNT-064`).

## J8 Read the details

1. A split task with a missed deadline, a task with a broken constraint: the rows say it with their outline numbers, the
   axis has parts, flag and bracket, and no task has moved (`GNT-070`, `GNT-071`, `GNT-072`, `GNT-074`, `GNT-076`).
2. Show the tasks by team: headings and the tasks below them; the numbers stay; an accepted change keeps the groups.
   Groups that share a task are refused (`GNT-073`).
3. At 390 points width the axis has at least 60 percent (`GNT-075`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GNT-001` to `GNT-010` | test | J1 and J5, model tests of the plan |
| `GNT-011` to `GNT-014`, `GNT-050` to `GNT-052` | test | J6 |
| `GNT-020` to `GNT-029` | test | J1, J3, J4 and J5, model tests of the layout |
| `GNT-030` to `GNT-033` | test | J2 and J3 |
| `GNT-040` to `GNT-044` | test | J1 and J2 |
| `GNT-060` to `GNT-065` | test | J7 |
| `GNT-070` to `GNT-076` | test | J8, model tests of the details and groups |
| `GNT-077` | test | The line of controls at 360 points; the picture of the whole view on a desk |
| `GNT-065`, `GNT-075`, `GNT-076`, `GNT-078` | demonstration | The page `planning` of the gallery |
