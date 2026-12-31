# Stars, account numbers, one-time codes and signatures

## In short

Four inputs for special tasks: a rating with stars, a text of a fixed form such as an account number, a one-time code
with a box for each digit, and a signature.

## What changes

| Topic | Before | After |
|---|---|---|
| Rating | Not available | Stars to choose, and an average to show |
| Account and card numbers | A plain text field | Spaces and dashes come by themselves, also in a pasted text |
| One-time code | A plain text field | A box for each digit; a phone offers the code of the message |
| Signature | Not available | Drawn on the screen, or typed as a name |

## What it looks like

![Account and one-time code](design/codes.png)

![Signature](design/signature.png)

![Rating](design/rating.png)

## What you decide

| Point | What it means |
|---|---|
| What a signature is | A picture of a line. It proves nothing by itself; what counts legally is up to the application. |
| Signing by name | Offered to everyone, because not everyone can draw. |
| No check of numbers | The field knows the form of an account number, not whether it exists. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Each input works without a mouse, the signature included. | `SPI-001`, `SPI-005`, `SPI-007` |
| A code or a signature never stands in a log of the library. | `SPI-040` |
| Pasting works everywhere. | `SPI-004`, `SPI-005` |

## The contract in prose

**Rating.** Two to ten stars, of which the user chooses a number by press, arrow keys, Home and End. The choice can be
taken back if the field is not required. A second component shows an average with one decimal place and the number of
opinions.

**Text of a fixed form.** The application describes the form with signs: 9 for a digit, A for a letter, * for both.
Everything else in the form is written by the field itself. Characters that do not fit are left out. If the text is
not complete when the user leaves the field, the field says so.

**One-time code.** Three to ten signs, each in its box. It is one text field, so that pasting, screen readers and the
suggestions of a phone work. After the last sign the application learns the code at once.

**Signature.** The user draws one or more lines, takes the last one back or starts again. The button below switches to
a field for the name. The application gets the lines, also as a path for a picture, in shares of the width, so that
they fit any size.

An application switches these inputs on with the feature `special-inputs`.
