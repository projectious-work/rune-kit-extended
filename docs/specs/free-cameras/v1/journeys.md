# free-cameras: acceptance journeys (feature, v1)

## J1 Fly with the keyboard

1. Choose Fly, go with W and D, rise with E, look around with Alt and the arrow keys, and choose an object in the list (`FCM-011`).

## J2 Follow a figure

1. Open the page Courtyard of `scene-gallery`, press Follow a walker: the camera stays behind it, and dragging does not move it (`FCM-013`, `FCM-020`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FCM-001`, `FCM-010`, `FCM-011`, `FCM-012`, `FCM-013` | test | `tests/views.rs`, J1, J2 |
| `FCM-002`, `FCM-003` | test | Unit tests of `solid/camera.rs` and `solid/flight.rs`, `tests/views.rs` |
| `FCM-020`, `FCM-021` | test | Unit tests of `solid/flight.rs` |
