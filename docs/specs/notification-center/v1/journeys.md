# notification-center: acceptance journeys (feature, v1)

## J1 Read what happened

1. Messages of three days, passed in no order: they stand by day, the newest first, each with title, detail, source and time (`NTF-001` to
   `NTF-003`, `NTF-006`, `NTF-014`).

## J2 Work through them

1. Use the action of a message, mark it as read, show only the unread ones, mark all as read, remove all: one event each, and the center says
   that nothing is left (`NTF-004`, `NTF-007`, `NTF-009`).

## J3 With the keyboard alone

1. Remove a message, then the next one: the focus goes on to the next message each time, at last to the center (`NTF-008`).
2. Mark one as read while only unread ones show: the focus goes on as well (`NTF-008`).

## J4 From the bell

1. The bell says how many are unread. Open it, mark all as read, press *Escape*: the focus is on the bell, and its name has no number
   (`NTF-010`, `NTF-011`).

## J5 Very many messages

1. With 250 messages the newest 200 show, and a line says so (`NTF-005`).

## J6 On a phone

1. In 360 points of width with touch sizes, every control of the popover is inside the window and large enough for a finger (`NTF-011`,
   `NTF-013`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `NTF-001` to `NTF-005`, `NTF-007` to `NTF-011`, `NTF-013`, `NTF-014` | test | J1 to J6, `ntf_j*` in `tests/notices.rs`; `no-literal-size` and `no-literal-color` |
| `NTF-006` | test | J1, and `ntf006_*` in `src/view/notices/tests.rs` |
| `NTF-012` | test | `ntf012_*` in `tests/notices.rs` |
| all of the page `notifications` | test | `tests/frame_examples.rs`, with pictures in light, dark and 360 points |
