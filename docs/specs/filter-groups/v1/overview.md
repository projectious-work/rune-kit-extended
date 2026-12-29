# filter-groups: overview (feature, v1)

Non-normative. Requirements (`FLG-NNN`) are in `requirements.md`; names, limits and keys in `interfaces.toml`. Basis:
`rune-kit-extended-architecture@v7`. Roadmap: F-72.

## Goal

Users build a filter from several conditions, joined by and and or, and see at once what each of them does.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| Conditions on columns, in groups | Conditions that compare two columns |
| Counts for each condition | Counts for a provider: the grid does not know its rows |

## Success criteria

- A user reads the whole filter as one sentence (journey J1, step 3).
- An unfinished condition never empties the table (journey J1, step 1).

## Assumptions and dependencies

- `data-grid@v3` keeps the condition in the arrangement and stores it.

## Decisions and alternatives

| Question | Decision |
|---|---|
| Does an unfinished condition filter? | No; it says that it has no effect yet |
| Which way does a new group join? | The other way than the group around it, because that is what it is for |
| Conditions that the controls cannot build | They stay as they are, in words, and can be removed |

## Risks

| Risk | Level | Response |
|---|---|---|
| Many conditions on many rows cost time | low | Limits, and no counts from 1,000,000 values on |

## Open points

None.

## Release and rollback

The feature is new and off until a host asks for it. It is taken back by a release without it.
