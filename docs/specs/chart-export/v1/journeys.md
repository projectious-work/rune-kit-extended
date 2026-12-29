# chart-export: acceptance journeys (feature, v1)

## CJ1 Save the data

1. The user hides a series and presses CSV. The host gets the format and writes the text of the sheet with the other series
   (`CHE-002`, `CHE-020`).

## CJ2 Save the picture

1. The user presses PNG in a small window. The buttons wait. The picture comes in the size that the host asked for
   (`CHE-020`, `CHE-030`).
2. The user presses again before it came: one picture is reported, that of the second request (`CHE-031`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CHE-001` | inspection | Review of the interface; the types are the same for all charts |
| `CHE-002` | test | `tests/chart_export.rs` |
| `CHE-020`, `CHE-021` | test | `tests/chart_export.rs`, `tests/gallery_output.rs` |
| `CHE-030` to `CHE-032` | test | `tests/chart_export.rs` |
| `CHE-033` | test | Unit tests of the picture; the file read by Pillow |
| `CHE-002`, `CHE-020`, `CHE-030` | demonstration | The page `export` of the gallery |
