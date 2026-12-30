# An approval that stays quick with prepared values

## In short

An agent can no longer freeze the window with a value in which marks are piled on the letters. The user still sees the whole value:
marks beyond what nearly every language needs are written as codes.

## What changes

| Topic | Before | After |
|---|---|---|
| Many marks on the letters of a value | Drawn, however long it takes | Written as codes, such as ‹U+0301› |
| Eleven rare characters that draw nothing | Not visible | Written as codes |

## What it looks like

As before; the codes look like the sign in the second picture:

![Three actions to approve](design/three-actions.png)

![A hidden sign made visible](design/hidden-sign.png)

![From the proposal to the decision](diagrams/approval.toml)

## What you decide

| Point | What it means |
|---|---|
| Such a value is hard to read | It is shown whole, and a user would not approve it. Only long values in a few languages with very many marks, such as Shan, are affected. |

## Status

| Step | State | Deviation |
|---|---|---|
| Limits and their tests | done | They are built before this contract, because the test found the gap late |
| Entry in the changelog | done | None |
| Security test of the release | done | Passed on 2026-12-30 on the code that is on `main` |

## What you or others have to do

| Who | What to do |
|---|---|
| All applications | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Prepared values cannot stop the window. | `ACA-012`, `ACA-026` |
| What the user reads is what the application gets to run. | `ACA-015`, `ACA-030` |
| No value is shortened, and hidden signs are shown. | `ACA-021`, `ACA-022` |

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

New is how a value looks in which marks such as accents are piled on the letters, or stand on far more of them than in nearly every language. A code is the
number of a sign in angle marks, such as ‹U+0301› for an accent. The first of them are drawn, the others are written as codes. The checked value itself does not change.
