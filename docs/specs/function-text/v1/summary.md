# Write the functions of a chart as text

## In short

Beside a chart of functions stands a text with one function on each line. The chart follows while one writes. The text helps: it offers
what can stand at the caret, explains the notation with six examples, and says in words what is wrong.

## What changes

| Topic | Before | After |
|---|---|---|
| Functions in a chart | One formula in a field, all others fixed in the program | As many as 20 lines of text, each with a name |
| Curves such as a circle | Only in the program | `Circle = cos(t), sin(t)` |
| Mistakes | "Cannot be read" | The place is marked and the cause is said |

## What it looks like

![Functions while they are written](design/functions.png)

## What you decide

| Point | What it means |
|---|---|
| Text for every drawing that has a source | Decided on 2026-12-31 for the whole gallery; this is the notation for functions. |
| `for` and `fill` stay English | A text means the same in each language; the help is translated. |

## Terms and idea explained

- **Notation:** the way in which something is written as text.
- **Curve by a parameter:** a line whose two coordinates both follow a third number `t`, such as a circle.

Example: Mia writes `Area = cos(x); fill 0 to pi / 2`. The chart draws the cosine and colors the area below its first quarter.

## Status

| Step | State | Deviation |
|---|---|---|
| Reader, aid and words with their tests | done | None |
| Five charts on the gallery page Curves and functions | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Nobody has to know the notation by heart. | `FNT-020`, `FNT-022` |
| A mistake says where it is and why. | `FNT-010` |
| A text from a stranger can do no harm. | `FNT-011`, `FNT-030` |

## The contract in prose

The application gives the library a text and gets either the series for a chart or one mistake with its place. For a text and a caret it
gets the options that fit, and for the help the forms of the notation. All words pass through a function of the application, so that they
appear in the language of the user. The application decides whether the chart keeps the last good state.
