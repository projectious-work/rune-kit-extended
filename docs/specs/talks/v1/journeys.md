# talks: acceptance journeys (feature, v1)

## TJ1 Mira comes back to her channel

1. The list shows 3 beside "Sales" (`TLK-070`). Mira opens it. A line stands before the first message that she has not read (`TLK-010`).
2. She reads upwards. Older messages load, and the line she reads stays (`TLK-014`). Two new messages come; a button says so (`TLK-013`).
3. She presses it, types `@an`, chooses Ann and sends (`TLK-031`, `TLK-050`).

## TJ2 The train enters a tunnel

1. Bob sends a message with a plan. It is being sent, then it failed (`TLK-040`).
2. He presses "Try again". The message is sent, and later it is read.

## TJ3 A mistake

1. Ann presses the up arrow in the empty field and changes her last message (`TLK-042`). It says "Edited" (`TLK-041`).
2. She deletes another one. The view asks; she confirms (`TLK-043`).

## TJ4 A question in the forum

1. Cem asks how to print on A5. Three people answer (`TLK-075`).
2. He votes for one answer and marks another as the best one (`TLK-073`, `TLK-074`). It moves to the top (`TLK-072`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TLK-001`, `TLK-002`, `TLK-003`, `TLK-060`, `TLK-062` | test | `src/view/talk/state.rs` |
| `TLK-010`, `TLK-011`, `TLK-012`, `TLK-013`, `TLK-014`, `TLK-015`, `TLK-016`, `TLK-017` | test | `tests/talks.rs`, `src/model/talk/rows.rs` |
| `TLK-020`, `TLK-021`, `TLK-022`, `TLK-023` | test | `tests/talks.rs` |
| `TLK-030`, `TLK-031`, `TLK-032` | test | `src/model/talk/text.rs`, `src/view/talk/draft.rs`, `tests/talks.rs` |
| `TLK-040`, `TLK-041`, `TLK-042`, `TLK-043`, `TLK-044` | test | `tests/talks.rs` |
| `TLK-050`, `TLK-051`, `TLK-052`, `TLK-053` | test | `tests/talks.rs`, `src/view/talk/draft.rs` |
| `TLK-063` | test | `src/view/patterns/attachments.rs` |
| `TLK-061`, `TLK-083` | test | `tests/talks.rs` |
| `TLK-062` | test | `tests/slow_names.rs` |
| `TLK-070`, `TLK-071` | test | `tests/talks.rs`, `src/view/talk/channels.rs` |
| `TLK-072`, `TLK-073`, `TLK-074`, `TLK-075` | test | `tests/talks.rs`, `src/model/talk/forum.rs`, `tests/gallery_talks.rs` |
| `TLK-080`, `TLK-081`, `TLK-082` | test | `tests/talks.rs`, `tests/gallery_talks.rs`, `tests/mobile_gallery.rs` |
