# version-history: acceptance journeys (feature, v2)

## VJ1 Compare a text

1. The user chooses an earlier version of a document. Its lines stand beside those of the present one, with the changed
   words marked and each difference named (`VHI-020`, `VHI-030`, `VHI-052`, `VHI-053`).
2. The user shows both versions side by side and goes from difference to difference (`VHI-054`).

## VJ2 Compare a record

1. The user sees the fields that differ, then also those that are alike (`VHI-010`, `VHI-052`, `VHI-054`).

## VJ3 Restore a version

1. The user asks for it, cancels, asks again and confirms; the host gets one request (`VHI-040`, `VHI-041`).
2. The host refuses, and the reason shows; the next time it restores, and the history says so (`VHI-043`).

## VJ4 Keyboard only

1. The user chooses, moves between differences and restores without a pointer (`VHI-034`, `VHI-053`).

## VJ5 Slow and broken sources

1. The list and the comparison load, are empty or fail with a reason (`VHI-033`).
2. The user chooses another version before the answer: the first request is cancelled and its answer ignored
   (`VHI-031`, `VHI-032`). A version whose content is missing cannot be restored (`VHI-045`).

## VJ6 Long data

1. 2,000 versions and texts of 20,000 lines build only what is in view (`VHI-060`).
2. A record of 60 fields holds prepared texts: they show their beginning and an ellipsis, and the window does not stop (`VHI-062`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `VHI-001`, `VHI-002` | inspection | Review of the interface; VJ1 shows order and texts |
| `VHI-010` to `VHI-012` | test | Model tests, VJ2 |
| `VHI-020` to `VHI-023` | test | Unit tests of the comparison, VJ1 |
| `VHI-030` to `VHI-034` | test | VJ1, VJ4, VJ5 |
| `VHI-040`, `VHI-041`, `VHI-043` to `VHI-045` | test | VJ3, VJ5 |
| `VHI-042` | inspection | Documentation of the event; the gallery's host keeps the replaced version |
| `VHI-050`, `VHI-051` | test | Layout tests in both arrangements |
| `VHI-052` to `VHI-054` | test | VJ1, VJ2, VJ4 |
| `VHI-050` to `VHI-054` | demonstration | The page `versions` of the gallery, pictures in light and dark |
| `VHI-060` | test | VJ6 |
| `VHI-061` | test | Unit test of the debug output |
| `VHI-062` | test | VJ6, step 2 |
| `VHI-063` | test | `tests/hostile_input.rs` |
