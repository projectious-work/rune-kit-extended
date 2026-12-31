# range-entry: overview (feature, v1)

Non-normative. Requirements (`RGE-NNN`) are in `requirements.md`; names, limits and keys in `interfaces.toml`. Basis:
`rune-kit-extended-architecture@v7`. Roadmap: F-42.

## Goal

Users enter numbers as in a spreadsheet: they select a block of cells, fill it, copy it, paste into it and empty it, and
the host checks each value. There are no formulas.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| One block of cells next to each other | Several blocks at once |
| Fill with a step | Lists such as names of months |
| Checks by the host | Formulas (idea 86, left out for now) |

## Success criteria

- A plan of a year is filled without typing each cell (journey J1).
- A step is accepted as a whole or not at all (journey J2).

## Assumptions and dependencies

- `data-grid@v5` defines cells, editors, copy and paste.
- `grid-analysis@v1` takes an edit back.

## Decisions and alternatives

| Question | Decision |
|---|---|
| How does a fill go on? | Two or more numbers or dates with the same step go on by it; anything else starts over |
| What if one of many values is refused? | None is proposed, and the grid names the reason and marks the cells |
| How does a finger select a block? | A button lets the next tap set the other corner; dragging scrolls |

## Risks

| Risk | Level | Response |
|---|---|---|
| A fill overwrites cells unnoticed | low | It is one step and one undo |

## Open points

None.

## Release and rollback

The feature is new and off until a host asks for it. It is taken back by a release without it.
