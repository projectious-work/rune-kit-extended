# mailbox: overview (feature, v1)

Non-normative. Requirements (`MBX-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

An application can show a mailbox (F-168): a list of messages, the open one, and one to write. The library draws and reports; the application
fetches, sends and stores.

## Scope and non-goals

1. **List:** messages by day and thread, with marks, labels, selection and actions of the host.
2. **Reading pane:** head, notices, files and text of one message.
3. **Writing:** recipients as chips, subject, text with a form, files, quoted text and the state of the draft.

**Non-goals:** fetching, sending and storing; detecting spam; making safe content of HTML; folders and search, for which the library has other
parts; a picker for the time of a snooze.

## Success criteria

- A host shows a mailbox with fewer than 60 lines of code beside its data.
- A user works through the list with the keys alone.
- No sender learns that a message was read unless the user allows it.

## Assumptions and dependencies

- Each message has an identity that stays. The host names the thread that a message belongs to.
- `document-viewer` draws the text with its limits and its rules for links.
- `block-editor` is the field for the text of a draft.
- The strip of files comes from `talks`.

## Decisions and alternatives

- **The host gives Markdown or plain text, never HTML.** Making HTML safe is a task of its own, and each host has its own means.
- **Pictures are asked for by their place.** The library opens no connection, so it cannot load one by mistake.
- **A swipe is a second way.** Each action is there without it, for users who work with keys or a screen reader.
- **The list holds all messages in memory.** With 100,000 it stays fast, and the host need not load by pages.
- **The writing field takes the place of the reading pane.** The host can also show it alone.
- **Plain fields for recipients instead of a book of addresses.** Hosts have their own books; they answer with suggestions.

## Risks

| Risk | Level | Response |
|---|---|---|
| A name imitates another sender | high | The address shows instead, with a warning (`MBX-034`, `MBX-071`) |
| A message reports that it was read | high | Nothing loads before the user allows it (`MBX-072`, `MBX-073`) |
| A message holds the window | medium | Limits for texts, and one budget for all names in view |
| The user sends too early | medium | The view says what is missing (`MBX-104`) |

## Open points

| Point | Who decides | By when |
|---|---|---|
| The concept has no requirement for a mailbox yet. The capability matrix names it beside the nearest one. | The owner | With the next version of the concept |

## Release and rollback

Additive, behind the feature `mailbox`. It is taken back by a release without it.
