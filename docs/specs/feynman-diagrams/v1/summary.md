# Feynman diagrams

## In short

Applications show what happens to particles as physicists draw it. They name the particles and what meets where; the
library finds the places, draws waves and coils, and puts the names where there is room.

## What changes

| Topic | Before | After |
|---|---|---|
| Feynman diagrams | Not possible | Thirteen kinds of lines, five kinds of vertices |
| Places | Not possible | Found by the library, or given by the application |
| Momenta | Not possible | Arrows beside the lines, with names |
| Names such as a neutrino with a bar | Not possible | Written as formulas |

## What it looks like

![Annihilation with its momenta](design/annihilation.png)

![A loop of quarks and a blob, dark](design/loop-dark.png)

## What you decide

| Point | What it means |
|---|---|
| Physics is not checked | A process that nature forbids is drawn like any other. |
| Time from left to right | Other directions are possible only with places from the application. |
| Limits | 200 points and 400 lines; more are refused. |

## Terms and idea explained

- **Vertex:** a point where particles meet
- **Loop:** particles that exist only for a moment, so that the lines close a ring
- **Momentum:** the push that a particle carries

Example: a teacher shows how a muon decays. The application names the muon, three particles that go out and two points;
the diagram stands there with its names.

## Status

| Step | State | Deviation |
|---|---|---|
| Diagrams with their tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Common processes are drawn without crossings. | `FEY-021` |
| The kind of a particle is never told by color alone. | `FEY-025` |
| Names keep clear of lines where there is room. | `FEY-027` |
| Every part can be read aloud. | `FEY-030` |

## The contract in prose

The application gives the points: where particles come in, where they go out and where they meet. Then it gives the lines
between them, each with its kind and, if wanted, a name and a momentum. The library puts what comes in at the left and what
goes out at the right, and arranges the rest between them.

If several lines join the same two points, they bend apart. An application that wants another picture gives a place to every
point and a bend to a line.

Each point and each line can be selected with the pointer or by keyboard and says what it is.
