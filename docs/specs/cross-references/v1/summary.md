# Theorems, figures and formulas get numbers that are always right

## In short

An author gives a theorem, a formula, a figure, a table or a section a short name and refers to it by that name. The library
counts, writes "Theorem 2" or "Equations (1) to (3)" and leads the reader there with one press. It works in documents, in the block
editor and on paper, in English and German.

## What changes

| Topic | Before | After |
|---|---|---|
| Numbers | Typed by hand and wrong after each insertion | Counted when the document is shown |
| Theorems and proofs | An ordinary quote | A head with word, number and title; a proof ends with a square |
| References | Plain words | Links that lead to their target |
| A reference to nothing | Nobody notices | Stays as written, and the application can say so |

## What it looks like

![A paper with numbers and references](design/paper-light.png)

![The same paper with numbers for its sections](design/paper-dark.png)

![The same paper on a phone](design/paper-narrow.png)

## Options with pros and cons

### Labels as in Pandoc, and the commands of LaTeX (recommended)

A name in braces such as `{#thm:pythagoras}`, and `@thm:pythagoras` to refer to it. `\cref` and `\eqref` work too.

- For: The text stays readable where nothing counts it.
- For: Texts from Pandoc, Quarto and LaTeX need few changes.
- Against: Authors have to choose the names.
- Effort: medium

### Buttons that insert a reference

The editor offers a list of targets, and the author never sees a name.

- For: Nothing to learn.
- Against: Works only in our own editor, not in files from elsewhere.
- Effort: large; it can follow on top of the first

## What you decide

| Point | What it means |
|---|---|
| Off at first | An application switches the numbers on for each document, because an `@` means a person elsewhere. |
| Only labelled formulas have a number | As in most journals. A formula without a name stays without one. |

## Status

| Step | State | Deviation |
|---|---|---|
| Counting, document view, block editor, print and their tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| No two headings have the same number. | `XRF-011` |
| What the author wrote is never changed. | `XRF-052`, `XRF-071` |
| A name that does not exist is not hidden. | `XRF-022` |
| A foreign text cannot stop the window. | `XRF-040` |

## The contract in prose

An application switches the numbers on and says how to count: with or without numbers for sections, anew in each section, and
each kind on its own or all together. Without this call nothing changes.

The author writes ordinary Markdown. A quote that begins with a word such as `[!theorem]` is a theorem. A name in braces at the end of
a heading, a theorem or a caption can be referred to. Formulas use the commands that authors know from LaTeX.

The library counts the parts in their order and replaces each reference by a word and a number. Several references together are sorted
and shortened. A press leads to the target. A name that does not exist stays in the text as it was written, and the application can
list such names for the author.

In the block editor the numbers show wherever nobody writes. The part that someone writes in shows the signs.
