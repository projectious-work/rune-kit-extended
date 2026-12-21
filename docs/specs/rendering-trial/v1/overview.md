# rendering-trial: overview (feature, v1)

Non-normative. Requirements (`RTR-NNN`) are in `requirements.md`, names and values in `interfaces.toml`.

## Goal

Find out, before the plot engine is specified in detail (F-10), whether Rune draws the engine's marks
fast enough. ADR-0004 chose an own engine on Rune's shapes and made this trial its condition: if the
targets of `RKA-047` are missed on the reference desktop, the record is reopened.

## What this feature delivers

- **A first slice of the engine** in `model.plot`: linear, time and band scales with ticks; a viewport
  with zoom and pan; line, bar, scatter, candle and interval (Gantt bar) layers that share one x and one y
  scale; point reduction to four samples per pixel column; one hit test for all marks; a Gantt bar drag
  that ends in one proposal; step counters (`EngineStats`). Everything is plain Rust without Rune, so it is
  tested in seconds.
- **Drawing** in `view.render`: `PlotSurface` paints a scene with `rune::canvas` and `rune::Shape`,
  caches the base layer with `rune::memo`, draws hover and drag preview in an overlay, resolves paint
  roles from the `Kit`, measures tick labels, and turns Rune's pointer, wheel and key input into
  `PlotInput` values.
- **The measurement program** `trial/` (`rendering-trial`): it runs the five plot workloads of the
  architecture with scripted input in a real window, reads Rune's frame log, and writes a results file
  and the rows for `docs/performance.md`.
- **The record**: a harness section, frame-time rows, rehearsals from the container, and a verdict in
  `docs/performance.md`.

The items are marked provisional (`RTR-002`). F-10 specifies the engine completely as a new feature and
may rename or extend them; the crate is unreleased, so that costs nothing. Charts and planning views with
state and event types, keyboard use and token groups (`ChartTokens`, `PlanningTokens`) come with F-04,
F-10, F-11 and F-13. Until then, `view.render` takes its colors directly from the `Kit`.

## What is tested where

| Question | Where | How |
|---|---|---|
| Do scales, ticks, viewport, reduction and hit tests compute the right values? | container | unit and property tests of `model.plot` in `cargo xtask check` (J1 to J6) |
| Does a hover avoid recomputing the series? | container | `EngineStats`, scene and overlay generations (J5) |
| Does a Gantt drag end in one proposal, and does a rejected one leave the data as they were? | container | tests of `PlotState::apply` (J6) |
| Does Rune draw the scene, translate input, keep the base layer cached, expose accessibility and capture the plot? | container | headless `rune::Runtime` tests (J7) |
| Does the harness work end to end? | container, Xvfb with llvmpipe | `rendering-trial measure`, recorded as a rehearsal (J8) |
| Is Rune fast enough? | the owner's Mac | `rendering-trial measure --reference` (J9), recorded and judged (J10) |

The container has no GPU. Its frame times say nothing about the Mac: llvmpipe draws on the processor,
and Xvfb paces differently from macOS's display link. The rehearsal only proves that the program runs,
logs frames and computes the figures; it is recorded with reference `no` and never cited as evidence.

## Why an own trial program and not the gallery

The gallery application (F-44, specified separately) will be cross-linked for macOS so that the owner can
look at every component. F-03 uses its macOS linking set-up to deliver the trial binary, but not the
gallery itself as the measuring vehicle:

- **Instrumentation.** The architecture names Rune Kit's `frame-profile` feature as the source of frame
  times. The crate and its development dependencies may not enable it (`RKA-076`, and the frozen
  `workspace-and-checks@v1` fixes the development dependencies and the workspace members). A package with
  its own workspace keeps `frame-profile` and the `x11` and `metal-backend` features out of the crate's
  dependency tree and out of `cargo xtask check`.
- **Repeatability.** A measurement needs the same data, window size and input in every run, without a
  person moving the mouse. The gallery is for looking and trying out; scripted workloads would make it
  harder to use and its stories would change what is measured.
- **Timing.** F-03 is in phase E0 and must not wait for F-44, which shows components that do not exist
  yet. The trial program is small and can be retired or folded into the gallery once F-10 has a verdict.

The price is a second lock file. `RTR-050` keeps it on the same Rune revision.

## How a frame is measured

