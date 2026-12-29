# Diagrams and graphs to zoom, move and walk through

## In short

Applications can show diagrams that are written as text, and graphs of nodes and links from their own data. Users zoom, move and
fit both, and walk along the links of a graph by keyboard. The text of a diagram may come from anyone, so it is treated with
care.

## What changes

| Topic | Before | After |
|---|---|---|
| Diagrams written as text | Drawn at a fixed size | Drawn with zoom, move and fit |
| Text that cannot be drawn | An error of the renderer | A plain message and the text itself |
| Graphs of an application's data | Rune's editor for node graphs, in English | A view for reading, in the application's language |
| Following links by keyboard | Not available | Arrow keys walk from node to link to node |

## What it looks like

![Flowchart from text](design/diagram.png)

![Graph of nodes and links](design/graph.png)

![Text that cannot be drawn](design/diagram-as-text.png)

## What you decide

| Point | What it means |
|---|---|
| Own graph view instead of Rune's editor | More code of our own, but the texts can be translated and nothing can be changed by accident. |
| No automatic placing | The application says where each node stands. |
| The mouse wheel | It zooms in a graph and moves a diagram, until Rune allows the same for both. |
| Zoom is not reported | The application can ask for the scale but is not told when it changes. The network of tasks does tell it. |
| Browser applications | They must offer the file of Rune's diagram renderer at an address they choose, as for diagrams in documents. |
| Skipped lines are not reported | Rune leaves out lines it does not understand and does not say which. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that list every text of the library | Add the new texts, or use the default for the rest. Going back means removing them. |
| Browser applications that show diagrams | Offer the file of the renderer at an address and set it, unless they already do so for documents. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| What cannot be drawn is still readable. | `DGM-012` |
| Text that is too long or too much work is refused before it is read, and the old picture stays. | `DGM-011` |
| Each link of a graph can be followed by keyboard. | `DGM-023` |
| Large graphs build only what is near the visible part. | `DGM-026` |

## The contract in prose

Both views share the same handling. Buttons zoom in and out, fit the picture and show it at its real size, and the scale is
shown. Keys do the same, a drag moves the picture, and a double click fits it. New data of the same size keep the view as it is;
otherwise it is fitted again.

**Diagrams.** The application gives a text in the notation Mermaid. Rune draws it in the colors of the application. A text that
is too long is refused before anything reads it, and so is a line whose layout costs far more than its length. If Rune cannot draw it, the view says why and shows the text unchanged. A title,
a description and the text itself stand ready for screen readers. Links and commands in the text are never followed.

**Graphs.** The application gives nodes with positions, and links between them. Repeated names, links to unknown nodes and
impossible positions are refused, and the old picture stays. A press on a node or on the middle of a link selects it. By keyboard,
Right goes from a node to an outgoing link and on to its target, Left goes back, and Up and Down change between neighbours. A
list below names the selected node with everything it is linked to. A node with an error differs by a sign and its name, not only
by color.

In a large graph only what is near the visible part is built, at most 1,000 nodes and 2,000 links, and the view says when it left
some out. The views change no data and store nothing. In a browser, Rune loads its renderer from the address that the application
sets; the library opens no other connection.
