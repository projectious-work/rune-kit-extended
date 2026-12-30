# action-approval: acceptance journeys (feature, v2)

## J1 Check a proposal

1. Declare a kind with a text, a number, a flag and an optional choice. Propose it with valid values in another order: the
   checked action has the declared title, warning, labels and order, the proposed values, and no value for what was left out
   (`ACA-001`, `ACA-002`, `ACA-010`, `ACA-015`).
2. Propose each fault of `fault` once: the refusal has its fault, its code, the place of the action and the declared field
   (`ACA-011`). Values at both ends of a range and a text of exactly the largest length pass.
3. Propose more actions, more bytes and more of one kind than allowed: `limit_exceeded`, also if the kinds are unknown
   (`ACA-012`). Let the rule of the host refuse: its reason is in the refusal (`ACA-013`).
4. Put one word as identity, kind, argument name and value: no refusal and no debug output holds it (`ACA-014`). Contradictory
   declarations are refused (`ACA-003`). Proposals with two faults give the earlier one of `check_order` (`ACA-010`).

## J2 Read the list

1. Open three actions: their number, titles, warning and every field show, an optional field says that it is not given
   (`ACA-020`, `ACA-021`, `ACA-023`, `ACA-040`).
2. A value of 2,000 characters without a space is whole and stays inside the width. A hidden sign shows its code, an empty text
   says so (`ACA-021`, `ACA-022`). A text that itself contains `‹U+202E›`, and spaces at its start and end, are marked.

## J3 Decide

1. The action with a warning is not selected and says so; the button says `Approve 2 of 3`. Select it by pointer, leave it out
   by `Space`: no event (`ACA-024`, `ACA-025`, `ACA-030`).
2. Approve: one decision with the values of the list; the list is gone. A second press does nothing (`ACA-030`).
3. Reject by `Enter` and by `Space`: one decision each, nothing approved (`ACA-041`).
4. With nothing selected, approving is disabled. `Enter` and `Space` right after opening do nothing (`ACA-025`, `ACA-031`).

## J4 A new list while one waits

1. Open a second list: refused, the first stays. Put the focus on the approving button, withdraw the list and open the second:
   it has the next number, and `Enter` does nothing. The same holds for a list that the host opens while it handles a decision
   (`ACA-031`, `ACA-032`).
2. Let a control report for the first list after that: nothing happens (`ACA-033`).

## J5 Texts and access

1. Replace every message: no English text of the library remains (`ACA-042`).
2. Without a handler every control is disabled (`ACA-034`). Identities such as `a/include` make no key twice.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `ACA-001` to `ACA-003` | test | J1, model tests |
| `ACA-010` to `ACA-014` | test | J1, model tests with 20,000 made-up proposals |
| `ACA-015` | test | J1 and J3 compare the texts and values |
| `ACA-015` | inspection | The fields of `CheckedAction` are private, and only the check builds one |
| `ACA-020` to `ACA-025` | test | J2 and J3, view tests with the tree of names |
| `ACA-026` | test | J2, unit test: a text with a mark on each letter shows codes, and all of it can be read back |
| `ACA-030` to `ACA-034` | test | J3, J4 and J5 |
| `ACA-040` to `ACA-042` | test | J2, J3 and J5 |
| `ACA-020`, `ACA-022`, `ACA-024` | demonstration | The page `approvals` of the gallery |
