# Discuss a place in a document or a record

## In short

Users select words in a document and write a comment about them. Others answer beside the document until the question is resolved. The
marks stay at their words while the text changes. The same conversations work for a record, such as a booking.

## What changes

| Topic | Before | After |
|---|---|---|
| Questions about a text | In the text itself or in another program | Beside the words, in a conversation |
| Questions about a record | No component for it | A button with the number of comments, and the same conversations |
| Settled questions | Nothing to say it | Resolved, out of sight, and still there |

## What it looks like

![A new comment about words of a document](design/document.png)

![Comments on a phone](design/phone.png)

![How a comment comes to its place](diagrams/new-comment.toml)

## What you decide

| Point | What it means |
|---|---|
| Comments stand beside the document, not in it | The text and its Markdown are the same with and without comments. The application stores both. |
| A comment shows only when the application has it | After sending there is a short wait; in return nobody sees a comment that was not stored. |
| Lost words do not delete a conversation | If someone deletes the words the conversation stays and says so. |
| Comments are plain text | No bold words, links or names of people inside a comment in this version. |

## Terms and idea explained

- **Place:** the words that a conversation is about.
- **Conversation:** the first comment about a place and the answers to it.
- **Resolved:** the question is settled; the conversation shows only on request.

Example: Ada selects "about 300 guests" and asks whether there are enough chairs. Ben answers that he asks the parish hall. When the chairs
are ordered, Ada presses Resolve, and the mark goes.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Nothing that the user wrote is lost if the application cannot store it. | `COM-021` |
| A mark stays at its words while the text changes. | `COM-032` |
| Only one's own comments can be changed or deleted, and only after a question can one go. | `COM-012` |
| Typing on after sending never changes the document by mistake. | `COM-022` |
| Everything works with the keyboard. | `COM-051` |
| No words and no names appear in debug output. | `COM-060` |

## The contract in prose

The host owns the conversations and gives them to the column, with names and times as they shall read. The column shows them in that order,
open ones first by choice, and draws only those near the view. It knows no document: what a conversation is about are words, or the name of
a record.

Whatever the user writes, changes, deletes or resolves goes to the host as a request, one at a time. The column shows the result when the
host gives the conversations again. If the host fails, its reason stands at the place of the action and the words stay in the field. The
host checks every request; that a comment is the user's own only decides which buttons show.

In the editors a place is a range with its words. It moves with typing, undo and blocks, and is looked for again when the host opens a text
that changed. If the words are gone the place is lost and the conversation says so. The editor reports when the caret reaches a place, and
shows a place without taking the focus.

Conversations have limits, and hostile words cannot stop the application. No words and no names appear in debug output.
