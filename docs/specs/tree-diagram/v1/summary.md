# Open and close a hierarchy

## In short

Users see a hierarchy as cards joined by lines and open or close any part. It suits organization charts, folders and
parts lists.

## What changes

| Topic | Before | After |
|---|---|---|
| A hierarchy | A tree in a side column | Also a drawing in two directions |
| Large hierarchies | All at once | Parts are closed until somebody opens them |
| Content of a card | Not available | Name and second line, or whatever the application draws |

## What it looks like

![The people of a company](design/page.png)

![How a part is opened](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| Cards have one size | The application chooses it; longer texts are cut off. |
| Nothing is moved by dragging | Changing who stands below whom is not a part of this version. |
| Limit | 10,000 entries; more are refused. |

## Terms and idea explained

- **Entry:** one card of the hierarchy, for example a person.
- **Closed:** the entries below are hidden; a sign shows how many there are.

Example: Ben opens the card of Hana, sees the three people below, closes it again and stands where he was before.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show a hierarchy | Give each entry with the one above it, and decide what opening an entry with Enter does. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The card that somebody opens does not jump away. | `TRD-020` |
| No card covers another one. | `TRD-010` |
| Everything works with the keyboard. | `TRD-021` |
| A hierarchy with a cycle is refused with a reason. | `TRD-012` |

## The contract in prose

The application hands over entries, each with a name, if wanted a second line, and the entry above it. Several entries
may stand at the top. The drawing goes down or to the right.

A press selects an entry, a double press or Enter opens it in the application, and Space or the sign at the edge shows
or hides what is below. The card stays in place while the others move. One button each opens and closes everything.

The application may draw the cards itself; the library still names them for screen readers.
