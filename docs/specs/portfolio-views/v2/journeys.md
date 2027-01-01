# portfolio-views: acceptance journeys (feature, v2)

## J1 Compare projects

1. Three projects share Mira: each line says name, dates and finished share; two say how many days are overloaded, one that a
   date is not kept (`PFV-003`, `PFV-006`, `PFV-010`, `PFV-011`).
2. Choose the first project: below stand Mira, the days, the excess and both projects. The third project has no conflict
   (`PFV-005`, `PFV-031`).
3. Press "Open project": one `Activated`; no plan has changed (`PFV-032`).

## J2 Compare scenarios

1. Show the scenario "App later": one `ScenarioChanged`; the app says "21 days later" and has the thin line of its first dates
   (`PFV-012`, `PFV-013`).
2. The mode scenarios shows the ends side by side, the line of all projects above, and "not part of it" for a missing project
   (`PFV-004`, `PFV-020`).

## J3 Shared capacity

1. The mode shared capacity has a line for each person with the load by period; the overloaded ones are marked (`PFV-030`).

## J4 Keys, size and states

1. Down, End, Up, Enter, Right, Left and Escape reach every line and scenario; one entry is selected (`PFV-040`).
2. 200 projects: only the lines in view are built; End brings the last one into view (`PFV-041`).
3. At 390 points width all three modes stay within the width (`PFV-042`).
4. No projects, failed data and a repeated scenario (`PFV-002`, `PFV-043`). Projects with a stroke in their identity stay apart
   (`PFV-001`).

## J5 Move a project

1. Drag a bar: a dashed bar, the new dates and the overloaded days, then one proposal; the other scenarios stay (`PFV-050`,
   `PFV-051`, `PFV-055`, `PFV-058`). A press only selects (`PFV-052`).
2. M, Right, PageDown, Enter; the buttons do the same; Escape proposes nothing (`PFV-053`).
3. A locked, a waiting and an undated project say why; without `editable` nothing moves (`PFV-054`, `PFV-056`).
4. On a phone a finger moves only the chosen project (`PFV-057`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PFV-001` to `PFV-006` | test | Model tests of the portfolio |
| `PFV-010`, `PFV-013`, `PFV-031`, `PFV-032` | test | J1 and J2 |
| `PFV-012` | test | Model test of the axis |
| `PFV-020`, `PFV-030` | test | J2 and J3 |
| `PFV-033` | test | J2 with the scenario chosen from the bar, on a desk and on a phone |
| `PFV-040` to `PFV-043` | test | J4 |
| `PFV-050` to `PFV-058` | test | J5, model test of the moved portfolio |
| `PFV-044` | analysis | The check for texts in the source |
| `PFV-011`, `PFV-013`, `PFV-030`, `PFV-042`, `PFV-051` | demonstration | The page `portfolio` of the gallery |
