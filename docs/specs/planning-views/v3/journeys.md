# planning-views: acceptance journeys (feature, v3)

## J1 Who is over-allocated

1. Two resources with work and shares: cells show load and capacity; holidays and weekends have none. Two tasks that
   overlap within the capacity are no conflict (`PLV-005` to `PLV-007`).
2. An over-allocated day says by how much and which tasks. By keyboard: arrows to it, Enter, the list, a task becomes
   current (`PLV-022`, `PLV-023`, `PLV-051`).
3. Weeks add up and keep the conflict of a day (`PLV-008`).

## J2 A month

1. Tasks across weeks continue; non-working days are named; weeks start as the host says (`PLV-030`, `PLV-031`,
   `PLV-034`).
2. A day with many tasks shows "+N more"; by keyboard the list reaches all of them (`PLV-032`, `PLV-033`).
3. Week mode; today only when given (`PLV-052`).

## J3 A roadmap

1. Lanes from summary tasks, packed rows, milestones; host lanes (`PLV-040`, `PLV-041`, `PLV-043`).
2. By keyboard through rows and bars; zoom keeps the middle (`PLV-042`, `PLV-053`).

## J5 A host with all four views

1. The gallery shows one plan as plan, roadmap, calendar and resources; the chosen task stays chosen (`PLV-051`).
2. A change that the host accepts in the Gantt view shows in the other views (`PLV-050`).

## J6 Tasks move on the roadmap

1. Drag a mark: a box shows the new days, then one proposal. Drag an end: only that end changes (`PLV-060`, `PLV-061`).
2. Drag it into another lane: it becomes a part of that phase and keeps its days (`PLV-062`).
3. M, Right, Enter; M, Down, Enter; the buttons do the same. Escape proposes nothing (`PLV-063`, `PLV-064`, `PLV-071`).
4. A summary task has no mark; a milestone, a locked and a waiting task say what is not possible (`PLV-065`).
5. Without `editable` none of this does anything (`PLV-066`).

## J7 Tasks move in the calendar

1. Drag a bar to another week; drag its real end; the edge that a week cuts moves the whole (`PLV-067`, `PLV-068`).
2. V, Down, Left, Enter; S and E; the buttons; a task from the list of a day (`PLV-069`).
3. On a phone a finger moves only the chosen task (`PLV-070`).

## J8 Work changes in the resource view

1. Drag the work of a cell to other days, or into the row of someone else: one proposal each (`PLV-073`, `PLV-074`, `PLV-081`).
2. M, A, G and Delete, and the buttons: the preview says on how many days it is too much (`PLV-075`, `PLV-076`).
3. A locked, a waiting and a task without work say why nothing changes; without `editable` nothing does (`PLV-077`, `PLV-078`).
4. In columns of a week the work moves by days too; on a phone a finger moves only the chosen task (`PLV-079`, `PLV-080`).
5. The host accepts, undoes and resets (`PLV-072`).

## J4 Large and bad data

1. Thousands of tasks and resources build only what is shown (`PLV-054`).
2. Each new error is returned with its code; loading, empty and failed show presets (`PLV-055`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PLV-001` to `PLV-010` | test | J1, model tests of the loads |
| `PLV-020` to `PLV-024` | test | J1 |
| `PLV-030` to `PLV-034` | test | J2 |
| `PLV-040` to `PLV-044` | test | J3 |
| `PLV-050` to `PLV-059` | test | J4 and J5 |
| `PLV-060` to `PLV-066`, `PLV-071` | test | J6 |
| `PLV-067` to `PLV-070` | test | J7 |
| `PLV-072` to `PLV-081` | test | J8, model tests of the changes |
| `PLV-063`, `PLV-069`, `PLV-075` | demonstration | The pages `roadmap`, `calendar` and `resources` of the gallery |
