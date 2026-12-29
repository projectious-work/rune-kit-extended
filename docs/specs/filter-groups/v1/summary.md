# Filters with “and” and “or” that say what they do

## In short

Users combine several conditions by “and” and “or”. Each condition shows how many rows it leaves, and the whole filter
stands below as a sentence.

## What changes

| Topic | Before | After |
|---|---|---|
| Several conditions | All have to be true | Also “at least one is true”, and both mixed |
| Effect | Only the result | The number of rows for each condition and a sentence |

## What it looks like

![Conditions with a group](design/conditions.png)

## What you decide

| Point | What it means |
|---|---|
| An unfinished condition does nothing | The table never becomes empty because of an entry that is not complete. |
| At most 100 conditions in 5 levels | More are refused. |
| Counts only for data in memory | A server that filters does not tell them. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that read data from a server | Pass the new condition of the query on to the server. |

## Promises

| Promise | Kept by |
|---|---|
| The user sees what each condition does. | `FLG-020` |
| A filter that was built elsewhere is never changed by looking at it. | `FLG-010` |

## The contract in prose

A condition has a column, a comparison and a value. Conditions stand in groups; in a group either all have to be true or
one is enough. A group can hold further groups.

Under each condition stands how many rows it would leave alone. Under all of them stand the number of shown rows and the
filter in words.
