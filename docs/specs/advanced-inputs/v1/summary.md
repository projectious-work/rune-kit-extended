# Five inputs for what a text field cannot do

## In short

Forms get five more inputs: a number in the notation of the user's country, a list of tags, two lists to move entries between, a
tree to choose from, and a place to drop files. They look like the existing fields and work without a mouse.

## What changes

| Topic | Before | After |
|---|---|---|
| Numbers | Typed as text | Read exactly in the user's notation, such as 1.234,50 |
| Several names or labels | One text field | Tags, also from a pasted list |
| Choosing a team | Check boxes | Two lists with search |
| Choosing from a tree | Not available | A tree that loads its branches when they are opened |
| Files | Only through a dialog of the application | Dropped or chosen, with a reason for each refused file |

## What it looks like

![The five inputs](design/inputs.png)

## What you decide

| Point | What it means |
|---|---|
| Digits in groups of three | The Indian notation 1,00,000 is refused; the same number without commas is accepted. |
| Upper and lower case | "Anna" and "anna" are the same tag. |
| Search in the tree | It finds only what has been loaded. |
| Not inside the existing form component | An application places these inputs beside the form; the frozen form stays as it is. |
| Size of a dropped file | The library asks the system for the size of a file, but never reads what is in it. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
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
| A number is never rounded or guessed; wrong input is named. | `ADV-010`, `ADV-011`, `ADV-012` |
| The library opens and reads no file. | `ADV-050` |
| Each refused tag or file is named with its reason. | `ADV-021`, `ADV-051` |
| Everything works by keyboard. | `ADV-003` |

## The contract in prose

All five inputs show a label, a hint and an error text like the other fields, can be marked as required and can be disabled. Each
finished action is reported once, and typing at each change of the text; the input never changes the application's data itself.

**Number.** The text is read with the separators of the user's country into an exact decimal number. Wrong characters, wrong
groups, too many digits or a value outside the bounds are reported and give no number. The arrow keys add or subtract a step. An
error appears only when the user leaves the field or presses Enter, not while typing.

**Tags.** Enter or a comma adds a tag; a pasted list adds all its parts at once. Parts that exist already, are too long or exceed
the limit are not added and are named. Up to eight suggestions of the application can be offered.

**Two lists.** The left list holds what can be chosen, the right one what is chosen. Both can be searched. "Move all" moves only
what the search shows, so nothing moves unseen.

**Tree.** Branches are requested when they are opened; a failure is shown with a way to try again. The search lists matching
entries with their path. The application says whether one or several entries can be chosen. Only the rows in view are drawn.

**Files.** Dropped files are checked for ending, size and number, and each refused one is named. If there are too many, all are
refused. A button asks the application to open its file dialog, and the same rules apply. These rules help the user and protect
nothing: the application checks what it reads.

Nothing is stored.
