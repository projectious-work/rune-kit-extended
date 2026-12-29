# ai-conversation: overview (feature, v1)

Non-normative. Requirements (`AIC-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users follow a streamed answer, open its sources, see what an agent did, and approve or reject its actions (roadmap F-55,
`RKE-108`).

## Scope and non-goals

`Conversation` is in `view.assistant` and comes with the feature `assistant`, which needs `document-view`.

**Non-goals:** talking to a service or knowing its protocol; storing or listing conversations; editing sent questions; branches of
an answer; ratings; voice; showing the thoughts of a model as such; loading pictures of an answer; choosing files.

## Success criteria

- An application connects a conversation in fewer than 200 lines; the gallery's `conversation.rs` is the measure.
- The owner can say from the gallery's answer which statement rests on which source.

## Assumptions and dependencies

- `document-viewer` provides the Markdown of an answer with its limits and its rules for links.
- `action-approval` provides the checked list of actions. The host builds it and hands it to the conversation.
- The host turns the protocol of its service into parts, steps and sources, and turns citations into links such as `[1](#source-1)`.

## Decisions and alternatives

- **The host pushes parts**, the library asks for nothing: the library opens no connection and starts no thread.
- **Actions below the messages**, not in an answer: words of the agent beside a button could steer the decision.
- **Citations are links to a place in the answer** instead of a syntax of their own: they are Markdown, and a host that does nothing
  shows plain links.
- **Nothing follows a refused part.** If later parts were added after one that was too long, the text would have a hole that
  nobody sees.
- **The arrival of words is not announced.** A screen reader hears when an answer starts and ends, and reads the text when the user
  wants it.
- **Questions are plain text**: the user sees what they wrote, letter by letter.
- **No motion for new words**: moving words are hard to read.

## Risks

| Risk | Level | Response |
|---|---|---|
| Users trust a wrong answer | high | Sources and steps are one press away; the host says near the view that an AI answers |
| An answer lures the user to a harmful address | medium | Links are only reported (`AIC-040`); the host shows the address |
| Repeated reading of a growing text gets slow | medium | Limit of an answer; measured in `AIC-014` |
| A host passes on text of an agent as the title of an action | medium | The approval takes titles from the host's declaration only (`ACA-015`) |

## Open points

None.

## Release and rollback

The feature `assistant` is new. Taking it back removes its module; nothing is stored.
