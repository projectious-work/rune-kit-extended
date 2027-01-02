# Change structured data in the tree

## In short

The tree of a JSON text could only be read; whoever wanted to change something had to do it in the text beside it. Now users change values,
names and types in the tree itself, add, remove and sort entries, and the text follows.

## What changes

| Topic | Before | After |
|---|---|---|
| Changing a value or name | Only in the text | In the row, by a double press, Enter or F2 |
| Changing the type | Only in the text | In the menu of the row |
| Adding, duplicating, removing | Only in the text | By a button, a key or the menu |
| Order | Only in the text | By dragging, or Alt and an arrow key |
| Undo | In the text | In both, for the same steps |

## What it looks like

![A value is changed in its row](design/edit.png)

![An entry is dragged](design/drag.png)

## What you decide

| Point | What it means |
|---|---|
| No question before removing | An entry goes at once; undo brings it back. |
| Equal names | A name that another entry of the same object has is refused. Equal names that the text already has stay. |
| Types | A list or object that holds something cannot become a text or number, so that nobody loses entries by one press. |
| Fingers | On a phone a finger scrolls. Entries are moved with the menu there, not by dragging. |
| Not included | Other formats such as YAML, checks against a schema, changing several rows at once. |

## Terms and idea explained

- **JSON:** a text format in which programs exchange data.
- **Object and list:** an object holds values with names, a list holds values in an order.
- **Path:** the names that lead to a value, such as `$.lines[0].price`.

## Promises

| Promise | Kept by |
|---|---|
| A change touches only its own place; the rest of the text stays letter by letter. | `JST-040` |
| No change leads to a broken text. | `JST-041`, `JST-048` |
| The last 100 changes can be undone. | `JST-056` |
| Nothing can be changed where the application did not ask for it. | `JST-060` |
| No number is rounded. | `JST-001` |
| Everything works with the keyboard. | `JST-020`, `JST-069` |

## The contract in prose

The application gives a text. The library reads it into a flat list of values, or says where it is no JSON and why. The tree
shows a row for each value: its name or its place in a list, and the value or how much it holds. A list or object opens and closes by a press
or an arrow key. The search looks into names and values and opens what hides a match. The value and its path go to the clipboard when the user asks for it.

If the application wants the data to be changed, it says so. Then Enter or a double press opens a field in the row. A text stands there without
quotes, and the library adds what JSON needs. True becomes false and back without a field. A text with several lines opens in a dialog. A wrong number or a name
that is taken stays in the field, and a line below the tree says why.

New entries come in at the end of the list or object in which the user is, or below the current row. Entries can be duplicated, removed and moved: one place
up or down, out of their list, or into the one above. With the mouse they are dragged, and a line or a frame shows where they will go. The menu of a row has all of this,
also for fingers and screen readers.

Each change is one replaced part of the text. New entries copy the line breaks and spaces of their neighbors, and everything else stays as it was. The application gets
each change and decides whether to take it. If a text field stands beside the tree, both can show the same and share one history, as in the gallery. While the text is broken, the tree shows the last
good state and says that it waits.
