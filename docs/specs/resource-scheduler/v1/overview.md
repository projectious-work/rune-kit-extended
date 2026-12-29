# resource-scheduler: overview (feature, v1)

Non-normative. Requirements (`RSC-NNN`) are in `requirements.md`; names and keys in `interfaces.toml`.

## Goal

Planners book people or rooms by the hour without overlaps (F-88, `RKE-101`).

## Scope and non-goals

1. **Model** (`model.schedule`): what can be booked, and the conflicts of a resource.
2. **View** (`view.schedule`): `BookingView` with the zooms day and week.

**Non-goals:** several bookings of one resource at once (seats of a room), travel times, prices, automatic planning, sorting and
grouping of the rows.

## Success criteria

- No sequence of drags and keys in the tests gives a proposal that overlaps a known booking.
- 3,000 resources open and scroll with the elements of the visible rows only.
- A planner finds the reason of a refusal in words.

## Assumptions and dependencies

- `calendar-hours` and `recurrence` give schedule, rules, proposals and the behavior of a change.
- The host checks again before it stores, because others may book at the same time.

## Decisions and alternatives

- **The rows are resources and the time goes to the right**, as in the resources view of `planning-views`. That view stays as it
  is: it shows work by day.
- **The view refuses what it knows to be taken.** To ask the host would only delay the same answer.
- **Steps of 15 minutes in a day and of an hour in a week**, as wide as a pointer can hit.
- **Closed hours do not refuse.** Whether they bind is a rule of the host.

## Risks

| Risk | Level | Response |
|---|---|---|
| Two planners book the same time | medium | The host has the last word; its refusal shows with a reason |
| Short bookings have no room for a title in a week | medium | The name has all; the day shows them wider |

## Open points

None.

## Release and rollback

Everything is new behind the Cargo feature `scheduling`. It is taken back by a release without it; no stored data depend
on it.
