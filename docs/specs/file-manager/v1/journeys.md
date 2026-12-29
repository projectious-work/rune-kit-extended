# file-manager: acceptance journeys (feature, v1)

## FJ1 Go through folders

1. The user opens a folder, goes back by the path and opens a file (`FLM-001`, `FLM-020`).

## FJ2 Keyboard only

1. The user chooses, renames, moves and opens without a pointer (`FLM-002`, `FLM-003`, `FLM-024`, `FLM-040`).

## FJ3 Drag

1. The user drags two chosen entries onto a folder (`FLM-024`).

## FJ4 New folder

1. A taken name is refused at the field; the next one makes the folder (`FLM-010`).

## FJ5 Delete

1. The user deletes two entries, cancels, and deletes them after all (`FLM-023`, `FLM-025`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FLM-001` to `FLM-003`, `FLM-010`, `FLM-011` | test | Unit tests of the list and of names, FJ1, FJ2, FJ4 |
| `FLM-004`, `FLM-031` | test | Measured distances and sizes for touch; pictures of rows and tiles, light, dark and 360 points wide |
| `FLM-020` to `FLM-022`, `FLM-041` | test | Tests with late, refused and failed answers |
| `FLM-023` to `FLM-025`, `FLM-040` | test | FJ2, FJ3, FJ5 |
| `FLM-030` | test | A folder with many entries |
