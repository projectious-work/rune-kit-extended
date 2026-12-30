# comments: requirements (feature, v1)

Normative, *EARS* style. IDs `COM-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Conversations

- **COM-001** The column SHALL show the conversations of the host in their order, each with what it is about and its
  comments with name, time and words. The user SHALL choose between open, resolved and all; it SHALL say when there is
  none.
- **COM-002** The host SHALL own the conversations. The library SHALL store and send nothing, and SHALL show no comment
  that the host did not give.
- **COM-003** WHEN the user opens a conversation, the column SHALL let it stand out, offer a field for an answer and
  report it as `Opened`.
- **COM-004** WHERE the words of a conversation are gone, it SHALL say so and stay.
- **COM-005** WHEN the host shows a conversation that the choice hides, the column SHALL show all, open it and scroll to
  it.
- **COM-006** `CommentBadge` SHALL show the number of the comments of a record or field, and say it to assistive
  technology.

## Writing

- **COM-010** WHEN the host starts a comment about a place, the column SHALL show a field with what it is about and put
  the focus there. Words that stand in the field already SHALL stay. WHILE a new comment waits for the host, no other
  SHALL start, and the host SHALL learn it.
- **COM-011** Escape SHALL close a field only if no words stand in it. WHEN the user gives a new comment up, the column
  SHALL report `Discarded`.
- **COM-012** The user SHALL change and delete only comments that the host marks as their own, and only after a
  question may one go. The question about the first comment SHALL say that the whole conversation goes.
- **COM-013** The user SHALL resolve a conversation and open it again. A resolved one SHALL offer no field.
- **COM-014** WHEN the host gives other conversations, the words in the fields SHALL stay for each conversation that is
  still there. The answer to one request SHALL close only the field of that request; several comments can be changed at
  the same time.

## Requests

- **COM-020** Each addition, answer, change, deletion and resolution SHALL be reported with a new `RequestId`; only one
  SHALL be open at a time. An answer SHALL count once and only for the open request; any other SHALL give `Stale`.
- **COM-021** IF the host reports a failure, THEN the column SHALL show its reason at the place of the action, and the
  words SHALL stay in the field. WHERE that place does not show, such as in another conversation, the reason SHALL stand
  above the conversations until the user dismisses it, and lead there.
- **COM-022** WHEN a field goes away after sending, the focus SHALL stay in the column and never reach the document.

## Places in a document

- **COM-030** WHERE the host allows comments, both editors SHALL have a button that reports the selected words as a
  `TextPlace`. Without words the button SHALL be disabled.
- **COM-031** The editors SHALL draw each place behind its words, and the one that is open stronger. The mark SHALL not
  become part of the text or its Markdown.
- **COM-032** WHEN the text changes, each place SHALL stay at its words, also after undo and in a block that was moved,
  parted or joined. IF none of its words are left, THEN the place SHALL be lost and keep what they were; it SHALL
  not go to other words that are alike. WHEN undo gives an earlier document back, each place SHALL stand where it stood
  in it, for the last 1,000 steps and at most 200,000 places of all steps together.
- **COM-033** WHEN the host adds a place whose range does not hold its words any more, the editor SHALL look for the
  nearest same words.
- **COM-034** WHEN the caret reaches a place, the editor SHALL report it once.
- **COM-035** WHEN the host shows a place, the editor SHALL scroll to it and leave the focus and the caret where they
  are.

## Limits

- **COM-040** IF conversations exceed `CommentLimits`, THEN setting them SHALL give `limit_exceeded` and change nothing.
- **COM-041** A comment above `text_bytes` SHALL not be sent, and the column SHALL say so. Words that would take the
  layout too much work SHALL be taken back in a field, and drawn in pieces or cut in a conversation.

## Look and use

- **COM-050** Distances, type and colors SHALL come from the design layer and `EditorTokens`. Each control SHALL be at
  least 44 points high where the kit asks for touch.
- **COM-051** Each action SHALL work with the keyboard alone, and each conversation and control SHALL have a name for
  assistive technology. The command key and Enter SHALL send a field.
- **COM-052** Without a handler the column SHALL show the conversations and offer nothing that changes them.
- **COM-053** Only the conversations near the view SHALL be drawn.

## Quality

- **Interaction capability (accessibility):** 0 actions need a pointer (`COM-051`).
- **Reliability (fault tolerance):** 0 comments stop the application (`COM-040`, `COM-041`); 0 words are lost after a
  failure (`COM-021`).

## Security and data

- **COM-060** The debug output of the state, of a conversation, a comment, a place and an event SHALL hold no words, no
  name and no reason.

Comments are data of the host about people, possibly confidential; they are held in memory only and are not stored, sent
or logged. *Denial of service:* limits (`COM-040`, `COM-041`). *Tampering:* words are drawn as plain text; no link and no
form in them counts. *Elevation of privilege:* "own" only decides which buttons show; the host has to check each request.
No secrets, authentication or cryptography.
