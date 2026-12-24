# live-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `LIV-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them. A chart is *live* after the host called `go_live` or appended to it; a financial chart after the
host called `set_history` or `update`.

## Data

- **LIV-001** The host SHALL be able to append samples to several series in one call. One call SHALL rebuild the scene
  at most once, whatever the number of samples.
- **LIV-002** A sample whose x the series holds SHALL replace the last sample with that x. A sample with another x
  SHALL be inserted in the order of x. Samples of one call SHALL apply in their order.
- **LIV-003** A missing y SHALL be a gap (`RKE-034`). If an x or a present y is not finite, or a series is unknown,
  then the call SHALL return the error of `errors` and change nothing.
- **LIV-004** While a history limit is set, each series SHALL keep at most that many samples, those with the largest x.
  A late sample older than all that are kept SHALL be dropped.
- **LIV-005** A chart on an axis of categories, or with a series whose x decreases, SHALL NOT become live.
- **LIV-006** The work of one call SHALL depend on the number of new samples, the visible samples and the lateness of
  late ones, not on the length of the series, apart from one look at each block of 256 samples. `live_work` SHALL count
  the samples and blocks read and written for the data and the windows, not for the summary.
- **LIV-007** Values at a place, summary and table SHALL be those of the data as they are (`CHT-008`, `CHT-010`,
  `CHT-011`). The table SHALL be kept up to date only while it is shown or after it was read.
- **LIV-008** The library SHALL start no timer or thread and SHALL read no clock (`RKA-019`, `RKA-036`).

## Following

- **LIV-010** A chart that becomes live SHALL follow. But if the first append makes it live and the user, or the host
  through `plot_mut`, has changed its viewport, then it SHALL become live paused and keep the viewport. While it
  follows, the x window SHALL end where the shown data end: this end includes the half bars, the room beside points and
  the reference marks along x, so that a mark in the future moves it. It SHALL show all data, or the last `span` that
  the host set, or the width that the user had when following began again. A time axis never shows less than one
  minute, which limits `span`.
- **LIV-011** While a chart is paused, appending SHALL NOT change its viewport (`RKE-036`), except as `LIV-016` says.
  Data SHALL still be taken.
- **LIV-012** A change by panning, zooming or stepping that ends the window before the last shown sample SHALL pause
  (`PLE-023`). Selecting, hovering and stepping within the window SHALL NOT.
- **LIV-013** A live chart SHALL show a toggle "Follow", or "Paused" with the number of new samples as "Paused, N new".
  The toggle and the key `F` SHALL switch between both. N SHALL be the largest number of samples added to one series
  since the pause, without replacements.
- **LIV-014** "Show all" SHALL show all data and follow, also where all data were in view already.
- **LIV-016** If the history limit drops the data at the start of a paused window, or all data that it shows, then
  the window SHALL keep its width and begin where the data begin, as far as there are data. It SHALL stay paused.
- **LIV-017** When a change of the window by the user ends at or after the last shown sample, a paused chart SHALL
  follow again, also after a pause by the toggle (as `LIV-041` and `LIV-042`).
- **LIV-015** A switch by the toggle or key SHALL report one `FollowChanged`. A switch by another action SHALL report
  only that action's event (`CHT-033`). Where that action has no event of its own, as "Show all" with all data in view,
  the switch SHALL report `FollowChanged` (`RKA-065`).

## Y window

- **LIV-020** While following, the y window SHALL hold the values in the x window, the y reference marks and, for bars
  and areas, zero.
- **LIV-021** It SHALL stay while those values are inside it and take at least half of its height. Otherwise it SHALL
  become their range with 10 % more on each side, none at a zero that they do not cross. On a logarithmic axis this
  SHALL be computed in logarithms.
- **LIV-022** While paused, the y window SHALL NOT change, except when `LIV-016` moves the x window: then `LIV-021`
  applies.

## Current item and readout

- **LIV-030** The current item SHALL stay on its sample while data arrive. If that sample is dropped, then no item
  SHALL be current.
- **LIV-031** A readout opened by the pointer SHALL stay on its sample until the pointer moves. It SHALL close when the
  sample leaves the window.

## Financial chart

- **LIV-040** The host SHALL be able to give periods to a financial chart: the same time replaces, an older one is
  inserted, a newer one appended, under the history limit of `LIV-004`.
- **LIV-041** It SHALL follow while the last period is in view (`FIN-025`) and it was not paused by its toggle. N of
  "Paused, N new" SHALL be the periods after the last one in view.
- **LIV-042** Its toggle and `F` SHALL behave as in `LIV-013` and `LIV-015`. A change of the window by the user SHALL
  end the pause made by the toggle.
- **LIV-044** Averages, summary and grouping of a financial chart SHALL be those of the periods held.
- **LIV-043** Its work for one call MAY be linear in the periods held, which the history limit bounds.

## Assistive technology

- **LIV-050** Appending SHALL announce nothing.
- **LIV-051** While a chart is live, its description SHALL change only with an action of the user or a switch of
  following, not with each call.
- **LIV-052** A switch of following SHALL be announced once. The toggle SHALL be a button with its state.
- **LIV-053** Every supplied text SHALL come from `Messages`.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** appended data may come from anyone and may arrive without end.
*Tampering:* a call is checked whole before it changes anything (`LIV-003`). *Denial of service:* the history limit
bounds memory; without one the host's data grow without bound, which is the host's choice and is documented. Late
samples cost more the older they are, at most one pass over the series. *Information disclosure:* errors name positions
and identities, never values. *Spoofing*, *repudiation* and *elevation of privilege* do not apply.

**Data and class:** samples of the host, in memory only; class set by the host. **Retention and deletion:** samples over
the limit are dropped from memory. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
