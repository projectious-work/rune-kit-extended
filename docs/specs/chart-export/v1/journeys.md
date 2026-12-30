# chart-export: acceptance journeys (feature, v1)

## CJ1 Save the data

1. The user hides a series and presses CSV. The host gets the format and writes the text of the sheet with the other series
   (`CHE-002`, `CHE-020`).

## CJ2 Save the picture

1. The user presses PNG in a small window. The buttons wait. The picture comes in the size that the host asked for
   (`CHE-020`, `CHE-030`).
2. The user presses again before it came: one picture is reported, that of the second request (`CHE-031`).

## CJ3 Save any view

1. The user opens the menu in the toolbar of a map and chooses SVG. The host gets the file with its name; a drawing program
   opens it with sharp lines (`CHE-040`, `CHE-043`, `CHE-044`).
2. The user saves a board whose columns scroll as PDF. The page holds all cards (`CHE-045`).
3. The host turns the export off for one chart. Its button is gone, the others keep theirs (`CHE-047`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CHE-001` | inspection | Review of the interface; the types are the same for all charts |
| `CHE-002` | test | `tests/chart_export.rs` |
| `CHE-020`, `CHE-021` | test | `tests/chart_export.rs`, `tests/gallery_output.rs` |
| `CHE-030` to `CHE-032` | test | `tests/chart_export.rs` |
| `CHE-033` | test | Unit tests of the picture; the file read by Pillow |
| `CHE-040` to `CHE-042` | test | Unit tests in `src/model/export/`; files read by Chromium and Poppler |
| `CHE-043` | test, inspection | `tests/drawings.rs`; 74 views of the gallery, their SVG and PDF compared with the PNG |
| `CHE-044`, `CHE-045`, `CHE-047` | test | `tests/drawings.rs`, `tests/gallery_export.rs` |
| `CHE-046` | test | `tests/gallery_export.rs` |
| `CHE-002`, `CHE-020`, `CHE-030` | demonstration | The page `export` of the gallery |
