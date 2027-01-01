# workbench-examples: acceptance journeys (feature, v2)

## J1 Analytics

1. Choose a product in the Pareto chart: the grid shows only its orders, the time chart follows (`WBX-011`).
2. Select rows: the time chart shows them as a series of their own (`WBX-012`).
3. *Clear filters*: all orders are back and none is selected (`WBX-013`). Edit a revenue and undo it: the charts follow (`WBX-005`).

## J2 Project

1. Choose a task in the plan: the work and the properties are about it (`WBX-020`).
2. Give it to another person until someone is over-allocated: the workbench says who (`WBX-023`).
3. Change its length in the properties and move it in the plan; undo all three by keyboard (`WBX-021`).
4. Type a date that is none: nothing changes, the reason shows (`WBX-022`).
5. Create a task in the plan, name it, move it below another phase and delete it: the properties and the people follow
   (`WBX-024`).
6. Give work to someone else and change its amount in the panel of the people; undo, redo and reset (`WBX-025`, `WBX-021`).

## J3 Report

1. Change the growth and the delay: summary, table, chart and plan show the new values (`WBX-031`).
2. Copy the source: the clipboard holds the new report (`WBX-032`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `WBX-001` to `WBX-005` | test | J1 to J3 and the tests of the gallery |
| `WBX-010` to `WBX-014` | test | J1 |
| `WBX-020` to `WBX-025` | test | J2 |
| `WBX-030` to `WBX-032` | test | J3 |
| `WBX-001`, `WBX-025` | demonstration | The pages of the group *Workbenches* |
