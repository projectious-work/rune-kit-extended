# recurrence: overview (feature, v1)

Non-normative. Requirements (`REC-NNN`) are in `requirements.md`; names and keys in `interfaces.toml`.

## Goal

Users plan repeated events and read a calendar as a list or a year in any time zone (F-96, `RKE-101`).

## Scope and non-goals

1. **Model** (`model.schedule`): rules, exceptions, their dates, and the text of RFC 5545.
2. **View** (`view.schedule`): the modes agenda and year of `ScheduleView`, and `RepeatField`.

**Non-goals:** the parts of RFC 5545 that people do not set by hand (`BYSETPOS`, `BYWEEKNO`, hours and minutes), several rules
for one appointment, "this and all later ones", whole calendar files (`exchange`). The `CalendarView` of `planning-views` shows no
repeated appointments; `ScheduleView` is the view for them.

## Success criteria

- The dates of each kind of rule agree with a list worked out by hand, across a change of the clocks and leap years.
- A user sets "every two weeks on Tuesday and Thursday, eleven times" with five presses.
- The dates of a daily rule in the year 9000 are found without walking there.

## Assumptions and dependencies

- `calendar-hours` gives the schedule, the state and the events.
- Time zones come with `model.time`.

## Decisions and alternatives

- **An own small calculation instead of a crate.** The part of RFC 5545 that is needed is about 300 lines; the known crates bring
  another date library beside `jiff`.
- **A rule must fall on its first date.** RFC 5545 leaves this open, and calendars treat it in different ways.
- **An exception belongs to the date that the rule gives**, so a moved date keeps its identity.
- **The host asks "this one or all".** The view cannot know whether a rule may be changed; `Schedule` has a method for each.
- **The field has buttons, no text.** It needs no state of its own and cannot hold a wrong rule.
- **The buttons go to further lines** instead of being cut off in a narrow column.

| Question | Decision |
|---|---|
| All dates of "the 5th of each month" to another day | Refused with `NamesDay`: the rule names the day. The time of day can change |
| Longest repeated appointment | 31 days, so that a day has to look back only so far |

## Risks

| Risk | Level | Response |
|---|---|---|
| Users expect "this and all later ones" | medium | The summary names it; a host can split the appointment |
| A rule from another calendar is refused | low | The reason names the part; the host can show the dates without the rule |

## Open points

None.

## Release and rollback

Everything is new behind the Cargo feature `scheduling`. It is taken back by a release without it. Hosts that stored rules keep
them as the text of RFC 5545, which other programs read.
