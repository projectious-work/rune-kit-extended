# tree-diagram: acceptance journeys (feature, v1)

## TJ1 Find a team

1. The user opens a person and sees who is below, without losing the place (`TRD-020`).
2. The user closes the entry again; the selection moves to it (`TRD-023`).

## TJ2 Keyboard only

1. The user walks through all levels, opens and closes with Space (`TRD-021`, `TRD-022`).

## TJ3 Large and bad data

1. Ten thousand entries are drawn (`TRD-026`); a hierarchy with a cycle is refused (`TRD-012`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TRD-010` to `TRD-013` | test | Model tests with the same names; `tests/hostile_graphs.rs` |
| `TRD-020` to `TRD-028` | test | `tests/graph_components/trees.rs` |
| `TRD-032` | test | `trd_032_a_phone_can_have_its_own_direction` in `tests/graph_components/trees.rs` |
| `TRD-031` | test | `every_drawing_of_cards_opens_large_enough_to_read` and `drawings_begin_where_their_requirements_say` in `tests/graph_pages.rs` |
| `TRD-029`, `TRD-030` | test | Names and levels in the accessibility tree, `trees.rs` and the story `graph.tree.down` |
