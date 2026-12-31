# guided-tours: overview (feature, v1)

Non-normative. Requirements (`GDT-NNN`) are in `requirements.md`; names and formats in `interfaces.toml`.

## Goal

Users learn an application where they use it, step by step, and see what to do first (`RKE-096`, roadmap F-114).

## Scope and non-goals

A tour that lights up one element after the other, and a list of first tasks, in `view.notices` (feature `notices`).

**Non-goals:** recording a tour, steps that wait until the user did something, videos, and storing who has seen which tour.

## Design notes

- **A step names the key of an element.** The application needs no change to its view, and a tour can be written beside it.
- **The host changes pages.** `StepShown` comes before the next picture, so a host opens the page that the step is about, and the light
  finds the element there.
- **Tour and quick start are separate.** A task of a quick start can begin a tour, open a page or do something at once.

## Success criteria

- A host adds a tour of five steps with fewer than 40 lines; the page `tours` of the gallery is the measure.

## Assumptions and dependencies

- Rune tells a component where an element with a key stands in the window, as in the pinned revision.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The rest of the page cannot be used | a tour beside the work | a press next to the light would change things that the user does not know yet |
| The focus stays on the button that leads on | focus on each new card | *Enter* leads through the whole tour; the words are announced |

## Risks

| Risk | Level | Response |
|---|---|---|
| A key is renamed and a step points at nothing | medium | the step shows in the middle; a test of the host can look for its keys |
| Tours start by themselves and disturb | medium | the library never starts one |

## Open points

None.

## Release and rollback

The feature only adds. It is taken back by a release without it.
