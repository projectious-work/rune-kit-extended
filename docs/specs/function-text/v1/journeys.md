# function-text: acceptance journeys (feature, v1)

## FJ1 Draw two functions

1. The user writes a second line; the chart shows both, and the legend their names (`FNT-001`, `FNT-004`).
2. The user writes a circle with the help alone (`FNT-002`, `FNT-022`).
3. A wrong word behind a semicolon is marked and named, and the chart stays; the list offers what fits (`FNT-003`, `FNT-010`, `FNT-020`).
4. The user goes back to the first text with one press.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FNT-001` to `FNT-004` | test | FJ1, unit tests of the reader |
| `FNT-010`, `FNT-011`, `FNT-030` | test | Unit tests with broken and long texts |
| `FNT-012` | test | Each text that is read makes a chart, also with ends that hardly differ and values out of every scale |
| `FNT-020`, `FNT-021` | test | Unit tests of the options at each place of a text |
| `FNT-022` | test | Each example is read |
| `FNT-023` | test | The German texts are exactly those that the model says |
