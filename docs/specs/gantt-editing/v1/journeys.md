# gantt-editing: acceptance journeys (feature, v1)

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
