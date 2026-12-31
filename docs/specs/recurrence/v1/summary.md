# Repeated events, an agenda and a year in any time zone

## In short

Users say how an appointment repeats and see all its dates. They can change one date alone or all of them. An agenda lists what
comes next, and a year shows how full each day is.

## What changes

| Topic | Before | After |
|---|---|---|
| Repeated appointments | Each date had to be entered alone | One rule gives all dates |
| One other date | Not possible | A date can be moved or left out, and put back |
| What comes next | Only by paging through months | An agenda, as a list |
| A year | Not shown | Twelve months with the number of appointments of each day |

## What it looks like

![The field for a rule](design/repeat-weekly.png)

![An agenda](design/agenda.png)

![A year](design/year.png)

## What you decide

| Point | What it means |
|---|---|
| The common rules only | Every day, days of a week, a day of a month, a date of a year. Rarer rules of other calendars are refused with their reason. |
| The time of day stays | A meeting at nine stays at nine when the clocks change, in the zone in which it was made. |
| One date or all | The calendar reports the date that the user moved. The application asks whether all dates are meant. |
| "This and all later ones" is missing | An application can do it with two appointments; a later version may bring it. |
| The day of the first date is fixed | A rule begins with its first date, so the button of that weekday cannot be turned off. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A rule gives the same dates in every zone in which it is shown. | `REC-001`, `REC-010` |
| A date far in the future is found at once. | `REC-003` |
| No rule can stop the window. | `REC-013` |

## The contract in prose

A rule says every how many days, weeks, months or years something takes place, on which days, and when it ends: never, after a
number of times, or on a date. Rules can be read from and written as the text that other calendars use. What this library does
not know is refused and never guessed.

A month without the 31st is left out, as other calendars do it. A single date can be moved, cancelled or put back. If all dates
move, the dates that were changed alone keep their change.

The field for a rule has buttons only, so that nothing can be written wrong. A sentence below says the rule in words.

The agenda shows four weeks from a day on. A day without appointments has no line. The year colors each day by the number of
its appointments and says the number to a screen reader; a press opens the day.
