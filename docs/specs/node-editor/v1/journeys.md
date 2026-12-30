# node-editor: acceptance journeys (feature, v1)

## NJ1 Finish a report

1. The user draws the missing link; it can be undone (`NED-021`, `NED-015`).
2. The user adds a text and arranges everything (`NED-023`, `NED-025`).

## NJ2 Without dragging

1. The user selects a node, presses Link at a port and picks the other end from a list (`NED-022`).
2. The user moves, copies and deletes with the keyboard (`NED-024`).

## NJ3 Refusals

1. The host refuses a change; the view shows the graph as before (`NED-026`).
2. Ports that do not fit cannot be linked, and the reason is known (`NED-010`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `NED-010` to `NED-016` | test | Model tests with the same names; `tests/hostile_graphs.rs` |
| `NED-020` to `NED-028` | test | `tests/graph_components/editors.rs` |
| `NED-029` | test | `every_drawing_of_cards_opens_large_enough_to_read` and `drawings_begin_where_their_requirements_say` in `tests/graph_pages.rs` |
| `NED-020` to `NED-025` | demonstration | The page `node-editor` of the gallery, pictures in light, dark and narrow |
