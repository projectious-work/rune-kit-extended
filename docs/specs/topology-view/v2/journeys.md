# topology-view: acceptance journeys (feature, v2)

## TJ1 Find the cause

1. A report says that the database failed. The view starts there, and the list names it first (`TPV-020`, `TPV-027`).
2. The user shows problems only and sees what depends on it (`TPV-021`).

## TJ2 Keep an eye on it

1. A new report arrives; only the states change (`TPV-025`).
2. The user closes a group and still sees its counts (`TPV-022`).

## TJ3 Keyboard only

1. The user reaches a system, a group and a connection (`TPV-023`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TPV-010` to `TPV-014` | test | Model tests with the same names; `tests/hostile_graphs.rs` |
| `TPV-020` to `TPV-026` | test | `tests/graph_components/topologies.rs` |
| `TPV-027` | test | `every_drawing_of_cards_opens_large_enough_to_read` and `drawings_begin_where_their_requirements_say` in `tests/graph_pages.rs` |
| `TPV-027` | demonstration | The page `topology` of the gallery, pictures in light, dark and narrow |
| `TPV-031` | test | `tests/graph_components/topology_edits.rs` |
| `TPV-030` | inspection | `TopologyState::set_topology` takes only a checked `Topology` |
