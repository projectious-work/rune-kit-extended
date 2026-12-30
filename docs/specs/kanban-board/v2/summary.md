# A board with cards that users move between columns

## In short

Applications can show work as cards in columns, for example "To do", "Doing" and "Done". Users move a card by dragging it,
with keys or with buttons. A board can also be split into rows, such as one per team. The board never changes the data itself: it proposes each move, and the application accepts or
refuses it.

## What changes

| Topic | Before | After |
|---|---|---|
| Rows across the columns | Not available | One for each team, person or kind of work |
| Moving a card to another team | Not available | By dragging, by keys and by buttons, together with the column |
| Dragging a card | Only a line showed the place; the card stayed | The card floats at the pointer, its target column lights up and makes room |
| Columns that take no cards | Refused by the application after the move | Marked with a lock; they say so while dragging and take nothing |
| Rows that are not of interest | Not available | They can be folded; their number of cards stays visible |

## What it looks like

![Board with three columns](design/board.png)

![A dragged card](design/drag.png)

![Over a closed column](design/closed.png)

![Board with lanes](design/lanes.png)

![Board after a refused move](design/board-refused.png)

## What you decide

| Point | What it means |
|---|---|
| Limits only inform | A column can go over its limit. Whoever wants to prevent that refuses the move in the application. |
| No editing on the board | Cards are not created, changed or deleted there. The application opens its own form. |
| Limits count the whole column | A limit applies to all rows of a column together, not to each row. |
| Each card is in one row | A card without a row is refused; an application makes a row such as "Unassigned". |
| Rows cannot be moved by the user | Their order comes from the application. |
| One card at a time | Several cards cannot be moved together. |
| Applications that build a place themselves must name the row | One more value per place, empty on a board without rows, or they no longer compile. |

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
| Applications that answer moves | Store the row of a card together with its column, if they use rows. |
| Applications that list every event of the board | Add the event for folding a row, or they no longer compile. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Every move is reported once, and no card moves without the application. | `KAN-024`, `KAN-030` |
| Everything works without a mouse. | `KAN-022`, `KAN-041` |
| Thousands of cards do not slow the board down. | `KAN-013` |
| A board without rows needs no change in the application. | `KAN-050` |
| No card gets into a closed column by the board. | `KAN-062` |
| If the data change during a move, nothing is moved by mistake. | `KAN-032` |

## The contract in prose

The application gives the board its columns and cards. A column has a title and, if wanted, a limit; a card has a title and
may name a person, labels and a due date. The order of the cards is the order in which the application lists them.
Contradictory data, such as a card in an unknown column, are refused.

Each column shows how many cards it holds. With a limit it shows both numbers and says in words when the limit is reached or
exceeded. Only the cards in view are drawn. If the application gives rows, each row goes through all columns and has a heading with its name
and its number of cards. The heading folds the row and stays visible when the board scrolls sideways. A narrow board scrolls sideways and brings the selected card into view.

One card can be selected, by a click or by keys. Moving is off until the application allows it, and it can lock single cards.
While a pointer moves a card, the card floats with it, the target column is highlighted and the cards below make room. The application can close columns: they
show a lock, take no card from elsewhere and say why, but their own cards can leave.
A move with keys shows a mark where the card would land; it announces every step and goes past closed columns. Dropping the card at another
place reports one proposal that names the card, its old place and its new place. A place is a column, a row if there are any, and "before this card" or "at the
end", never a number, because numbers change when others add cards. Dropping it at the same place, or pressing Escape, reports
nothing.

Until the application answers, the card stays where it was and says where it is meant to go. If the move is refused, the
reason stays visible until it is dismissed or the next move starts. If the card, its target column or the neighbour at the
target disappears while the card is held, the move ends with a message and nothing is reported.

Locks are a help for the user and no protection: the application checks every proposal itself. Nothing is stored.
