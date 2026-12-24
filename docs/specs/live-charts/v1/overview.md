# live-charts: overview (feature, v1)

Non-normative. F-16: users can follow data as it arrives, or keep their view while it does (`RKE-035`, `RKE-036`,
journey J1 of the product).

## What is there already

- `PlotState` can follow the latest data (`PLE-021` to `PLE-023`, option `follow_latest`): the x window moves with the
  end, and following ends when the user pans, zooms or steps outside the window.
- `ChartState::set_spec` keeps viewport, hidden series, selection and current item (`CHT-005`).
- The financial chart moves with the end while the last period is in view (`FIN-025`).
- Lines and areas are reduced to the pixels of the plot (`RKA-032`).

## What this feature adds

- Appending to a series without giving the whole chart again, at a cost that does not grow with the series, with a
  history limit that the host sets.
- Rules for corrections and late samples.
- A control "Follow" / "Paused, N new", with a key.
- A y window that stays put while following.
- Readout and current item that stay on their sample; no announcement for each sample.

The flag of following is the one of the plot engine; no second mechanism is made. The library starts no timer or thread
and reads no clock: the host appends.

## Not in v1

Appending on an axis of categories; live statistical charts and sparklines (give them a new description); a cost of the
financial chart below linear in the periods held; thinning old data instead of dropping it.

## Open questions

L6 and L7 came up while implementing.

| # | Question | Recommendation (taken in v1) |
|---|---|---|
| L1 | Should a paused view move when its data leave the history? | No (`RKE-036`); the view shows the empty place |
| L2 | Should panning back to the end resume following? | No for charts, as `PLE-023`; the financial chart keeps `FIN-025` |
| L3 | Is linear cost acceptable for the financial chart? | Yes for 10,000 periods; measure `candles-live`, then decide |
| L4 | Should the table scroll to keep its rows when old ones are dropped? | Later; needs a transaction from the host |
| L5 | Should a history limit be a span of x instead of a count? | A count bounds memory; add a span if asked |
| L6 | With a history limit, grouped marks of a financial chart are counted from the oldest period held (`FIN-005`), so they regroup as old ones go; averages start again there. Keep it? | Yes in v1; group by time if it disturbs |
| L7 | Should `core-charts` name the new type of `Series.samples` and the event `FollowChanged`? | Yes, at its next version; both are listed in `interfaces.toml` here |
