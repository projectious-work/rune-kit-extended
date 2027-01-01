# co-editing: acceptance journeys (feature, v2)

## CEJ1 Write one text together

1. Two people write in the same sentence; both words stay (`COE-020`, `COE-021`, `COE-032`).
2. Both go on where they were; their carets and names show (`COE-027`, `COE-030`).
3. One takes a step back; only their own words go (`COE-011`).

## CEJ2 Change one document of blocks

1. One parts a paragraph while the other writes in its second half; the words and the caret go along (`COE-025`, `COE-027`).
2. The parts are joined again; nothing is lost (`COE-025`).
3. Both add a block at the end (`COE-034`).

## CEJ3 Offline and back

1. One goes off the network; nobody shows as being there (`COE-003`).
2. Both go on; when the network is back, both have both changes (`COE-010`, `COE-012`).

## CEJ4 Who is there

1. The user opens the list of the people, goes to one of them and hides the others (`COE-031`, `COE-003`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `COE-001`, `COE-002`, `COE-003`, `COE-004` | test | Unit tests of `Presence` |
| `COE-010`, `COE-011`, `COE-012`, `COE-013` | test | Unit tests of `Shared`; CEJ3 on the page of the gallery |
| `COE-037`, `COE-038`, `COE-039` | test | Unit tests of `Shared`; messages at the limits for texts, blocks, drawings, boards and plans |
| `COE-014` to `COE-019`, `COE-029` | test | Unit tests of each type |
| `COE-020` to `COE-023` | test | Random texts with letters of several bytes |
| `COE-024` to `COE-028` | test | Random documents with three windows, delays and undo |
| `COE-030`, `COE-031` | test | Every component with three others; CEJ4 |
| `COE-032`, `COE-033`, `COE-034`, `COE-035` | test | CEJ1 and CEJ2 with real keys in two windows |
| `COE-050` | test | Contrast of every color in both appearances |
| `COE-051` | test | Sizes and roles of the names |
| `COE-052` | inspection | Pictures of the gallery before and after |
| `COE-060` | test | Debug output of changes |
| `COE-061` | inspection | Review of the labels |
