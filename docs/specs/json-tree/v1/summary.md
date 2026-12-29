# Read structured data as a tree

## In short

Users open and close the parts of a JSON text, search it and copy a value or its path. Numbers show as they were written.

## What changes

| Topic | Before | After |
|---|---|---|
| Reading JSON | As plain text | A tree whose lists and objects open and close |
| Finding a value | Search in the text | A search that opens the way to each match |
| Broken text | Each application says something else | The line and column of the first fault |

## What it looks like

![An order as a tree](design/tree.png)

## What you decide

| Point | What it means |
|---|---|
| Read only | Nobody can change a value here. |
| Limits | A text above 16 MiB, 500,000 values or 256 levels is refused; the application can set others. |

## Terms explained

- **JSON:** a text format in which programs exchange data.
- **Path:** the names that lead to a value, such as `$.lines[0].price`.

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show JSON | Read the text once with `JsonDocument::parse` and keep the state. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No number is rounded. | `JST-001` |
| No text can bring the application down. | `JST-004`, `JST-022` |
| Everything works with the keyboard. | `JST-020` |

## The contract in prose

The application gives a text. The library reads it into a flat list of values, or says where it is no JSON and why. The tree
shows a row for each value: its name or its place in a list, and the value or how much it holds.

A list or object opens and closes by a press or an arrow key. The search looks into names and values and opens what hides a
match. The value and its path go to the clipboard when the user asks for it.
