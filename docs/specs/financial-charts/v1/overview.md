# financial-charts: overview (feature, v1)

Non-normative. Requirements (`FIN-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read candlesticks or OHLC bars with volume and moving averages in two linked panes (`RKE-033` to `RKE-037`).

## Scope

`model.chart` describes the periods and overlays, computes the averages, reduces many periods to the drawn marks and
gives the summary. `view.charts` draws a price pane and a volume pane that share one time axis. Both need the Cargo
feature `charts-financial`. The engine gets three modifiers of a candle layer: hollow rising bodies, OHLC bars and a
given period width.

Not in scope: further indicators and panes, drawing tools, live ticks, currencies, a logarithmic price axis, range
selection, linking with other charts, export. The chart gives no advice and no signal to buy or sell.

## Design notes

- **One slot for each period.** Days without trading take no room, as is usual for prices. The host can keep true time.
- **The value axes fit what is visible.** A price far in the past must not flatten today's candles. So the user moves
  along time only.
- **Direction by shape and color:** rising bodies are hollow, falling ones filled; OHLC bars show it by their ticks.
- **Many periods become fewer candles**, each with the first opening, the highest high, the lowest low and the last
  close of its periods, so that no extreme is lost.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| F1 | Should an invalid candle be left out instead of refusing the data? | No; refuse and name its position |
| F2 | More panes for other series (indicators, a second instrument)? | Later, with a spec of their own |
| F3 | Times in the exchange's time zone instead of UTC? | UTC in v1; the host can format x values |
| F4 | Should the view follow newly appended periods? | Yes while the last period is visible |
| F5 | A logarithmic price axis? | Later |
