# log-view: overview (feature, v1)

Non-normative. Requirements (`LOG-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can follow, filter, search and read log lines as they arrive (roadmap F-92, `RKE-109`).

## Scope and non-goals

The log is in `model.log` and uses no item of Rune. The view is in `view.operations`. Both come with the feature `operations`.

**Non-goals:** reading files or connections; parsing raw output into level, time and source; colours of a terminal; export;
saved filters; reading or comparing times.

## Success criteria

- An application connects a log in fewer than 100 lines; the gallery's `logs.rs` is the measure.
- The owner finds the newest error of the gallery's log and reads its whole text without help.

## Assumptions and dependencies

- `forms-and-validation` and `action-approval` provide `revealed` in `model.form`, which shows hidden signs by their code.
- `navigation-and-states` provides the panel for an empty view.
- The host splits what its services write into `LogEntry`.

## Decisions and alternatives

- **Structured lines** instead of the log view of Rune: that one shows raw process output with its colours. It has no level, no
  source, no filter and no details. A host with raw output can use it beside this one.
- **Clean on arrival** instead of on drawing: each line is cleaned once, and copy, search and view work on the same text.
- **Numbers instead of places**: a number stays with its line while older lines go, so selection and matches need no repair.
- **Matches are marked, other lines stay**: the cause of a fault often stands above it. Hiding them is one check box away.
- **One line for each row, the whole text below the list**: rows of one height make a log of 20,000 lines quick, and a long
  stack trace does not push the other lines away.
- **Selecting a line above the end stops following**: the reader must not lose the line they chose.

## Risks

| Risk | Level | Response |
|---|---|---|
| A host shows a log with secrets | medium | The library cannot know them; the security section names the host's duty |
| Many lines arrive between two frames | low | Adding a line does not draw; the view draws only the rows in view |
| A filter over a full log takes a frame | low | The filter runs once for each change, not for each frame |

## Open points

None.

## Release and rollback

The feature `operations` is new. Taking it back removes its modules; nothing is stored.
