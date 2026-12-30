# action-approval: overview (feature, v2)

Non-normative. Requirements (`ACA-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can read exactly what an AI agent wants to do and approve or reject it; actions that the host does not know never reach
them (roadmap F-62). Version 2 closes a gap that the final security test for v0.2.0 led to: a value with marks piled on its letters could
stop the window.

## Scope and non-goals

The check is in `model.form` and uses no item of Rune. The view is in `view.patterns`. Both come with the feature `patterns`.

**Non-goals:** running actions; talking to an agent or reading its protocol; the words of the agent; editing a value before
approving it; standing permissions ("always allow"); expiry of a proposal, since the library reads no clock; dependencies
between actions. The larger item F-55 can use this part later.

## Success criteria

- An application declares three kinds of action and connects the approval in fewer than 200 lines; the gallery's
  `approval.rs` is the measure.
- The owner can say, from the list alone, what each action of the gallery's proposal would do.

## Assumptions and dependencies

- `forms-and-validation` (F-05) provides `ChoiceOption`; `navigation-and-states` (F-06) the message set.
- The host turns the protocol of its agent into `ProposedAction`. Values that fit no kind become `Other`.
- The host runs the values of the decision and checks the rights of the user again.

## Decisions and alternatives

- **One list with exceptions** instead of one question for each action: many questions in a row train users to approve
  without reading. A dangerous action still needs a deliberate selection.
- **Field kinds of their own**, sharing only `ChoiceOption` with the forms: a form knows secret fields, texts without a limit,
  conditions and checks that take time. None of them makes sense for a value that has to be read before it runs.
- **All or nothing in the check:** the other actions may rest on the wrong one, and a shortened list would hide that.
- **Hidden signs are shown, not refused:** some languages and pictograms need them.
- **Selecting is not reported:** a check mark means nothing until the decision, which is the one change that counts
  (`RKA-065`).
- **A waiting list cannot be exchanged**, only withdrawn, so that nobody approves what appeared a moment ago in its place.

## Risks

| Risk | Level | Response |
|---|---|---|
| A host shows text of the agent beside the list, and users trust that instead | medium | The security section and the example name it; the list holds no such text |
| A host runs the values of the proposal instead of those of the decision | medium | The decision holds all values, so the proposal is no longer needed; the example does it that way |
| An action that was left out breaks a later one | medium | The host checks before it runs; stated in the summary |
| The next list appears where the user just clicked, and a second click approves it | low | Keys and a half-finished press do not pass over; actions with a warning start not selected |
| Letters that look alike deceive the user | low | The rule of the host narrows such values |

## Open points

None. Approving this version settles the points under "What you decide" as written.

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts have to
do nothing. The feature is taken back by a release without it; no stored data depend on it.
