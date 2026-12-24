# dashboard-layouts: acceptance journeys (feature, v1)

## J1 Arrange by keyboard

1. Focus the move handle of a panel; an arrow swaps it with its neighbor: one `LayoutChanged`, focus stays
   (`DSH-010`, `DSH-011`, `DSH-014`). Shift with an arrow splits the neighbor.
2. Focus a divider and press an arrow: the share changes, one event.

## J2 Arrange by pointer

1. Drag a divider: no event while dragging, one on release; back to the start gives none (`DSH-011`).
2. Drag a panel onto another: they swap, one event. A drop of another dashboard is ignored (`DSH-013`).

## J3 Close and restore

1. Close a panel: it is listed as closed; restore it: it returns beside its neighbor (`DSH-003`).
2. Close all panels, then restore one (`DSH-015`).

## J4 Keep a layout

1. Keep the layout of an event, change the dashboard, apply it again: as before (`DSH-001`). With `serde`, also after
   storing and reading it (`DSH-004`).
2. Apply one with version 99, an unknown panel or a panel twice: an error, nothing changes (`DSH-002`). A stored text that is no layout is an
   error of reading (`DSH-005`).

## J5 Linked panels

1. A panel selects rows: one event naming it; the same selection again gives none; the other panels follow
   (`DSH-020` to `DSH-022`).
