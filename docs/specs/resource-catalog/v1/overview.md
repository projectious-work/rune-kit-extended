# resource-catalog: overview (feature, v1)

Non-normative. Requirements (`RCA-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users see which resources need help, how much they use, and find one among many (roadmap F-113, `RKE-109`).

## Scope and non-goals

`ResourceCatalog` and `StatusCard` are in `view.operations` and come with the feature `operations`.

**Non-goals:** asking services; histories and charts, which the feature `charts` draws; actions such as restarting; alarms;
relations between resources, which the network views show; states of the host's own.

## Success criteria

- An application connects a catalog in fewer than 100 lines; the gallery's `services.rs` is the measure.
- The owner names the resource of the gallery that needs help first, and why, without a search.

## Assumptions and dependencies

- `navigation-and-states` provides the panel for an empty view.
- The host maps the states of its services to `status` and writes figures in its own units.

## Decisions and alternatives

- **Cards** instead of a table: state and use are read together and fit a phone. The data grid remains for hosts that compare many
  columns.
- **Fixed states** instead of free ones: order, sign and colour can then be the same in every application.
- **Limits at each figure** instead of one for all: 90 % of a storage is a warning, 90 % of a processor may be planned.
- **The value is a text of the host** beside the share that is drawn: the library guesses no units.
- **Every card has room for the largest number of figures**: rows of one height keep a catalog of 20,000 resources quick.
- **A press chooses, a second one opens**, as in a list of files. It lets a host show details beside the cards.

## Risks

| Risk | Level | Response |
|---|---|---|
| A resource changes its state and its card moves while the user aims at it | medium | The chosen card stays chosen and keeps its key; a first press only chooses |
| Users read a stale state as the present one | medium | The host sets `Unknown` when it gets no answer; the note says since when |

## Open points

None.

## Release and rollback

The feature `operations` is new. Taking it back removes its modules; nothing is stored.
