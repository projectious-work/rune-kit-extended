# talks: overview (feature, v1)

Non-normative. Requirements (`TLK-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

An application can show conversations between people (F-169): a team that talks in channels, two people, or a forum with questions. The
library draws and reports; the application has the messages, the accounts and the network.

## Scope and non-goals

1. **Talk:** messages with days, unread ones, quotes, reactions, files, states, who types and who has read.
2. **Thread:** the same view with the answers to one message.
3. **Field:** the next message with mentions and files, and the change of an old one.
4. **List:** channels and talks with the numbers of unread messages.
5. **Question:** the plain form for forums, with votes and a best answer.
6. **Strip of files:** `AttachmentStrip` in `view.patterns`, which a view for mail uses too.

**Non-goals:** sending and receiving; who may do what; moderation; voice and video; formatted text in messages; changing an answer of a
forum in the page; a search in old messages.

## Success criteria

- A host shows a channel with fewer than 60 lines of code.
- A person who reads old messages loses their place neither when new messages come nor when older ones load.

## Assumptions and dependencies

- Each message has an identity that stays. One that is being sent gets its identity from the service later.
- The host knows whether the window is in front, and decides what "read" means for others.

## Decisions and alternatives

- **A view of its own beside `assistant`.** An answer of an AI service grows and has sources and steps; people react, quote and read at
  different times. What both share, the limits for dense texts, lies in the base.
- **Plain text with addresses and mentions.** Marks such as `**bold**` were left out: each service has other rules for them, and the views
  would promise one. The type `TalkText` can get more pieces later.
- **A mention is a place in the text with an identity.** A name alone cannot tell two people apart. When the user changes the letters of a
  mention, it becomes plain text.
- **Reactions are named by the host and drawn as icons.** The fonts of the library have no emoji. A host with such a font gives letters.
- **The thread is the same view.** The host builds a second state with the answers. There is one set of rules for both.
- **Left aligned, not bubbles.** Long texts and files of several people read better in one column, also on a phone.
- **Deleted messages stay as a line.** Otherwise answers would lose what they refer to. A host that wants them gone removes them.

## Risks

| Risk | Level | Response |
|---|---|---|
| A message imitates another person or a file name | medium | Signs that cannot be seen show their code; letters that look alike are not marked |
| A message holds the window | medium | Limits for bytes and for dense marks over the whole conversation |
| Someone follows a prepared address | medium | Nothing opens by itself; the guide says that the host shows the whole address first |
| The user sends to the wrong talk | low | Each talk keeps its own draft, because each has its own state |

## Open points

| Point | Who decides | By when |
|---|---|---|
| The concept has no requirement for conversations between people yet; the capability matrix names them beside the nearest one | The owner of the product | With the next version of the concept |

## Release and rollback

Additive, behind the feature `talks`. It is taken back by a release without it.
