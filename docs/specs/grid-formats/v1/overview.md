# grid-formats: overview (feature, v1)

Non-normative. Requirements (`GRF-NNN`) are in `requirements.md`; names, limits and keys in `interfaces.toml`. Basis:
`rune-kit-extended-architecture@v7`. Roadmap: F-93.

## Goal

Users see at a glance which values are large, small or wrong, and keep the overview in wide and long tables.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| Color scale, bar and sign for a column | Rules that the user builds |
| Titles above columns | More than one level of titles |
| Pinned rows | Pinned rows at the bottom |

## Success criteria

- No meaning depends on color alone (journey J1, step 2).

## Assumptions and dependencies

- `data-grid@v5` defines columns and filters.
- The colors come from `GridFormatTokens`.

## Decisions and alternatives

| Question | Decision |
|---|---|
| Over which rows is a color measured? | Over the shown ones; for a provider over those that are there |
| Does a pinned row also stay in its place? | Yes, so that the order stays complete |
| Several signs for one value | The first rule that fits |

## Risks

| Risk | Level | Response |
|---|---|---|
| A color makes a value hard to read | low | The colors are mixed with the ground so that text keeps its contrast; a test measures it |

## Open points

None.

## Release and rollback

The feature is new and off until a host asks for it. It is taken back by a release without it.
