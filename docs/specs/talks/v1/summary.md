# People can talk to each other in an application

## In short

An application can show conversations as people know them from team chats: channels, messages, threads, reactions and files. A plain form
shows questions with answers and votes. The application sends and stores the messages; the library shows them.

## What changes

| Topic | Before | After |
|---|---|---|
| Messages between people | Every application draws its own | One view with threads, reactions, files and states |
| Long conversations | Nothing | Older messages load while scrolling, and new ones never pull the view away |
| Forums | Nothing | A question with answers, votes and a best answer |

## What it looks like

![A talk with its thread](design/talk-light.png)

![A name is suggested](design/mention-light.png)

![A talk on a phone](design/talk-phone-dark.png)

![A question with its answers](design/question-light.png)

![The way of a message](diagrams/message.toml)

## Options with pros and cons

### A view of its own (recommended)

People get a view that is made for them.

- For: Threads, reactions and reading have a place.
- For: The view for an AI service stays small.
- Against: Two views for conversations have to be kept.
- Effort: middle, since the base is shared

### One view for people and AI

The view for an AI service learns everything that people need.

- For: There is one view to learn.
- Against: Each application would carry steps and sources, or reactions and threads, that it does not need.
- Effort: high, since released rules would change

## What you decide

| Point | What it means |
|---|---|
| Messages are plain text | Addresses and mentions stand out, but there is no bold or italic text in this version. |
| Reactions are drawn icons | There are six, without the colored emoji of other programs. An application can add its own. |
| Names stand on the left, without bubbles | Long texts and files read better so. |

## Terms and idea explained

- **Mention:** a name behind the sign @. The person behind it can be told by the application.
- **Thread:** answers to one message that stand apart from the channel.

An example: Ann asks in the channel "Kassel" whether the offer is out. Bob answers in the thread of her message. Mira sees a 1 beside the
channel, reads, and gives the thumbs up.

## Status

| Step | State | Deviation |
|---|---|---|
| Views, field, list and question | done | None |
| Security test together with the other new parts | not started | None |
| Trial on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Nothing in a message opens or loads by itself. | `TLK-012` |
| Whoever reads above keeps their place. | `TLK-013`, `TLK-014` |
| Nothing is deleted without a question. | `TLK-043` |
| A message that failed is not lost. | `TLK-040` |

## The contract in prose

The application gives the messages with their authors and times. The library joins those of one person, puts a line before each new day and
before the first unread message, and reports what the user wants: send, change, delete, react or answer. Until the application agrees, it
shows what was there before.

Everything that a person wrote counts as written by a stranger. Long or prepared texts are shortened, hidden signs are shown by their
code, and an address is only reported.
