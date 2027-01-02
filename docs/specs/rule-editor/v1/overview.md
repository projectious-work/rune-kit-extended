# rule-editor: overview (feature, v1)

Non-normative. Requirements (`RUL-NNN`) are in `requirements.md`; names, limits and keys in `interfaces.toml`. Basis:
`rune-kit-extended-architecture@v9`. Roadmap: F-171.

## Goal

Users write rules such as "when an order arrives, if its total is at least 100, then send an email, otherwise hold it back",
and see for an example what a rule would do. The conditions also stand alone, for groups of customers or the fields of a form.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| Conditions on values that the host names, in groups | Conditions that compare two fields; "is one of" |
| One trigger, steps in order, branches with otherwise | Running rules, and planning when they run |
| Values of the trigger in the fields of an action | Results of one action as values for the next |
| A trial run that the host computes | Computing it in the library |

## Success criteria

- A user builds a complete rule by keyboard alone (journey J1).
- A rule that names something that is gone says so at that place, and keeps what it has (journey J2).

## Assumptions and dependencies

- The host stores rules, undoes changes and runs them.

## Decisions and alternatives

| Question | Decision |
|---|---|
| One type for the conditions of tables and of rules? | No; those of a table hold cells of its columns and stay as they are. Both are drawn by the same code |
| How do values stand in a text? | As `{Name}` in the field itself, so that they can be typed, moved and deleted like words |
| What does a test of a lost field say? | It never holds, also not with "is not", so that no rule does too much |
| Who says that a trial is out of date? | The trial carries the rule and the example that it was made for |
| A rule without a trigger? | Possible where the catalog has none, such as for prices |

## Risks

| Risk | Level | Response |
|---|---|---|
| A stored rule comes from someone else | medium | Limits, and no unknown parts when it is read |
| Long texts of strangers cost time | low | Names and texts end early where they are much work |

## Open points

None.

## Release and rollback

The features are new and off until a host asks for them. They are taken back by a release without them.
