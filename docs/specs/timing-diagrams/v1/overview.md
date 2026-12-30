# timing-diagrams: overview (feature, v1)

Non-normative. Requirements (`TMD-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read signals over time and the layout of registers and packets (F-145), as in a good data sheet.

## Scope and non-goals

1. **Signals** (`model.drawing`): `TimingDiagram` with levels, values, clocks, measures and causes.
2. **Bit fields** (`model.drawing`): `BitFields` for registers and for heads of protocols.
3. **WaveJSON:** both are read from the notation of WaveDrom.

**Non-goals:** recordings of logic analyzers with millions of edges, editing by dragging, writing WaveJSON, TikZ code
as input, circuits in the notation of WaveDrom.

## Success criteria

- A drawing of WaveDrom shows the same signals here without a change of its text.
- A reader finds the time between two edges without counting lines.

## Assumptions and dependencies

- Zoom, selection, keys, export and words come from `DrawingView` (`drawings@v1`).

## Decisions and alternatives

- **Patterns from the manuals of tikz-timing and bytefield** and from data sheets: levels, slopes, gray for
  unknown, a scale of bits, broken sides. Only the patterns were taken, no code and no picture.
- **Measures below the signals, not across them:** WaveDrom draws them over the signals, where they cover values.
- **An own reader for WaveJSON:** the files are no strict JSON. The crate `wavedrom` embeds the font Helvetica and draws
  its own picture, so it fits neither the licenses nor the pen.
- **No turned letters:** a short name stands letter by letter, as in the documents of the Internet's protocols; a longer one
  stands below its row at a line.
- **Two constructors instead of options:** `register` counts from the right and `packet` from the left.

## Risks

| Risk | Level | Response |
|---|---|---|
| Many arrows between the same signals cross | low | An arrow takes the shape that crosses the fewest values; measures have strips of their own |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `drawings`, which is off by default. An application that does not ask for it
sees no change. It is taken back by a release without it; no stored data depend on it.
