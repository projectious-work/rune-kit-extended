# Users follow a log, find the line that matters and read it whole

## In short

An application can show what its services write while they run. New lines appear at the end, and the view follows them until the
user looks back. The user narrows the lines by level and source, searches them and opens a single one. The library keeps a
limited number of lines and shows nothing in them that could deceive the reader.

## What changes

| Topic | Before | After |
|---|---|---|
| Showing a log | A plain text area, or a table built by each application | One ready component |
| New lines | The reader scrolls by hand | The view follows, and stops as soon as the user looks back |
| Finding a fault | Reading | Levels, one source, and a search that goes from match to match |
| A log that never ends | Fills the memory | The oldest lines make room |

## What it looks like

![A log with an open error](design/log-light.png)

![The same log on a phone](design/log-narrow-dark.png)

## Options with pros and cons

### Lines with a level, a time and a source (recommended)

The application says for each line how much it matters and where it comes from.

![Lines in columns](design/log-light.png)

- For: Users can filter without knowing how the text is written.
- For: A screen reader reads the parts in a fixed order.
- Against: The application has to split its raw output first.
- Effort: medium

### Raw output as a terminal shows it

The view of Rune for the output of a program shows the text as it comes, with its colours. An application can use it directly.

- For: Nothing to prepare.
- Against: No levels, no sources and no details of a single line.
- Effort: low

## What you decide

| Point | What it means |
|---|---|
| Only a limited log | 20,000 lines and 16 MiB; the application can change both. Older lines are gone from the view, not from their origin. |
| A line is cut after 16 KiB | The details say how much is missing. |
| Colours of a terminal are left out | The level alone sets the look, so that a line cannot pretend to be another. |
| Times are shown as the application writes them | The library reads no clock and knows no time zone. |
| No export and no saved searches | They would be separate features. |

## Status

| Step | State | Deviation |
|---|---|---|
| Model, component and their tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want the log | Switch on the feature `operations` and pass the lines on |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The newest line is in view until the user looks back. | `LOG-030` |
| Lines that the user reads do not run away from them. | `LOG-030`, `LOG-032` |
| A line cannot steer the view or hide a sign. | `LOG-010`, `LOG-011` |
| A log never grows without a limit. | `LOG-002`, `LOG-012` |

## The contract in prose

The application keeps a log and adds a line whenever its service writes one. A line has a level, a text and, if they are known,
a time and a source. The log gives every line a number that rises and is never used again. When it is full, the oldest line goes.

A line is cleaned once, when it arrives. What would steer a terminal is taken out. Signs without a shape are shown by their
code. A text that is too long is cut, and the details of the line say so.

The view shows one row for each line. The rest of a text with several lines is counted at the end of its row. Pressing a row, or
moving to it with the arrow keys, opens the whole text below the list. There it can be copied, and the log can be narrowed to the
source of that line.

The search marks its matches and goes from one to the next. All lines stay visible, because the reason for a fault often stands
just above it. A check box hides the lines without a match.

At the end of the log the view follows. When the user scrolls up or selects a line further up, it stays there and counts what
arrives. One button leads back to the newest line.
