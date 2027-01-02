# An application can show a mailbox

## In short

An application can show messages as people know them from a mail program: a list, the open message, and a form to write one. The application
fetches, sends and stores the messages; the library shows them and reports what the user wants.

## What changes

| Topic | Before | After |
|---|---|---|
| Mailbox | Every application draws its own | One view with list, reading pane and form |
| Many messages | Nothing | 100,000 in one list, by day and thread |
| Pictures from outside | Nothing | Blocked until the user allows them |

## What it looks like

![A list with an open message](design/letter-light.png)

![Several messages are selected](design/selected-light.png)

![The message opens below the list](design/below-dark.png)

![The list on a phone](design/phone-light.png)

![A message that cannot go yet](design/draft-light.png)

![The way of an opened message](diagrams/message.toml)

## Options with pros and cons

### The application converts HTML (recommended)

The library takes plain text or Markdown.

- For: The library needs no reader for HTML, which is large and a target for attacks.
- For: No message can bring its own look, so text stays readable.
- Against: A newsletter loses its layout.
- Effort: low for the library, middle for the application

### The library shows HTML

The library takes the message as it came.

- For: Newsletters look as their sender meant them.
- Against: Each gap in the reader would be a gap in every application.
- Effort: high

## What you decide

| Point | What it means |
|---|---|
| Messages have no colors or layout of their own | HTML is turned into text with headings, lists, tables and pictures. |
| The application names the actions | The library knows only flag, read and unread by itself. |
| A name that holds another address is not shown in the list | The user sees the real address at once. |

## Terms and idea explained

- **Thread:** a message and the answers to it, which stand together in one row.
- **Snooze:** the message goes and comes back later. The application does that.

An example: a message bears the name of the boss, but comes from a stranger. The list shows the address of the stranger, and the open message
warns.

## Status

| Step | State | Deviation |
|---|---|---|
| List, reading pane and form | done | None |
| Security test together with the other new parts | not started | None |
| Trial on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| No sender learns that a message was read unless the user allows it. | `MBX-072`, `MBX-073`, `MBX-074` |
| Nothing is sent before it is complete. | `MBX-104` |
| Nobody loses their place in the list. | `MBX-046`, `MBX-060` |

## The contract in prose

The application gives the messages with their senders, times and marks. The library puts them in order, joins threads and reports what the user
wants: open, flag, select, or an action that the application named. Until the application agrees, the list shows what was there before.

Everything in a message counts as written by a stranger. Long or prepared texts are shortened, hidden signs in names are shown by their code, and
pictures and links from outside are only reported.
