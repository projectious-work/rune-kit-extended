# tree-table: overview (feature, v1)

Non-normative. Requirements (`TRT-NNN`) are in `requirements.md`; names, limits and keys in `interfaces.toml`. Basis:
`rune-kit-extended-architecture@v7`. Roadmap: F-82.

## Goal

Users read data that stand below each other, such as tasks below phases or accounts below groups, in the same table that
sorts, filters and edits. Each row says which row is above it; the grid finds the order, the depth and the sums.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| Rows that name the row above them | Moving a row below another one |
| Sums of what is below a row | A tree whose lower rows are loaded later from a provider |

## Success criteria

- A filter never shows a hit without the rows above it (journey J1, step 2).
- A tree of 20,000 rows is planned without a visible stop (journey J2, step 2).

## Assumptions and dependencies

- `data-grid@v3` defines the plan, the arrangement and the events.

## Decisions and alternatives

| Question | Decision |
|---|---|
| Where do rows without a hit go that have a hit below them? | They stay, in quiet text, so that a hit can be understood |
| What does a hit show of the rows below it? | All of them |
| Groups of the arrangement in a tree | Not used: a row cannot be below two things at once |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host gives rows that are above each other in a circle | low | The grid shows the error state and names the rows |

## Open points

None.

## Release and rollback

The feature is new and off until a host asks for it. It is taken back by a release without it.
