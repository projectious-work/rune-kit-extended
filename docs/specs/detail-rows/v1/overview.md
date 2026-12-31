# detail-rows: overview (feature, v1)

Non-normative. Requirements (`DTR-NNN`) are in `requirements.md`; names, limits and keys in `interfaces.toml`. Basis:
`rune-kit-extended-architecture@v7`. Roadmap: F-71.

## Goal

Users open more about a row below it, such as a note, positions or a small form, without leaving the table.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| Any element of the host below a row | A second table engine: the host puts in what it wants |
| Several open at once | Details of group rows |

## Success criteria

- The details never scroll away sideways (journey J1, step 3).
- Details open with one tap on a phone (journey J1, step 4).

## Assumptions and dependencies

- `data-grid@v5` defines rows, cursor and events.

## Decisions and alternatives

| Question | Decision |
|---|---|
| Does the cursor stop on details? | No: the arrow keys pass them, and Tab goes into them |
| How high are details? | As high as their content; the grid measures them |
| Details of a row that has rows below it | None: its sign opens those rows |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host draws many heavy details | low | Only details in view are built |

## Open points

None.

## Release and rollback

The feature is new and off until a host asks for it. It is taken back by a release without it.
