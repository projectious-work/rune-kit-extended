# advanced-inputs: journeys

1. **Price in German.** The locale uses `,` and `.`. The user types `1.234,5`, presses arrow up, and sees `1.235,5`.
   They type `1.5` and leave the field: an error says it is no number; no value is reported.
2. **Recipients.** The user types `anna`, Enter; pastes `bo, cy, anna`; two are added and `anna` is named as already
   there. Backspace removes `cy`.
3. **Team.** The user searches the first list, marks two people with Space, presses Enter, then moves one back.
4. **Folder.** The user unfolds a folder, waits while it loads, searches for a file and sees its path, chooses it.
5. **Attachment.** The user drops three files; one has a wrong ending and is named. By keyboard they press "Choose
   files"; the host opens its dialog and the same rules apply.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `ADV-001` to `ADV-004` | test | Journeys 1 to 5 and view tests of disabled inputs and texts |
| `ADV-010` to `ADV-015` | test | Journey 1, model tests with limits and unclear texts |
| `ADV-020` to `ADV-023` | test | Journey 2 |
| `ADV-030` to `ADV-033` | test | Journey 3 |
| `ADV-040` to `ADV-045` | test | Journey 4, view test with 10,000 nodes |
| `ADV-050` to `ADV-053` | test | Journey 5 |
| `ADV-010`, `ADV-053` | demonstration | The page `forms` of the gallery |
