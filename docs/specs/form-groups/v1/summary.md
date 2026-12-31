# Fields that repeat: lines of an invoice, contacts, addresses

## In short

A form can now have a group of fields that the user repeats, such as the lines of an invoice. Rows can be added,
removed and moved.

## What changes

| Topic | Before | After |
|---|---|---|
| Repeated fields | Each application built its own table of fields | One group in the form, with rows |
| Rules | For single fields | Also within a row, and over all rows, such as a sum |

## What it looks like

![Lines of an invoice](design/rows.png)

![The same on a phone](design/rows-phone.png)

## What you decide

| Point | What it means |
|---|---|
| Most rows | A group has at most 500 rows; an application can set less. |
| Removing | A row is removed at once, without a question. |
| No groups in groups | A row has fields, not further groups. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that handle every event or every kind of value of a form themselves | Add the three new events, or it no longer compiles. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A late answer never lands in the wrong row. | `FGR-002`, `FGR-005` |
| An error leads to its field, whatever row it stands in. | `FGR-023` |
| Everything works by keyboard and on a phone. | `FGR-020`, `FGR-024` |

## The contract in prose

A group stands among the fields of a form. It has a name, a word for one row, its fields, and a least and a most
number of rows. It starts with the least number, or with the rows that the application gives.

Each row gets a number that never comes back, so that a check that runs for a removed row cannot reach another one.
What the user typed stays with its row when rows are moved.

Rules of a field can refer to the other fields of its row and to the fields of the form. A rule of the form can read
all rows, for example to compare their sum with an amount.

The fields of a row stand beside each other where there is room and below each other on a phone. After a row was moved
or removed, the keyboard stays where the user continues, and a screen reader says what happened.
