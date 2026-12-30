# Users read algorithms as they stand in papers and textbooks

## In short

An application can show an algorithm in pseudocode: numbered lines, bold keywords, indented blocks and real formulas. Authors
write it in the notation that they know from LaTeX, or the application builds it from steps. One line can be marked, so that a
user walks through the algorithm step by step.

## What changes

| Topic | Before | After |
|---|---|---|
| Showing an algorithm | A picture, or plain code without formulas | One ready component |
| Language of the keywords | Fixed in the picture | English or German, as the application is |
| A mistake in the text | Nobody notices | The author reads what is wrong and on which line |
| Screen readers | Nothing to read | Every line with its number, its level and its formulas in words |

## What it looks like

![An algorithm with a marked line](design/algorithm-light.png)

![The same algorithm with German keywords](design/algorithm-dark-german.png)

![The same algorithm on a phone](design/algorithm-narrow.png)

## Options with pros and cons

### The notation of `algpseudocode` (recommended)

The library reads the notation that most papers with algorithms use, in its newer and its older form.

- For: Authors can paste what they already have.
- For: The same text still works in LaTeX.
- Against: Texts for the package `algorithm2e` have to be rewritten first.
- Effort: medium

### A notation of our own

A shorter notation without backslashes.

- For: Quicker to write.
- Against: Nobody knows it, and nothing that exists can be used.
- Effort: medium

## What you decide

| Point | What it means |
|---|---|
| `algorithm2e` is not read | About a quarter of the papers with algorithms use it. It can follow later without a change to the rest. |
| Limits | 500 lines and 32 KiB of text for one algorithm. A longer one is refused with a message. |

## Status

| Step | State | Deviation |
|---|---|---|
| Reader, component and their tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A mistake in a text is named with its line. | `ALG-012` |
| Nothing that the author wrote gets lost, also not a wrong formula. | `ALG-021`, `ALG-022` |
| The number of a line is the same for the eye and for the ear. | `ALG-003`, `ALG-040` |
| A foreign text cannot stop the window or hide a sign. | `ALG-011`, `ALG-013` |

## The contract in prose

An application that wants algorithms switches on the feature `algorithms`.

It gives the library a text, or a title and a list of steps. The library makes an algorithm of it, or says what is wrong and on
which line. In an algorithm every block has an end, so the view always knows how deep a line stands.

The view shows the title between two lines and the steps below it, each with its number. Lines for inputs, outputs and notes have
none. A line that is too long goes on below its own start. A remark stands at the right, or below its line where there is no room.

The application can leave out the numbers and the lines that only close a block. It can mark the line that runs. A formula with a
mistake stays as the author wrote it, and all other lines are shown as usual.

A screen reader reads the algorithm as a list. For each line it says the number, the level, the words, the formulas and the
remark. With the export switched on, an algorithm can be saved as a table or as a picture.
