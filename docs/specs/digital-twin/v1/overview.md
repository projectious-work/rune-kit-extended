# digital-twin: overview (feature, v1)

Non-normative. Requirements (`DTW-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users follow a simulated plant in a 3D scene linked to a grid, live charts and a Gantt plan (roadmap F-54).

## Scope and non-goals

The page Digital twin of `scene-gallery`. It takes the place of the crate's gallery for linked scenes (`RKA-086`).

**Non-goals:** connections to machines, historical data, a finished dashboard.

## Success criteria

- Users find the broken machine and repair it, without a hint.

## Assumptions and dependencies

- `scene-views`, `headless-simulation`, `physics`, and from the crate the data grid, the charts, the Gantt view and `LinkContext`.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| An example in the scene package | a page of the crate's gallery | the crate must not depend on the companions (`RKA-086`) |
| Selection through `LinkContext` | own events between the views | it is the public way for every linked view (`RKA-088`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| The example gets old when interfaces change | low | it is compiled and tested with every check |

## Open points

None beyond `scene-trial`.

## Release and rollback

Only an example; it can be removed without effect.
