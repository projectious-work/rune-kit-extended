# saved-views: overview (feature, v1)

Non-normative. Requirements (`SVV-NNN`) are in `requirements.md`; names, limits and keys in `interfaces.toml`. Basis:
`rune-kit-extended-architecture@v7`. Roadmap: F-73.

## Goal

Users keep an arrangement of a table, with its order, filters, conditions, groups and columns, under a name and come
back to it with one press. The host stores the list.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| Choose, save, update, rename and delete | Storing: the host decides where |
| Views that only the host changes | Rights of single users |

## Success criteria

- A user sees whether the table still is the chosen view (journey J1, step 2).

## Assumptions and dependencies

- `data-grid@v3` stores a `ViewConfig`; each view holds one.

## Decisions and alternatives

| Question | Decision |
|---|---|
| Is a change saved on its own? | No: the user updates the view or discards the change |
| Is deleting asked? | Yes, in place; the host gets the view back from `remove` and can offer an undo |
| When are two arrangements the same? | When they show the same, however the columns are written down |

## Risks

| Risk | Level | Response |
|---|---|---|
| A view names columns that the application no longer has | medium | They are left out, and the user reads so |

## Open points

None.

## Release and rollback

The feature is new and off until a host asks for it. It is taken back by a release without it.
