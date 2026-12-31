# comments: acceptance journeys (feature, v1)

## CJ1 Discuss words of a document

1. The user selects words in an editor and presses the button; the column asks for the comment and has the focus
   (`COM-030`, `COM-010`).
2. The user sends it; the host stores it and the conversation shows (`COM-020`, `COM-001`).
3. The user types before the words, takes it back, parts the block and deletes the words (`COM-032`).
4. The caret reaches a place, and the host shows another one (`COM-034`, `COM-035`).

## CJ2 Go on with a conversation

1. The user opens a conversation and answers; the host fails, then succeeds (`COM-003`, `COM-021`).
2. The user changes and deletes their own comment, after a question (`COM-012`).
3. The user resolves a conversation and opens it again (`COM-013`).

## CJ3 Discuss a record

1. The button of a record shows the number of its comments; a press starts a comment about it (`COM-006`, `COM-010`).
2. The user gives it up (`COM-011`).

## CJ4 Large and hostile comments

1. Too many or too long comments are refused; long signs, joined letters and turned text are drawn (`COM-040`,
   `COM-041`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `COM-001`, `COM-004`, `COM-005`, `COM-006` | test | CJ2, CJ3, the story of the column |
| `COM-002` | inspection | Review of the interface |
| `COM-003`, `COM-012`, `COM-013` | test | CJ2 |
| `COM-010`, `COM-011` | test | CJ1, CJ3 |
| `COM-014` | test | Words in a field while other conversations arrive |
| `COM-020`, `COM-021` | test | CJ2 |
| `COM-022` | test | CJ1 on the page of the gallery |
| `COM-030`, `COM-032`, `COM-034`, `COM-035` | test | CJ1 in both editors, unit tests of places |
| `COM-031` | demonstration | The page `comments` of the gallery |
| `COM-033` | test | Unit tests of places |
| `COM-040`, `COM-041` | test | CJ4 |
| `COM-050`, `COM-051`, `COM-052` | test | Heights and distances of the controls, reading without a handler |
| `COM-053` | inspection | Review of the list |
| `COM-060` | test | Debug output of state, conversations and events |
