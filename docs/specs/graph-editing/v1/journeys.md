# graph-editing: acceptance journeys (feature, v1)

## GJ1 Somebody changes the team

1. The user drags a card to another one, reads "Below Dan" and drops it (`GRE-022`, `GRE-030`).
2. The user takes it back and does it again (`GRE-010`, `GRE-012`).

## GJ2 Keyboard only

1. The user adds a card, gives it a name, moves it and picks another entry above it from a list (`GRE-024`, `GRE-025`,
   `GRE-031`).

## GJ3 Links in a network

1. The user moves a node; the others stay (`GRE-032`). The user draws a link and removes another one (`GRE-033`).

## GJ4 Systems

1. The user drags a system into a group, connects it and names the connection (`GRE-034`, `GRE-035`).
2. A new report arrives; the change stays (`GRE-013`, `GRE-036`).

## GJ5 On a phone

1. The user selects a card and drags it with a finger; without a selection the finger moves the picture (`GRE-023`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GRE-010` to `GRE-015` | test | `src/model/graph/tests_edit.rs`; `tests/hostile_graphs.rs` |
| `GRE-020` to `GRE-025`, `GRE-028` | test | `tests/graph_components/tree_edits.rs`, `network_edits.rs` and `topology_edits.rs`, tests with the same numbers |
| `GRE-026` | test | `gre_030_a_card_dropped_on_another_one_goes_below_it`, `gre_032_a_node_follows_the_pointer_and_the_others_stay` |
| `GRE-029` | test | `gre_025_a_double_press_gives_a_name`; the tests of Enter in `tests/graph_components` |
| `GRE-027` | test | `gre_031_entries_are_added_and_deleted` |
| `GRE-030`, `GRE-031` | test | `tests/graph_components/tree_edits.rs` |
| `GRE-032`, `GRE-033` | test | `tests/graph_components/network_edits.rs`; `an_arrangement_keeps_a_new_package` in `tests/graph_pages.rs` |
| `GRE-034` to `GRE-036` | test | `tests/graph_components/topology_edits.rs`; `a_report_keeps_a_deleted_system` in `tests/graph_pages.rs` |
| `GRE-040` | test | The pictures of editing on a phone in `tests/graph_components`, which fail for a box outside of the window |
| `GRE-020` to `GRE-036` | demonstration | The pages `tree-diagram`, `networks` and `topology` of the gallery |
