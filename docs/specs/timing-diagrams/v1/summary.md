# Timing diagrams and bit fields

## In short

Users read signals over time and the layout of registers and packets, drawn as in a good data sheet. Applications give the
data, or a text in the notation of WaveDrom.

## What changes

| Topic | Before | After |
|---|---|---|
| Signals over time | Not available | Clocks, levels and values below each other over one time axis |
| Times between edges | Not available | Measures below the signals and arrows from a cause to its effect |
| Registers and packets | A table at best | Rows of bits with their names, numbers, notes and values |

## What it looks like

![Reading a word from a memory](design/timing.png)

![A register, bit by bit](design/register.png)

![The head of a packet](design/packet.png)

![From data or a text to a drawing](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| Register or packet | Bit 0 stands at the right, or at the left. |
| The unit of time | Without one, the axis and the words count steps. |
| Limits | 500 rows, 10,000 levels and values, 5,000 steps; 300 fields. More are refused. |

## Terms and idea explained

- **Step:** the unit of the time axis, often one period of a clock.
- **Mark:** a name for an edge, so that measures and arrows can lead there.
- **WaveJSON:** the text format of the tool WaveDrom, in which many projects keep such diagrams.
- **Open field:** a part of a packet whose length varies, such as its data.

Example: a data sheet says that data are valid 40 nanoseconds after the address. Mia sees the measure between the two
edges and does not count lines.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show signals or registers | Turn on the feature `drawings` and give the data or the text. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The same time is at the same place in all signals. | `TMD-021` |
| Measures cover no values. | `TMD-030` |
| Every name of a field can be read. | `TMD-052` |
| A faulty text is refused with its place and stops nothing. | `TMD-041` |

## The contract in prose

The application gives signals piece by piece: high, low, a value, a clock. It names the edges that matter and joins them with
measures or arrows. The library places all of them on one time axis, wide enough for the values.

For bit fields it gives the fields with their numbers of bits, and may add notes, values and colors. The library divides them
into rows and finds a place for each name. Both kinds are also read from WaveJSON.
