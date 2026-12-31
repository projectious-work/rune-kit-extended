# notification-center: overview (feature, v1)

Non-normative. Requirements (`NTF-NNN`) are in `requirements.md`; names and formats in `interfaces.toml`.

## Goal

Users find messages again that they missed or closed, and act on them (`RKE-096`, roadmap F-107).

## Scope and non-goals

A list of messages, a bell that counts the unread ones, and a popover that joins both, in `view.notices` (feature `notices`).

**Non-goals:** short messages that vanish (Rune Kit has toasts), messages of the operating system, storing or fetching messages, and settings for
which messages come.

## Design notes

- **The host holds the messages.** It passes them with each frame and applies the events. So the same messages can stand in a popover and
  on a page of their own.
- **The host passes the time.** The library reads no clock, so a picture is the same on every day.
- **At most 200 messages are drawn.** Nobody reads further down in such a list. A host with more offers a search of its own.

## Success criteria

- A host shows bell and popover with fewer than 40 lines besides its own data; the page `notifications` of the gallery is the measure.
- A user clears ten messages with the keyboard without looking for the focus once.

## Assumptions and dependencies

- Rune Kit's `Popover` keeps its content inside the window and lets it shrink, as in the pinned revision.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| A limit of 200 | a list that draws only what is in sight | the entries have different heights, and more would not be read |
| Dates in words from `NoticeMessages` | "3 hours ago" | such a text gets wrong while nobody redraws it |
| Removing acts at once, and the host offers to undo it | a question before each removal | a message is easily brought back, and a question for each one would tire |
| One action for each message | a row of actions | the message leads to the place where the user decides |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host announces every message and disturbs people who use a screen reader | medium | announcing is a call of its own, and only errors interrupt |

## Open points

None.

## Release and rollback

The feature only adds. It is taken back by a release without it.
