# diagram-view: acceptance journeys (feature, v1)

## J1 Look at a diagram

1. The host sets Mermaid text; the drawing fits the pane (`DGM-010`, `DGM-013`).
2. Buttons and keys zoom, pan, fit and show 100% (`DGM-001`, `DGM-002`, `DGM-005`); a drag pans (`DGM-003`).
3. The text changes a label: the view stays. It grows: the view fits (`DGM-004`).

## J2 Text that cannot be drawn

1. An unknown type, too many items or too deep nesting shows a message and the text (`DGM-012`).
2. Too long text is refused and the old drawing stays (`DGM-011`).

## J3 Walk a graph

1. Nodes and links show; a press selects and reports once (`DGM-020`, `DGM-022`).
2. By keyboard along links, to the ends, Enter and Escape; the list follows (`DGM-023`, `DGM-024`).
3. A node with an error says so (`DGM-025`).

## J4 Large and bad data

1. Thousands of nodes build only those near the pane (`DGM-026`).
2. Duplicate or unknown identities and bad positions are refused (`DGM-021`).
