# diagram-view: acceptance journeys (feature, v3)

## J1 Look at a diagram

1. The host sets Mermaid text; the drawing shows (`DGM-010`, `DGM-013`).
2. Buttons and keys zoom, pan, fit and show 100% (`DGM-001`, `DGM-002`, `DGM-005`); a drag pans (`DGM-003`).
3. The text changes a label: the view stays. It grows: the view starts with a first look (`DGM-004`).

## J2 Text that cannot be drawn

1. An unknown type, too many items or too deep nesting shows a message and the text (`DGM-012`).
2. Too long text, or a line above `paragraph_effort`, is refused and the old drawing stays (`DGM-011`).

## J3 Walk a graph

1. Nodes and links show; a press selects and reports once (`DGM-020`, `DGM-022`).
2. By keyboard along links, to the ends, Enter and Escape; the list follows (`DGM-023`, `DGM-024`).
3. A node with an error says so (`DGM-025`).

## J4 Large and bad data

1. Thousands of nodes build only those near the pane (`DGM-026`).
2. Duplicate or unknown identities and bad positions are refused (`DGM-021`).

## J5 Look at a large diagram on a phone

1. A flowchart wider than the phone opens at its actual size and shows its first box, not all of it in tiny (`DGM-006`).
2. The user pans on to the rest, without a jump at the first move (`DGM-006`).
3. The user fits: all of it shows, also after the window changes its size (`DGM-006`).

## J6 Change a graph

1. The user drags a node; its lines follow, and it stops in the row of another one (`DGM-030`, `DGM-031`).
2. The user draws a link from the handle or picks its end from a list, names it and deletes it (`DGM-032`, `DGM-033`).
3. The user adds a node with the keyboard, moves it, deletes it and takes all of it back (`DGM-034`, `DGM-035`).
4. The user deletes the last node and adds a first one (`DGM-036`), and still pans and fits (`DGM-037`).
5. The application refuses a change, and nothing moves (`DGM-030`, `DGM-038`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DGM-001` to `DGM-005` | test | J1 and J3 |
| `DGM-006` | test | J5, and the page `diagrams` of the gallery at the width of a phone |
| `DGM-010` to `DGM-013` | test | J1 and J2, tests with hostile texts |
| `DGM-014` | test | View test of the presets |
| `DGM-020` to `DGM-025` | test | J3 and J4 |
| `DGM-026` | test | J4 |
| `DGM-030` to `DGM-038` | test | J6, and 3,000 random changes with their undo |
| `DGM-003`, `DGM-010`, `DGM-030` | demonstration | The page `diagrams` of the gallery |
