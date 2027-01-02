# mailbox: acceptance journeys (feature, v1)

## MJ1 Mira starts her day

1. The list shows yesterday and today; two messages are unread (`MBX-010`, `MBX-020`). She opens a thread with the right arrow (`MBX-040`).
2. Three messages are done. She selects them with `Shift` and presses the key of the host (`MBX-043`, `MBX-046`). They go, and the keys stand on
   the next row.
3. At another one stands that Ines is answering (`MBX-036`). Mira leaves it.

## MJ2 A message from a stranger

1. The name says `boss@bakery.example`. The list shows the real address (`MBX-034`), and the open message warns (`MBX-071`).
2. A picture is blocked (`MBX-072`). Mira does not load it.

## MJ3 An answer

1. Mira writes `mi`, chooses a suggestion and pastes two more addresses (`MBX-050`, `MBX-100`). One is marked, because it is no address
   (`MBX-051`).
2. She presses "Send" while a file loads. The view says to wait (`MBX-104`). Later the message goes.

## MJ4 On the way

1. On the phone Mira swipes a message to put it off (`MBX-048`).
2. She opens the 175th message and goes back. The list stands at the same row (`MBX-060`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MBX-001`, `MBX-010`, `MBX-011`, `MBX-050`, `MBX-051`, `MBX-064`, `MBX-090` | test | `src/model/mailbox/tests.rs`, `src/model/mailbox/letter.rs` |
| `MBX-020`, `MBX-021`, `MBX-030`, `MBX-036`, `MBX-040`, `MBX-043`, `MBX-046`, `MBX-048`, `MBX-060`, `MBX-080` | test | `tests/mailbox/list.rs` |
| `MBX-034`, `MBX-062`, `MBX-070`, `MBX-071`, `MBX-072`, `MBX-073`, `MBX-074`, `MBX-075` | test | `tests/mailbox/letter.rs`, `tests/slow_names.rs` |
| `MBX-100`, `MBX-102`, `MBX-104`, `MBX-106`, `MBX-108` | test | `tests/mailbox/draft.rs` |
| `MBX-110`, `MBX-111`, `MBX-112` | test | `tests/german_texts.rs`, `tests/gallery_mailbox.rs`, `tests/mobile_gallery.rs` |
| all of `MBX` that a user or host can see | acceptance test | Written from this contract alone by a session that does not know the code (`SDD-035`) |
