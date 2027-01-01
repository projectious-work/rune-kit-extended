# drag-parts: acceptance journeys (feature, v1)

## RJ1 Arrange a circuit

1. The user drags the motor to the right; an outline goes with the pointer, and its wires follow when it is let go (`DRP-003`,
   `DRP-020`, `DRP-021`).
2. The text has the new points. One step back brings both back (`DRP-001`).
3. The user drags it to the edge; the drawing follows (`DRP-004`).

## RJ2 Give a gate more room

1. The user drags the lower gate of a latch down; only its line gets a column and a row (`DRP-030`, `DRP-032`).
2. The latch still has its value (`DRP-032`).

## RJ3 Move a point

1. The user drags a corner of a triangle; lengths and angles follow (`DRP-040`, `DRP-041`).

## RJ4 Put a word into another set

1. The user drags "Fox" onto the region of both sets, which stands out (`DRP-050`, `DRP-052`).
2. With Alt and the arrow keys it goes on to each other region (`DRP-053`, `DRP-054`).

## RJ5 Arrange thoughts

1. The user drops "Tomatoes" on "Spring"; its three branches come with it (`DRP-051`).
2. In the text the user ends a line; the next one stands as far in (`DRP-060`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DRP-001`, `DRP-002`, `DRP-010`, `DRP-011` | test | Unit tests of each notation, with parts that have a place and without |
| `DRP-020` to `DRP-022` | test | Unit tests in `circuit/drag.rs`: every part of the examples goes in many directions, and the same ends are connected |
| `DRP-030` to `DRP-032` | test | Unit tests in `gates/text.rs`; RJ2 |
| `DRP-040`, `DRP-041` | test | Unit tests in `figure/text.rs`; RJ3 |
| `DRP-050`, `DRP-051` | test | Unit tests in `sets/text.rs` and `mindmap/text.rs`; RJ4, RJ5 |
| `DRP-003` to `DRP-005`, `DRP-052` to `DRP-054`, `DRP-060`, `DRP-070`, `DRP-071` | test | `tests/drag_parts.rs` |
| `DRP-070` | demonstration | `tests/drag_parts.rs` with its pictures, also dark and with a finger at 360 points |
