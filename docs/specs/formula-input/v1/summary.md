# Write formulas without knowing TeX by heart

## In short

Users type a formula in TeX and see it drawn while they type. Buttons put in what is hard to remember: fractions, roots, sums,
matrices, Greek letters. A mistake is marked where it stands. The Markdown and the block editor get a button that opens the same input.

## What changes

| Topic | Before | After |
|---|---|---|
| Formulas | Can be shown | Can be written, too |
| TeX commands | Had to be known | About 90 of them come from buttons |
| A mistake | Seen only as raw text in the document | Marked in the text and explained while typing |
| Editors | Dollar signs typed by hand | A button writes, finds and changes a formula |

## What it looks like

![Writing a formula](design/input.png)

![A mistake](design/mistake.png)

![In the Markdown editor](design/markdown.png)

## What you decide

| Point | What it means |
|---|---|
| The text in TeX is edited, not the drawn formula | What is stored is what the user typed, and it works in other programs. |
| The preview keeps the last good formula | While someone types a command, the picture does not vanish; it turns grey. |
| Up to 4,000 bytes | More than any formula that one can read. Longer texts are refused. |

## Terms and idea explained

- **TeX:** the usual way to write formulas as text, such as `\frac{a}{b}` for a fraction.
- **Empty group:** a place that still waits for something, such as the denominator of a new fraction. The preview shows a box there.

Example: Ada selects `x` and presses the button for a fraction. The text becomes `\frac{x}{}`, and the caret stands in the denominator.
She types `2`, presses Enter, and the sentence in her document holds the drawn fraction.

## Status

| Step | State | Deviation |
|---|---|---|
| Input and its tests | done | None |
| Button in both editors | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Nothing jumps while someone types. | `FOI-011` |
| Each button is one step of undo. | `FOI-020` |
| No button breaks a command or cuts a group in half. | `FOI-021` |
| Everything works with the keyboard, and nobody is caught in the field. | `FOI-023`, `FOI-040` |
| The formula appears in no error and no debug output. | `FOI-060` |

## The contract in prose

The host owns the draft: the text, the formula that was read from it, and the mistake if there is one. With each key the input reads the
text again and reports a change. The preview shows the formula, with a box in each group that is still empty. If the text cannot be read,
the last good formula stays in grey, the place of the mistake is marked in the text, and one line says what is wrong.

The toolbar shows one of four groups of signs. A button puts its sign at the caret, or around what is selected; the caret goes to the
first empty group, and Tab to the next one. When no group is empty, Tab leaves the field as everywhere. A caret within a command moves
behind it, and a selection that would cut a group in half is left alone.

In the editors the button opens the input in a box. If the caret stands in a formula, the box opens that one; selected words become the
start of a new one. The user chooses whether the formula stands in the line or on its own, and the editor writes it so that the reader of
documents finds it again. In code the button is off, because a dollar sign is a dollar sign there. Escape leaves the document as it was.
