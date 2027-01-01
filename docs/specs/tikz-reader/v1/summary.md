# Draw from the code of TikZ

## In short

Papers, lecture notes and books about LaTeX often have their drawings as code of TikZ. The library can now read the usual part of that
code and draw it, without a TeX program and also on a phone.

## What changes

| Topic | Before | After |
|---|---|---|
| A drawing from a paper | It is made again by hand, in a notation of the library | Its code is pasted |
| What the code can say | Nothing | Nodes, lines, curves, styles, loops, and the usual parts of six libraries |
| What is not known | Nothing | It is named with its place, and the rest is drawn |

## What it looks like

![A chart from its code](design/flowchart.png)

![Something is left out](design/left-out.png)

![On a phone](design/phone.png)

## Options with pros and cons

### A small reader of our own (recommended)

The library reads the usual part of the code itself. A real TeX can be added later beside it.

- For: it works at once, also on a phone and in the browser, in the colors of the theme.
- Against: it reads only the usual part.
- Size: small, no foreign program.

### A whole TeX program

The application carries TeX with it and shows the picture that TeX makes.

- For: it reads all of TikZ.
- Against: seconds for each picture, hard to bring to a phone; colors and letters do not fit the application.
- Size: many megabytes.

### Pictures made elsewhere

The author makes the pictures with TeX, and the application shows them.

- For: they look exactly as in print.
- Against: they cannot be changed or read aloud, and need a second program or a service.
- Size: one file for each picture.

## What you decide

| Point | What it means |
|---|---|
| Start small | Decided on 2027-01-01: no TeX program, and only what runs well on a phone. |

## Terms and idea explained

- **TeX and LaTeX:** programs that set books and papers from a text with commands.
- **TikZ:** the usual way to write drawings in such a text.
- **Library of TikZ:** an addition with more words, for example for automata or for the tips of arrows.

Example: Mira finds a flowchart in the source of a paper. They paste it into the field, and the chart stands beside it in the colors of
the application. One box has a shadow in the paper. The library does not know it, says so, and draws the box without it.

## Status

| Step | State | Deviation |
|---|---|---|
| The reader and its tests | done | None |
| A page in the gallery with five pictures | done | None |
| Check against the examples of the TikZ manual | done | Many use libraries that are left out here |
| Comparison of about 160 pictures with a real TeX | done | What differs is listed |
| Trial on a real phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Nothing is left out in silence. | `TKZ-003` |
| No code stops the application or makes it wait. | `TKZ-005`, `TKZ-006` |
| The code cannot read a file or open a connection. | `TKZ-007` |
| It works at the width of a phone. | `TKZ-042` |

## The contract in prose

The application hands over a text: one picture, a whole document, or only the paths. The library reads it, and answers with a drawing
and a list of what it left out, each with its place in the text. IF the text cannot be read at all, because a bracket stays open or
because it asks for too much, the answer is the place and the cause.

The drawing looks like the others of the library. Colors become those of the theme, and the widths of lines become its steps, so that it
fits a light and a dark window. It is therefore not a copy of what TeX prints.