Built with `frame-profile`, Rune writes one JSON line per drawn frame to the file named by
`RUNE_FRAME_LOG`. The trial program sets that variable for each child run and adds up the stages from
input handling to the end of submission, leaving out the waits for a drawable and for presentation
(`frame_log`), which is the architecture's definition. The instrumentation reads clocks at every stage;
the figures are therefore slightly pessimistic, which is the safe side.

The scripts do not move the system pointer: Rune has no public way to inject pointer events into a live
window. Each frame, the script computes the action from the elapsed time and passes the same `PlotInput`
values to the plot state that the pointer handlers pass. So the measurement covers the engine, Rune's
view, layout, paint, upload and encoding, but not Rune's own pointer dispatch, which the headless tests
cover for correctness. `--input manual` lets the owner try the same plots by hand.

## Running the measurement on the Mac

The agents build the binary in the container (`delivery`); the owner does not need Rust on the Mac
unless the cross-link fails. The binary is not signed. It was not downloaded, so macOS should start it
from Terminal without a quarantine prompt; if macOS refuses, the agent ad-hoc signs it on request, or the
owner uses the fallback of question R3.

1. Tell the agent the Mac's model, chip, memory, macOS version, display and scaling, so that
   `docs/performance.md` names the reference desktop before the session (`RKA-048`).
2. Restart the Mac, connect the power adapter, and open only Terminal. Leave the display at its default
   scaling.
3. In Terminal, in the repository folder, run:
   `trial/target/aarch64-apple-darwin/release/rendering-trial measure --reference --after-restart --machine "<model, chip, memory>"`
4. Do not touch the pointer or the keyboard until it ends: 5 workloads × 3 runs × about 13 s, roughly
   4 minutes. Windows open and close by themselves.
5. Tell the agent the output directory that the program prints last. The agent copies the results file,
   adds the rows and the verdict to `docs/performance.md` and opens the pull request.

## Design notes

- **One plot state, eager steps.** Every operation runs its steps at once, so `scene()` and `overlay()`
  are always current and a Rune view can read them from `&state`. The host stores the state (ADR-0005);
  the library keeps nothing between calls.
- **Hover touches only the overlay.** `RKA-031` is checked twice: in the model by the counters, and in
  Rune by `frame_cache_counts` showing that the memoized base layer was not rebuilt.
- **Time without `model.time`.** Times are milliseconds since the epoch in UTC; ticks are fixed
  durations. Calendar and time-zone ticks need `model.time` and come with F-10.
- **Candles are not aggregated.** 10,000 candles on a narrow plot draw thinner than a pixel; whether to
  aggregate them is a question for F-12 once the speed is known.
- **Wheel on a chart zooms, on a Gantt plot it scrolls.** Zooming a Gantt view and keyboard equivalents
  are for F-13 and F-18.

## Out of scope

The grid and document workloads (F-08, F-09); PNG encoding and export (the `export` feature; this
version only shows that `paint_subtree_at_scale` succeeds); token groups (F-04); views with keyboard
navigation and announcements (F-11, F-13); measurements on Windows, Linux desktops and browsers.

## Questions for the owner

| No. | Question | Proposal |
|---|---|---|
| R1 | Which Mac is the reference desktop: model, chip, memory, macOS version, display (built-in or external), resolution and scaling? | needed before the session; recorded in `docs/performance.md` |
| R2 | Is a separate trial program (`trial/`) acceptable, instead of a measuring mode of the gallery (F-44)? | yes, for the reasons above |
| R3 | If the container cannot link for macOS, will you build the trial on the Mac with `cargo build --release --manifest-path trial/Cargo.toml`, which needs Rust and the Xcode command-line tools? | yes, as the fallback of `delivery` |
| R4 | Is a session of about 4 minutes without touching the Mac, after a restart, acceptable? | yes; `--after-restart` records whether the restart happened |
| R5 | Should the session also count frames on a 120 Hz display, or only on 60 Hz? The target stays 16.7 ms either way. | the display you normally use, recorded under R1 |
| R6 | Do manual runs (`--input manual`) count as evidence? | no, only as an impression |
| R7 | The architecture names `frame-profile` as the source; Rune also offers `App::on_frame_stage` without instrumentation. Keep `frame-profile`? | keep it; revisit with F-10 if the overhead is visible |
| R8 | Should F-03 also measure the grid and document workloads? | no; F-08 and F-09 measure them with their components |
