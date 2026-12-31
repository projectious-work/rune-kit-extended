# network-layouts: acceptance journeys (feature, v2)

## NJ1 Find what a package needs

1. The user types a part of a name and goes to the match with Enter (`NWL-022`).
2. The list names what it is linked with; a press on an entry goes there (`NWL-023`).

## NJ2 Keep the overview

1. The user zooms in; the overview map shows the part in view (`NWL-024`).

## NJ3 Keyboard only

1. The user walks from node to node, opens one and clears the selection (`NWL-021`).

## NJ4 Bad and large data

1. Ten thousand nodes are drawn (`NWL-025`). Doubled identities and unknown ends are refused (`NWL-014`, `NWL-026`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `NWL-030` | test | `nwl_030_nodes_stay_large_enough_to_see` in `src/view/graph/dots.rs` |
| `NWL-030` | demonstration | The pictures `network-rings` (40 percent) and `network-selected` of `tests/graph_components/networks.rs` |
| `NWL-010` to `NWL-016` | test | Model tests with the same names; `tests/hostile_graphs.rs` |
| `NWL-020` to `NWL-028` | test | `tests/graph_components/networks.rs` |
| `NWL-031` | test | `tests/graph_components/network_edits.rs` |
| `NWL-032` | test | `an_arrangement_keeps_a_new_package` in `tests/graph_pages.rs` |
| `NWL-029` | demonstration | The page `networks` of the gallery, pictures in light, dark and narrow |
