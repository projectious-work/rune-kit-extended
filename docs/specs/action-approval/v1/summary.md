# Users read exactly what an AI agent wants to do and approve it

## In short

An AI agent in an application can propose actions, such as sending an email or deleting a file. The application declares which
actions exist. The library checks each proposal against that declaration and shows the user the checked values. What the user
reads is what the application gets back to run. Proposals with unknown or wrong actions never reach the user.

## What changes

| Topic | Before | After |
|---|---|---|
| Asking before an agent acts | Each application builds its own dialog | One ready component |
| Where the shown text comes from | Often from the agent itself | Titles, labels and warnings from the application, only values from the agent |
| Unknown actions | Up to each application | Refused before the user sees anything |
| Hidden signs in a value | Not visible | Shown as a mark, such as ‹U+202E› |

## What it looks like

![Three actions to approve](design/three-actions.png)

![A hidden sign made visible](design/hidden-sign.png)

## Options with pros and cons

### One list with a check box for each action (recommended)

The user sees all actions of a proposal together, leaves out single ones and decides once.

![All actions in one list](design/three-actions.png)

- For: The user sees how the actions belong together.
- For: One decision for a harmless list, however long.
- Against: Leaving out one action can make a later one pointless. The application has to notice that.
- Effort: medium

### One question after the other

Each action is shown alone and approved or rejected.

![One action alone](design/single-question.png)

- For: Each action gets full attention.
- Against: Many questions in a row lead to approving without reading.
- Effort: low

## What you decide

| Point | What it means |
|---|---|
| Actions with a warning start not selected | The user has to select a deletion by hand before it can be approved. |
| One wrong action refuses the whole proposal | The agent has to propose again; the user never sees half a proposal. |
| No explanation by the agent in the list | The application can show the agent's words elsewhere, such as in the chat, but not as part of the approval. |
| Field types of their own instead of those of the forms | Forms know secret fields and texts without a limit, which an approval must not have. Only the options of a choice are shared. |
| At most 20 actions and 65,536 bytes in a proposal | The application can change both. |
| No "always allow" | A standing permission would be a separate feature. |
| All in one list, not one question after the other | Users decide once for a proposal, not once for each action. |
| A left-out action can break a later one | The application has to notice that before it runs the rest. |
| Hidden signs are shown, not refused | Some languages and pictograms need them; such a value is harder to read. |
| Letters that look alike are not marked | A letter of another alphabet can deceive. The application narrows such values by a rule of its own. |
| A waiting list never expires | The application withdraws it when it is out of date. |
| Approval is no permission | The application checks again whether the user may do it. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Status

| Step | State | Deviation |
|---|---|---|
| Check, component and their tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that list every text of the library | Add the new texts, or use the default for the rest. Going back means removing them. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| What the user reads is what the application gets to run. | `ACA-015`, `ACA-030` |
| Actions that the application did not declare never reach the user. | `ACA-010`, `ACA-011` |
| No value is shortened, and hidden signs are shown. | `ACA-021`, `ACA-022` |
| A list never changes while the user reads it. | `ACA-032` |
| A dangerous action runs only if the user selected it by hand. | `ACA-024` |

## The contract in prose

The application writes a catalog. It names each kind of action, gives it a title and, if it is dangerous, a warning, and lists
its fields. A field takes a text up to a length, a whole number in a range, yes or no, or one of a few options. The application
can limit how many actions of a kind one proposal may hold, and can add a rule of its own, such as "only files in this folder".

When the agent proposes something, the application passes it on as it came. The check first looks at the size, then at each
action: is the kind known, is every field known and given once, is every required field there, does each value fit? The first
problem refuses the whole proposal. The refusal says which action and which declared field was wrong, and never repeats the
words of the agent. The application can send it back to the agent. The user sees nothing of it.

If everything fits, there is a checked list. Only the check can make one, and nothing can change it afterwards. The application
hands it to the component. Each action is a card with a check box, the title, the warning and all fields with their whole
values. A field that the agent left out says "Not given". Signs that have no shape or that turn letters around are shown as
marks, and so is space at the start or end of a text.

Actions without a warning start selected, those with a warning do not. One button approves the selected actions and names their
number, another rejects all. Neither has the focus at first, so that a key pressed by accident approves nothing. The decision
names the list, holds the approved actions with the values that were shown, and lists the others as rejected. Then the list is
gone.

While a list waits, no other can take its place. The application can withdraw it, for example when the agent is stopped. A press
that belongs to a withdrawn list does nothing.

The library runs nothing, stores nothing and grants nothing. The application checks again whether the user may do what they
approved.
