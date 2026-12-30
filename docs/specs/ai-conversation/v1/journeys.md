# ai-conversation: acceptance journeys (feature, v1)

## J1 Follow an answer

1. Ask, begin an answer and pass on its parts: the text grows, a screen reader hears the author and the state, and not each word
   (`AIC-001`, `AIC-002`, `AIC-010`).
2. Let a long answer grow: its end stays in view. Scroll back: the view stays, and a button leads to the end (`AIC-011`). Scroll by
   keys (`AIC-012`).
3. Pass on 2,000 parts, and hostile texts in every place (`AIC-013`, `AIC-014`).

## J2 Look behind an answer

1. Open the steps; let one fail: it shows without opening them (`AIC-020`, `AIC-004`).
2. Press the citation in the text, then a source below the answer: its place and passage show. Ask for the whole source
   (`AIC-021`).
3. Let an answer break off: its text stays with the reason. Copy it, ask again (`AIC-022`). Pass on more than the limit (`AIC-003`).

4. Pass on an answer with a formula, letter by letter: its source shows until its end arrives, then the formula is set (`AIC-080`).

## J3 Ask

1. Write two lines with `Shift+Enter`, send with `Enter`, and write on without a click (`AIC-030`, `AIC-062`).
2. Attach two files, take one away, send (`AIC-031`).
3. Write a question above the limit: it stays, and the view says by how much it is too long (`AIC-032`).
4. Write while an answer runs, stop the answer, send (`AIC-033`).
5. Paste texts that would hold the window: the field keeps its text and the view says so (`AIC-034`).

## J4 A hostile answer

1. Pass on a link with `javascript:`, HTML and a picture: the first two are text, the picture is its description (`AIC-040`,
   `AIC-041`).
2. Activate a usual link: the host gets the address, and nothing opens (`AIC-040`).
3. Put hidden signs into the names of a file, a step and a source: their code shows (`AIC-042`).

## J5 Approve an action

1. Hand an approval to the conversation while the view is at the end: it comes into view below the newest message, outside every
   article. Approve it (`AIC-050`).

## J6 Narrow window and texts

1. At 390 points with open steps, an open source, a long file name and an approval, nothing is cut off at the side (`AIC-061`).
2. Replace the messages: the names in the tree change (`AIC-060`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `AIC-001` to `AIC-004` | test | J1 and J2, tests in `src/view/assistant/state.rs` |
| `AIC-010` to `AIC-014` | test | J1, `tests/ai_conversation.rs` |
| `AIC-020` to `AIC-022` | test | J2, `tests/ai_conversation.rs` |
| `AIC-030` to `AIC-034`, `AIC-070` | test | J3, `tests/ai_conversation.rs` |
| `AIC-040` to `AIC-042` | test | J4, `tests/ai_conversation.rs` |
| `AIC-080` | test | J2, `tests/conversation_formulas.rs` |
| `AIC-050` | test | J5, `tests/ai_conversation.rs` |
| `AIC-060` to `AIC-062` | test | J3 and J6, `tests/ai_conversation.rs` |
| `AIC-011`, `AIC-021`, `AIC-050` | demonstration | The page `conversation` of the gallery |
