# Charts for distributions, shares and many courses

## In short

Violins, ridgelines and swarms show how values spread, a Marimekko chart shows shares in two directions, and horizon
bands show many long courses in little height. The index chart of the same roadmap item has its own specification.

## What changes

| Topic | Before | After |
|---|---|---|
| Distributions | Histogram and box plot | Also violins, ridgelines and swarms |
| Shares in two directions | Not available | Marimekko chart |
| Many long courses | One chart for each | Horizon bands |

## What it looks like

![Violins](design/violins.png)

![Ridgelines](design/ridgelines.png)

![Swarm](design/swarm.png)

![Marimekko](design/marimekko.png)

![Horizon](design/horizon.png)

## What you decide

| Point | What it means |
|---|---|
| Smooth curves | They are an estimate. The single values are one key away. |
| Negative values in a Marimekko chart | They take no room and are listed. |

## Terms and idea explained

- **Violin:** a shape that is wide where many values lie
- **Ridgeline:** the same as hills, one below the other
- **Swarm:** every value as a point of its own
- **Marimekko chart:** bars whose width counts too
- **Horizon chart:** a course that is cut into bands and laid on top of itself to save height

Example: line B needs either about 47 or about 58 seconds for a piece. A box plot shows one box from 47 to 57; the
violin shows two bulges.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want these charts | Switch on the Cargo feature `charts-special` |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Equal areas mean equal shares. | `DIC-002`, `DIC-010` |
| Every point of a swarm stands at its true value. | `DIC-005` |
| Left-out values are counted. | `DIC-006`, `DIC-011` |

## The contract in prose

**Distributions.** The application gives groups of values. Violins, ridgelines and a swarm show the same groups, and a
switch changes between them. The median always stands out.

**Shares in two directions.** The width of a column is its share of everything, the height of a part its share of the
column.

**Many courses.** Each row is cut into bands from its base. Darker means further away; blue is above and red below.

All of them have a readout, a table and keys, and work on a phone. At most 100,000 values of a distribution are
accepted.
