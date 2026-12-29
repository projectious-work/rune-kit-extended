# guided-tours: acceptance journeys (feature, v1)

## J1 Through a tour with the keyboard

1. Start the tour and press *Enter* on each card, once going back: each step is reported once and its words are announced. After the last step
   the focus is where it was before (`GDT-001`, `GDT-005`, `GDT-007`, `GDT-008`).

## J2 What a step points at

1. A step for a button: the light is around it. A step for something far down: the page scrolls to it, and the card stands above it as asked
   (`GDT-002`, `GDT-004`). In an enlarged page the light stands right as well.

## J3 Leave a tour

1. Press beside the card, on a button of the page: nothing happens. Press *Escape*, and in a second run *Skip tour*: the tour is gone, one
   event each (`GDT-006`, `GDT-007`).

## J4 Something is missing

1. A step for an element that is not there shows in the middle of the window. A step that does not exist shows nothing, and the window works
   (`GDT-003`).

## J5 First tasks

1. Begin a task and hide the list: one event each. The done task has no button. When all are done, the list says so (`GDT-009` to
   `GDT-011`).

## J6 On a phone

1. In 360 points of width with touch sizes, every control is inside the window and large enough for a finger (`GDT-012`).

## J7 Large targets and long words

1. Point at an element that fills the window, and at a small one with 1,300 letters of words, on each side and in windows down to 360
   points: card and buttons are inside the window, and the words scroll (`GDT-002`, `GDT-005`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GDT-001` to `GDT-012` | test | J1 to J7, `gdt_j*` in `tests/guided_tours.rs` |
| `GDT-002` | test | `gdt002_*` beside the code; on an enlarged page in `tests/frame_examples.rs`, with pictures in light, dark and 360 points |
| `GDT-013` | test | `no-literal-size`, `no-literal-color` and `tests/purposeful_motion.rs` |
