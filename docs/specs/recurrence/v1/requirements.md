# recurrence: requirements (feature, v1)

Normative, *EARS* style. IDs `REC-NNN` are unique in this slug and never reused. Names and keys are in
`interfaces.toml`, which prevails for them.

## Rules

- **REC-001** A rule SHALL give the dates of every n-th day, of weekdays of every n-th week, of a day or a weekday of every n-th
  month, or of the date of the first time in every n-th year. A month or year without the date SHALL be left out.
- **REC-002** A rule SHALL end never, after a number of times, or with the last time on or before a date. Dates with an
  exception SHALL count.
- **REC-003** The work to find the dates of a range SHALL not grow with the distance of the range from the first date.
- **REC-004** If a rule is out of the limits of `limits`, names no possible day, or does not fall on its first date, then it
  SHALL be refused with its reason.
- **REC-005** A rule SHALL be read from and written as an `RRULE` of RFC 5545. If the text has a part that this version does
  not know, then it SHALL be refused with the name of the part.
- **REC-006** If the text of a rule ends at an instant, then the last time SHALL be the last one that starts at or before it.

## Repeated appointments

- **REC-010** Each time SHALL start at the same time of day in the zone of the rule, also after a change of the clocks. A change
  that the host applies to one date SHALL leave the others as they are.
- **REC-011** The host SHALL be able to cancel one date, to move it, and to put it back.
- **REC-012** When the host applies a change to all dates, the rule and its exceptions SHALL move with the appointment. If the
  rule names a day of the month and the change would leave it, then the change SHALL be refused.
- **REC-013** If repeated appointments give more dates in a range than `limits.found`, then the schedule SHALL give so many and
  SHALL say that it was cut.

## Agenda and year

- **REC-020** An agenda SHALL list the appointments of `limits.agenda_days` days by start, with their day at the first of each
  day. Up and Down SHALL go through them, and the chosen one SHALL be in view.
- **REC-021** Where nothing takes place in the days shown, the view SHALL say so.
- **REC-022** The buttons and the Page keys SHALL go on by the days shown, without a gap.
- **REC-023** A year SHALL show each day once, with a ground that is stronger the more takes place, and its name SHALL give the
  number. A press on a day SHALL open it.

## Setting a rule

- **REC-030** The field SHALL let the user set how often, the interval, the days and the end by buttons, and SHALL report each
  new rule once.
- **REC-031** Every rule that the field reports SHALL be valid for the given first date.
- **REC-032** The last date SHALL go by steps of the rule and not before the first date.
- **REC-033** The field SHALL say the rule as a sentence, and the host SHALL be able to get the same sentence.
- **REC-034** While it is disabled, the field SHALL show the rule and report nothing.

## Quality

- **Functional suitability (correctness):** 0 differences between the dates of the rules and the lists worked out by hand.
- **Performance efficiency (capacity):** a range is found with at most 5,000 results and without walking from the first date
  (`REC-003`, `REC-013`).
- **Reliability (faultlessness):** 0 panics with generated rules, exceptions and dates at the ends of the calendar.

## Security and data

The text of a rule is untrusted input: its length and numbers are bounded, and an error names the part, not the text. The
component stores nothing and opens no file or network connection.
