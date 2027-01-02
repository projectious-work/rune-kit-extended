# rule-editor: acceptance journeys (feature, v1)

## J1 Write a rule

1. Choose a trigger and fill in its field. Add a condition, choose *Total*, *is at least* and type 100 (`RUL-010`, `RUL-040`).
2. Add an email. Type a text and put the customer into it from the menu, then type `{Total}` (`RUL-041`). Use the total for an amount (`RUL-042`).
3. Add an action under otherwise. The line above reads as one sentence (`RUL-013`, `RUL-053`).
4. Move a step into a branch, out of it and to otherwise, by keyboard and by pointer. Copy it and remove the copy (`RUL-032`, `RUL-033`,
   `RUL-043`, `RUL-044`).
5. Do the same on a phone in German (`RUL-023`, `RUL-054`).

## J2 A rule that no longer fits

1. Take the trigger, a value and an action out of the catalog: each place says so, and nothing that was entered is lost (`RUL-035`, `RUL-045`).
2. Choose another trigger that brings the value too: its place is in order again.

## J3 Try a rule

1. Choose an example: each condition says whether it held and with which value, and each step what it would do (`RUL-050`, `RUL-052`).
2. Change the rule: the result is gone and the editor says why (`RUL-051`).

## J4 Conditions alone

1. Build a group of customers with *and* and *or*, without a trigger or a table (`RUL-001`, `RUL-055`).
2. Store the conditions and read them again. Read some with an unknown comparison: reading fails (`RUL-009`, `RUL-036`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RUL-001` to `RUL-009` | test | `src/model/form/conditions/tests.rs` |
| `RUL-010` to `RUL-023` | test | J1 and J4, `tests/condition_editor.rs` |
| `RUL-030` to `RUL-036` | test | J2, `src/model/rule/tests.rs` |
| `RUL-040` to `RUL-055` | test | J1 to J3, `tests/rule_editor.rs` |
