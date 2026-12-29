# Build a graph from nodes and links

## In short

Users build a graph from given kinds of nodes: they add nodes, link their ports, move and arrange them, and take back
any step. Everything also works with buttons and with the keyboard.

## What changes

| Topic | Before | After |
|---|---|---|
| Graphs | Can be looked at | Can be built and changed |
| Links | Free | Only between ports that fit, with a reason if they do not |
| Mistakes | Not applicable | 200 steps can be taken back |

## What it looks like

![The steps that make a report](design/page.png)

![How a change is made](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| The application decides on each change | It can refuse one, and the view goes back. |
| The editor runs nothing | What the graph means is up to the application. |
| No fields in the nodes | Settings of a node belong into a panel of the application. |
| Limits | 500 nodes and 1,000 links. |

## Terms and idea explained

- **Port:** the place at the edge of a node where a link starts or ends. Inputs stand at the left, outputs at the
  right.
- **Kind:** what a node can be, with its ports, for example "Filter".
- **Read only:** the graph can be looked at but not changed.

Example: Uma builds a report. She adds a chart, draws a link from the filter to it, notices that it is the wrong
filter and takes the step back.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want an editor | Name the kinds with their ports, keep the history, answer each proposal and save the graph. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Every change can be taken back. | `NED-011`, `NED-015` |
| Nothing needs dragging. | `NED-022` |
| A refused change leaves nothing behind. | `NED-013`, `NED-026` |
| Ports that do not fit cannot be linked. | `NED-010` |

## The contract in prose

The application names the kinds of nodes with their inputs and outputs and says what each port carries. It keeps the
graph in a history and shows it in the editor.

The user adds nodes from a palette, moves them, draws links from port to port, copies and deletes. Each of these is
proposed to the application, which accepts or refuses it. Accepted changes are steps that can be undone and done
again.

For a selected node a panel shows its links and offers the same changes with buttons: moving in four directions,
copying, deleting, and linking by picking the other end from a list. One button arranges the whole graph along its
links. An overview map appears when a part is out of view.
