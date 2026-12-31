# Choose a customer or an article from a list with columns

## In short

A new field opens a list with several columns and a search over all of them. It suits customers, articles and other
records that a name alone does not tell apart.

## What changes

| Topic | Before | After |
|---|---|---|
| Choosing a record | A list with names only | Columns such as name, city and number |
| Search | By the start of the name | Several words, each in any column |

## What it looks like

![Choosing a customer](design/records.png)

![The same on a phone](design/records-phone.png)

## What you decide

| Point | What it means |
|---|---|
| Search by the application | For very large data the application can search itself, for example on its server. |
| One record | The field chooses one record, not several. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Typing "oak graz" finds the Oak in Graz. | `RPK-001` |
| A list of 100,000 records opens at once. | `RPK-005` |
| Everything works by keyboard and on a phone. | `RPK-020`, `RPK-023` |

## The contract in prose

The field shows the chosen record. Enter or a press opens a list below it with a search field. Every word of the
search must stand in some column. A record with a value that is exactly the search, such as its number, comes first.

Arrow keys move, Enter chooses, Escape closes without a change. If the field is not required, the choice can be taken
back. A record can be shown and yet not be offered for choice.

On a phone, columns stand below each other where they have no room beside each other. The application learns only
which record was chosen.
