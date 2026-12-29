# bulk-actions: overview (feature, v1)

Non-normative. Requirements (`BKA-NNN`) are in `requirements.md`; names, limits and keys in `interfaces.toml`. Basis:
`rune-kit-extended-architecture@v7`. Roadmap: F-83.

## Goal

Users tick several rows, choose an action and read what it will change before they agree.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| Boxes that select rows by a plain press | Running the action: the host does that |
| A preview made by the host | Progress of a long action |

## Success criteria

- Nothing changes before the user has seen a preview that is still true (journey J2).

## Assumptions and dependencies

- `data-grid@v3` defines the selection.

## Decisions and alternatives

| Question | Decision |
|---|---|
| Who knows what an action does? | The host: it gives a plan, and the grid shows it |
| What has the focus in the preview? | Cancel, so that Enter pressed twice does no harm |
| What if rows change meanwhile? | The grid compares again when the user agrees, and asks for another look |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host shows a plan and does something else | low | The confirmed plan itself is handed over; it is the list to carry out |

## Open points

None.

## Release and rollback

The feature is new and off until a host asks for it. It is taken back by a release without it.
