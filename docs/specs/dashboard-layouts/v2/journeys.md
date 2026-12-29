# dashboard-layouts: acceptance journeys (feature, v2)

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

## J6 Maximize a panel

1. Press the button in a header: the panel fills the dashboard, one `MaximizedChanged` with it, the focus stays on the
   button, which now shows all panels. Press it again: every divider, scroll position and closed panel is as before
   (`DSH-030` to `DSH-034`).
2. Double click a header, then press Escape: all panels again (`DSH-030`, `DSH-033`).
3. With the focus in the content press Alt+Enter twice: maximized and back, the focus stays in the content. A control that
   uses Escape itself gets it first (`DSH-030`, `DSH-033`).
4. Close the maximized panel: the others show, two events. With one panel left there is no button (`DSH-034`, `DSH-036`).
5. The host maximizes a panel and applies a layout without it: no event, all panels show; an unknown panel is refused
   (`DSH-035`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DSH-001` to `DSH-005` | test | J3 and J4, unit tests of the layout and of its stored form |
| `DSH-010` to `DSH-016` | test | J1 to J3, `tests/dashboard_layouts.rs` |
| `DSH-020` to `DSH-022` | test | J5, `tests/dashboard_layouts.rs` and the tests of `LinkContext` |
| `DSH-030`, `DSH-031`, `DSH-033`, `DSH-034` | test | J6, `tests/dashboard_maximize.rs` |
| `DSH-032` | test | J6 with lists in `tests/dashboard_maximize.rs`, with pictures of the gallery in `tests/workbench_examples.rs` |
| `DSH-035`, `DSH-036` | test | J6, `tests/dashboard_maximize.rs` |
| `DSH-037` | inspection | `DashboardLayout` and `stored_dashboard_layout` have no field for it |
| `DSH-030` | demonstration | The pages `analytics` and `project` of the gallery |
