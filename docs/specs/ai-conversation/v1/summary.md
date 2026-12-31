# Users talk with an AI assistant and see what its answers rest on

## In short

An application that is connected to an AI service can show the conversation. Answers appear while they are written. The user opens
the sources of an answer, sees what the assistant did for it, attaches files, stops an answer, and approves or rejects what the
assistant wants to do. The library talks to no service. It treats every answer as the text of a stranger.

## What changes

| Topic | Before | After |
|---|---|---|
| Showing a conversation | Built by each application | One ready component |
| Answers that arrive in parts | The text jumps, or the end is out of view | The view stays at the end until the user looks back |
| Sources and steps | Left out, or part of the text | Parts of their own that open on demand |
| Formulas in an answer | Their source | Set as in a printed paper, as soon as they are complete |
| Links in an answer | Open at once | Reported to the application, which shows or asks first |

## What it looks like

![An answer with its steps and a source](design/conversation-light.png)

![An action that waits for approval](design/approval-light.png)

![The same conversation on a phone](design/conversation-narrow-dark.png)

## Options with pros and cons

### Actions wait below the messages (recommended)

What the assistant wants to do stands apart from its words, below the newest message.

![Action below the messages](design/approval-light.png)

- For: The assistant cannot write a text that looks like the approval.
- For: It is always at the same place, whichever answer it belongs to.
- Against: Who reads back does not see it; a button leads to it.
- Effort: low, since the approval of actions is there

### Actions stand inside the answer

What the assistant wants to do stands between its words, where it wrote about it.

- For: It is clear which answer the action belongs to.
- Against: Later messages move it away, and text around it can influence the user.
- Effort: medium

## What you decide

| Point | What it means |
|---|---|
| Pictures of an answer are not loaded | Loading one would tell a stranger that the user reads the answer. The description is shown instead. |
| Links are only reported | The application shows the address or asks before it opens it. |
| One answer at a time | While an answer runs, a new question waits in the field. |
| `Enter` sends, `Shift+Enter` makes a new line | As in most chats. |
| An answer ends at 256 KiB, a question at 16,000 characters | The application can change both. The view says when something is missing. |
| No editing of sent questions | The user asks again; the application can put the old question into the field. |
| No history, no list of conversations, no voice | They would be separate features. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial with a real AI service | not started | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| No link or picture of an answer opens or loads by itself. | `AIC-040`, `AIC-041` |
| An answer that is not whole says so. | `AIC-003`, `AIC-022` |
| Words that the user reads do not run away from them. | `AIC-011` |
| The assistant's words never look like an approval. | `AIC-050` |
| A question is not lost when it cannot be sent. | `AIC-030`, `AIC-032`, `AIC-034` |

## The contract in prose

An application that wants the conversation switches on the feature `assistant`, connects its AI service and says near the view that
an AI answers.

The application keeps the conversation. When the user sends a question, the application gets its text and the attached files. It
adds the question, starts an answer and asks its AI service. Each part that arrives goes into the running answer, and so do the
steps of the assistant and the sources. In the end the application says that the answer is complete, was stopped or broke off.

The text of an answer can hold headings, lists, tables and code. Program parts in it do nothing, and pictures are replaced by
their description. A number in the text that cites a source opens the passage below the answer. From there the user can ask for
the whole source.

The steps are closed at first and say how many there are. If one failed, that shows without opening them.

While an answer runs, the button for sending gives way to one that stops it. The draft of the next question can already be
written. If an answer broke off, its text stays, the reason stands below it, and the user can try again.

The view stays at the newest words. As soon as the user scrolls back, it stays where it is, and a button leads to the newest
message.

What the assistant wants to do waits below the messages, in the component that is already there for approvals.
