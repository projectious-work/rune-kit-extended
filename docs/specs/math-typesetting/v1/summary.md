# Formulas as in a book

## In short

Applications can show mathematical formulas. They are written in the notation of TeX, as in LaTeX and on many web pages, and look as in a
book, also in the middle of a sentence.

## What changes

| Topic | Before | After |
|---|---|---|
| A formula in an application | Only as a picture made elsewhere | From its text, sharp at every size |
| A formula in a sentence | Not available | On the line of the text |
| People who use a screen reader | Heard nothing | Hear the formula in words, in English or German |

## What it looks like

![Known formulas](design/known.png)

![Within a text and from a field](design/text.png)

![On a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| Dollar signs | `$x$` is a formula, "$5 or $10" stays an amount. |
| Labels of charts | They show formulas only where the application turns that on. |
| Colors | A color that the author of a formula wrote stays the same in light and dark. |
| License texts | Applications with formulas pass on one more text with licenses; the library holds it. |

## Terms and idea explained

- **TeX:** the program for setting books that most mathematicians use; LaTeX builds on it. Its rules say where each sign stands.
- **KaTeX:** the same rules for web pages. The library uses RaTeX, which carries KaTeX over to Rust, and the original fonts of KaTeX.
- **Baseline:** the line that letters stand on.

Example: `\frac{1}{2}` becomes a fraction, and a voice says "fraction 1 over 2".

## Status

| Step | State | Deviation |
|---|---|---|
| Formulas and their tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Formulas look as TeX sets them. | `MTH-002`, `MTH-004` |
| Nothing is loaded from the network. | `MTH-005` |
| Foreign formulas cannot stop the window. | `MTH-010` to `MTH-013` |
| No text gets lost, also when a formula is wrong. | `MTH-021` |

## The contract in prose

An application that wants formulas switches on the feature `math`.

**Formula.** The application gives the text of a formula and says whether it stands in a line or on its own. It gets a formula that can be
drawn in every size, or the reason why the text is none, with the place of the mistake. Formulas may be at most 4,000 characters long and
cannot define commands.

**Text.** A text with formulas between dollar signs becomes one line or paragraph, with each formula at its place. What cannot be read stays
as it was written.

**Use.** A formula that is wider than the window scrolls. It can be saved as a picture or as a file for print. A voice reads it in words.
Nothing is stored or sent.
