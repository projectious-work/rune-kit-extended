# block-editor: acceptance journeys (feature, v1)

## BJ1 Write a document

1. The user types, parts and joins blocks, and makes others with signs and the command menu (`BLE-010` to `BLE-012`).
2. The user formats words, changes levels, moves, duplicates and deletes blocks (`BLE-014` to `BLE-016`).
3. Undo takes each action back in one step (`BLE-017`).

## BJ2 Tables, links, pictures and names

1. The user writes in cells, and adds and removes rows and columns (`BLE-023`).
2. A refused address leaves the text; an allowed one makes the link, which is reported and removed (`BLE-020`).
3. The host gives a picture and names; late answers change nothing (`BLE-021`, `BLE-022`).

## BJ3 Move and paste

1. The arrows go from the first block to the last and back (`BLE-030`).
2. Several lines become blocks in one step (`BLE-032`).

## BJ4 Save

1. The user saves, types on and saves again; the first request is cancelled; the host fails, then saves (`BLE-040`,
   `BLE-041`).

## BJ5 Large and hostile documents

1. Too large documents are refused, a letter above the limit is taken back, and long signs, joined letters, names and
   cells are drawn (`BLE-050`, `BLE-051`).

## BJ6 Write formulas

1. The user writes `$a^2$` in a sentence and leaves the block: the formula is set. Coming back shows the source (`BLE-080`, `BLE-082`).
2. `$$` and Enter begin a formula of its own; the set formula follows each letter, and a mistake is named (`BLE-081` to `BLE-083`).
3. The document is saved and read again: every formula is there, and `$5` is still an amount (`BLE-080`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `BLE-001` | inspection | Review of the interface |
| `BLE-002` to `BLE-004` | test | Unit tests of the document; 20,000 random documents, written and read again |
| `BLE-005` | test | Unit tests |
| `BLE-010` to `BLE-017` | test | BJ1, unit tests |
| `BLE-020` to `BLE-023` | test | BJ2 |
| `BLE-030`, `BLE-032` | test | BJ3 |
| `BLE-031` | test | A key in a document of 1,800 blocks |
| `BLE-040`, `BLE-041` | test | BJ4 |
| `BLE-050`, `BLE-051` | test | BJ5 |
| `BLE-060`, `BLE-062` | test | Distances and heights of the controls, pictures in light, dark and narrow |
| `BLE-061`, `BLE-063` | test | BJ1 to BJ3 with keys, reading without a handler |
| `BLE-060` to `BLE-063` | demonstration | The page `block-editor` of the gallery |
| `BLE-080` to `BLE-083` | test | BJ6; 20,000 random texts with formulas, written and read again (`tests/formula_blocks.rs`, `tests/formula_editor.rs`) |
| `BLE-070` | test | Debug output of state and events |
