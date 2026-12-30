# Drawings as in textbooks: automata and Petri nets

## In short

Users see automata and Petri nets drawn as in a good textbook, and can run them step by step. The same base serves
further kinds of drawings, such as mind maps, circuits and geometric figures.

## What changes

| Topic | Before | After |
|---|---|---|
| Automata and Petri nets | Only as a graph of boxes | With their usual signs: double rings, loops, tokens |
| Look | Each view chose its own lines | One pen with five widths, one arrow head and names that keep clear of lines |
| Trying out | Not available | The application reads a symbol or fires a transition, and the drawing shows where it stands |

## What it looks like

![An automaton reads a word](design/automaton.png)

![Two processes share a key](design/petri.png)

![From data to a drawing](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| The library arranges, or the application does | Give a column and a row to every state, or to none. |
| Only the application runs | A press selects a part. What Enter or a double press does is up to the application. |
| Limits | 500 states and 5,000 transitions; 500 places and transitions, and 5,000 arcs. More are refused. |

## Terms and idea explained

- **Automaton:** states and the ways between them that reading a symbol opens.
- **Petri net:** places hold tokens; a transition takes tokens from some places and gives them to others.
- **Pen:** what a kind of drawing uses to put lines, shapes and texts on the sheet, without knowing colors or fonts.

Example: a lesson shows an automaton for words that end in "ab". Mia reads a, then b, and sees the last state filled.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show automata or nets | Turn on the feature `drawings` and give the states and transitions. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| An arrow goes around the states that it does not belong to. | `DRW-031` |
| Everything can be reached with the keyboard and is read out. | `DRW-022`, `DRW-023` |
| Bad data are refused with a reason. | `DRW-030`, `DRW-040` |
| Lines and texts keep their weight in light, dark and every theme. | `DRW-020` |

## The contract in prose

The application gives the states and transitions, and the library arranges them from left to right or takes the places
of the application. All states have one size. Two arrows to and fro bend away from each other, several symbols between
the same states share one arrow, and a loop stands where there is room.

The application may let an automaton read a symbol or a net fire a transition, and shows the new picture. The view
keeps the zoom and the selection. It opens so that all of a small drawing shows, a little enlarged.
