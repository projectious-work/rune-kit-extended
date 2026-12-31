# gantt-editing: acceptance journeys (feature, v3)

## J1 By keyboard

1. Without `editable`, M, S, E, P, L and Delete do nothing (`GED-010`).
2. M, Right, Right, Enter: one proposal with the old and the new days; the task is pending, the plan unchanged. The
   host accepts and sets the applied plan; the inverse gives the old one (`GED-002`, `GED-023`, `GED-030`).
3. S and E change one end; P changes the progress; Escape proposes nothing (`GED-004`, `GED-012`, `GED-022`).
4. L, Down, Right, Enter: a dependency of another type. Delete, Enter: it is proposed for deletion (`GED-020`).

## J2 By pointer

1. Drag a bar: preview, then one proposal. Drag the grips of start, end and progress (`GED-040`).
2. Drag a handle to another bar: the ends give the type. Press a line, then Apply: deletion (`GED-041`).
3. The buttons do all of this without a drag (`GED-020`). A cancelled gesture proposes nothing.
4. Inside a scrolling page, a touch drag of a bar moves it and not the page (`GED-042`).

## J3 What is refused

1. A summary task, a locked task and a pending one say why they keep their values; a milestone only moves
   (`GED-011`, `GED-030`).
2. A dependency that closes a cycle names the tasks and is not proposed (`GED-024`).

## J4 The host rejects

1. The reason is shown with the task and announced; the plan is as before; Dismiss removes it; a second answer is
   `Stale` (`GED-032`, `GED-033`).

## J5 Details of a task

1. With editing but without the details, X, J, D and C do nothing and have no buttons (`GED-056`).
2. X, Right, Down, Enter: one proposal with a longer pause; the host applies it and the inverse restores the plan
   (`GED-050`, `GED-051`, `GED-059`). The Join button takes the pause out again.
3. D, Right, Enter moves the deadline; the preview says by how many days it is missed. Delete, Enter clears it. An
   unchanged one and Escape propose nothing (`GED-052`, `GED-055`).
4. C, Down through the kinds, Right, Enter: a constraint (`GED-053`).
5. A summary task, a locked task, a task of one day and one without a pause say why not (`GED-054`).
6. Moving a task past its deadline: the preview says so, and `breaks` names the task (`GED-057`).
7. The host gives a plan with another deadline during the action: the preview is gone (`GED-058`).

## J6 Tasks come, go and move in the tree

1. N, a title, Enter: one proposal with a new task below the current one, which waits in its row; the host accepts it. Shift+N
   does so for a milestone. Escape and an empty title create nothing, and a rejection takes the row away (`GED-076`, `GED-077`).
2. F2, a title, Enter: the title changes. Two presses on the row do the same, and a press elsewhere keeps what was written
   (`GED-078`).
3. Delete on a summary task: its parts and dependencies go too, and the inverse brings them back (`GED-072`, `GED-079`).
4. Alt+Shift with an arrow: up, down, deeper, higher; at the end the view says that there is no such place (`GED-080`).
5. Drag a row between two others, onto one and below all; into its own part and Escape propose nothing (`GED-081`, `GED-082`).
6. A locked task keeps title, place and existence. With groups the view says why nothing can be created. Without the switch none
   of these keys does anything (`GED-083`, `GED-084`).
7. On a phone a finger scrolls the rows and moves the chosen one (`GED-085`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GED-001` to `GED-005` | test | J1, model tests of the changes |
| `GED-010` to `GED-012` | test | J1 and J3 |
| `GED-020` to `GED-024` | test | J1, J2 and J3 |
| `GED-030` to `GED-033` | test | J1 and J4 |
| `GED-040` to `GED-043` | test | J2 and J1 |
| `GED-050` to `GED-059` | test | J5, model tests of the details |
| `GED-070` to `GED-075` | test | Model tests of the tree and of changes by several people |
| `GED-076` to `GED-085` | test | J6 |
| `GED-060`, `GED-061` | test | The line of actions with and without a task, on a desk and at 360 points |
| `GED-020`, `GED-052`, `GED-059`, `GED-076` to `GED-081` | demonstration | The page `planning` of the gallery |
