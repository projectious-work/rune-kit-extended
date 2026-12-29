# Write Markdown and see the result at once

## In short

Users write a document in Markdown and see beside it what it becomes. A toolbar and the usual keys set bold words, headings, lists,
links, pictures and tables, so nobody has to know the signs. The application stores the text.

## What changes

| Topic | Before | After |
|---|---|---|
| Documents | Can be read and searched | Can be written, too |
| Markdown signs | Had to be known | Come from buttons and keys; lists continue by themselves |
| What it will look like | Seen after saving | Seen while typing, at the same place |

## What it looks like

![Writing beside the preview](design/split.png)

![On a phone](design/phone.png)

![How a text is saved](diagrams/save.toml)

## What you decide

| Point | What it means |
|---|---|
| The text itself is edited, not the preview | What is stored is exactly what the user sees at the left. Writing in the formatted document is the block editor (F-87). |
| The application stores and chooses pictures | The library opens no file. The editor asks and waits for the answer. |
| Links are checked | Only addresses that a document may open can be inserted. |
| Up to 1 MiB | Larger texts are refused; the application can set another limit. |

## Terms and idea explained

- **Markdown:** plain text in which a few signs stand for form, such as `**bold**` or `# Heading`.
- **Preview:** the formatted document made from that text.

Example: Ada types the list of tasks for a move. After each line the next box to tick appears by itself. She selects "19 June", presses
Bold, and sees it at the right. Then she saves; the application answers, and the last line says "Saved".

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want an editor | Turn on the feature `editors`, hand over the text and store it when asked. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Every action is one step of undo. | `MDE-012` |
| What the user types while the application saves is never shown as saved. | `MDE-041` |
| A text that would stop the application is refused, and the old one stays. | `MDE-050`, `MDE-051` |
| Everything works with the keyboard. | `MDE-061` |
| The text appears in no error and no debug output. | `MDE-070` |
