# Write diagrams as text

## In short

Petri nets, mind maps, tables with their relations, processes, proofs and commutative diagrams get a text that they are drawn from.
Whoever changes the text sees the new drawing at once. The text helps while one writes, as it does for syntax diagrams and state
machines.

## What changes

| Topic | Before | After |
|---|---|---|
| Petri nets | Only to look at and play | One line for each place, transition and arc |
| Mind maps | Only to look at | An indented list, such as an outline from a note |
| Tables and relations | Only to look at | The text that Mermaid uses, with a few additions |
| Processes | Only to look at | One line for each step |
| Proofs, commutative diagrams | Only to look at | One line for each statement, object or arrow, with formulas from LaTeX |

## What it looks like

![A mind map grows while its outline is written](design/mind-map.png)

![A name is offered in a proof](design/proof.png)

![Tables and their relations](design/entities.png)

## What you decide

| Point | What it means |
|---|---|
| Text for every drawing | Decided on 2026-12-31. Dragging parts follows in a package of its own. |
| Known notations where there is one | Mermaid for tables, an outline for mind maps. The others have one line for each part. |

## Terms and idea explained

- **Mermaid:** a widely used way to write diagrams as text, for example in GitHub.
- **Petri net:** a drawing of places with tokens, and of transitions that move the tokens.
- **Commutative diagram:** objects and arrows in mathematics, where different ways lead to the same result.

Example: Jonas pastes the outline of a talk. Each line becomes a circle, and what stands deeper in hangs on the line above it. They add
the line "Questions", and a new circle grows.

## Status

| Step | State | Deviation |
|---|---|---|
| Six notations and their tests | done | None |
| Four pages in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| What is written can be read again. | `DGT-002` |
| A mistake is named with its place. | `DGT-001` |
| Nobody has to know a notation by heart. | `DGT-010`, `DGT-011` |
| A new line does not move what is drawn. | `DGT-021` |

## The contract in prose

The application owns the text and gives it to the library, which answers with a drawing, or with the place and the cause of the first
mistake. For a text and a caret the library says what can stand there, and for each kind it has a help with examples. The editor of
`edit-beside` shows all of this; the library only needs the function that translates its words.

A drawing that the application made in another way can be written as text, and that text gives the same drawing again. Only a few
drawings have no such text, for example one without any part.

Entities are written as Mermaid writes them, and a mind map as an indented list. The other kinds have one line for each part, with its
name first. Long texts and very many parts are refused.
