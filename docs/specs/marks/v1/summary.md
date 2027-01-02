# Mark and comment everything

## In short

The user can set a numbered point on everything that an application shows, draw a line around it, underline it, highlight it or put a
frame there, and write comments about it. It works the same way in every view.

## What changes

| Topic | Before | After |
|---|---|---|
| Where comments are possible | In the editors and on the free canvas | On every view, and on pages that an application drew itself |
| How to mark | Words only | Point, circle, underline, highlight, frame, in six colors |
| After a change | Marks in a text moved along | Every mark stays with what it is on, or says that it is gone |
| Storing | Each application on its own | One format for all views |

## What it looks like

![Words are highlighted](design/highlight.png)

![Circles and a frame](design/circle.png)

## What you decide

| Point | What it means |
|---|---|
| A mark appears at once, without asking for a comment | Only a point puts the keyboard into the comment field. Marking five places stays five strokes. |
| A mark remembers the thing and not the place on the screen | It stays right after scrolling, sorting and zooming. A thing that is gone is called lost instead of marking something else. |
| Words are chosen whole | A finger cannot hit single letters. Half a word cannot be marked. |

## Terms and idea explained

- **Anchor:** what a mark is on, by its identity: a page, a cell, a node, a value, or an element with a key.
- **Part map:** what a view tells about its parts, such as which row an element shows.

Example: Jonas reads a quote of a supplier. They highlight the notice period, draw a line around two positions and write "too expensive".
The day after, the supplier has added a position above. The line is still around the same two.

## Status

| Step | State | Deviation |
|---|---|---|
| Model, format and layer with their tests | done | None |
| Pages of documents, pictures, texts, tables, charts | done | None |
| Graphs, drawings, maps, free canvas | done | None |
| The other views, by their elements and texts | done | None |
| Security test of the layer | not started | None |
| Trial on real phones | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Everything that shows can be marked. | `MRK-001`, `MRK-002` |
| A mark never moves to something else unnoticed. | `MRK-030`, `MRK-031` |
| Everything works with the keys. | `MRK-020` |
| The application decides what is stored. | `MRK-040` |

## The contract in prose

A layer goes around a view and finds its parts by itself. The user takes a tool and chooses something with the mouse, a finger or the
keys. The layer asks the application to store the mark and shows it when the application agrees. Each mark has a conversation beside the
view. A view that knows more about its parts tells it, so that a mark remembers the row and not only its key.
