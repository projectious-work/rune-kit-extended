# grid-data-providers: overview (feature, v1)

Non-normative. Requirements (`GDP-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users work with remote data that arrives in parts, without seeing outdated answers (`RKE-031`, `RKE-026`,
`RKE-061`; `RKA-020` to `RKA-022`, `RKA-066`).

## Already there (`data-grid@v1`, `grid-analysis@v1`)

`RowSource::is_loaded`, `DataGridState::provided`, the events `RowsNeeded` and `Cancelled`, `RequestId`,
`Applied` and refusal of late answers (`DGR-008`, `DGR-037`), no groups and no totals for a provider
(`GRA-011`), presets for loading, empty and failed data, selection by row identity, pending rows.

## Added here

- `RemoteRows` (`model.grid`): a ready-made `RowSource` that keeps a bounded number of blocks of a remote table.
- Declared capabilities, so that controls the server cannot serve are not offered.
- A list of blocks that could not be loaded, each with a retry (`LoadFailures`).

## One chain of requests

The grid keeps its one request for the rows in view. The host hands that need to `RemoteRows::need`, which answers
with the blocks still to fetch. It asks for nothing twice. A block request has a `RequestId` of the same type and is
current while it is open; an answer to any other identity is stale. After each answer the host calls
`DataGridState::reload`, which closes the grid's request, so that rows still missing are asked for again. The
library makes no network request and starts no thread or timer.

A short example of a host:

    DataGridEvent::RowsNeeded { first, count, .. } => start(s.remote.need(first, count)),
    DataGridEvent::ConfigChanged(config) => { stop(s.remote.arrange(&config)); s.grid.reload(&s.remote) }
    // when an answer arrives
    s.remote.answer(id, block); s.grid.reload(&s.remote)

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| P1 | Should the server group rows? The grid would have to draw group lines that it does not compute (`GRA-011`). | Not in v1; no grouping for a provider |
| P2 | Facet lists of values from a server? | Not in v1; a filter of the host can set `ViewConfig::filters` |
| P3 | `reload` plans up to the row limit after each answer (default 100,000, at most 1,000,000 rows). | Keep; make the provider plan lazy if a measurement asks for it |
| P4 | A refused block of the wrong size carries the code `invalid_block`, which the catalog describes for embedded blocks. | Widen that meaning with the next architecture version |
| P5 | Ctrl or Cmd with A selects the loaded rows only. | Keep: the grid knows no other identities |
| P6 | A row that the server deleted stays selected. | The host clears it; it alone knows |
