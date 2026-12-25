# gallery-application: overview (feature, v3)

Informative. The requirements and the interface catalog are normative.

## Goal

At every stop point the owner tries what exists, in a browser or as a Mac application, and decides from what
they see instead of from reports.

## What this feature delivers

- One example, `gallery`, that builds for the browser and as a native application.
- A small website in the window: a title bar with size and appearance, a navigation in groups with search, a start
  page with tiles, and component pages whose examples also open alone.
- Under the hood: the values of the build, a plot page with zoomable lines, bars, points, candles and draggable
  Gantt bars, and a video page.
- Pages by topic for the components that exist: workbenches, forms, properties, navigation, command palette,
  states, the data grid with local and remote rows, charts, planning in four views with editing, and documents.
- One notice, "Scenes and simulation", for the area that has no component.
- `scripts/build-web.sh` for the container, and `scripts/build-macos.sh` for the Mac with the commands
  `check`, `web`, `gallery`, `record` and `trial`. It checks everything first and says how to install what is missing.
- Recordings: a switch in the browser and `--record` on the command line write frame times, the computer,
  processor and memory use and an event log to a text file. A standard test makes computers comparable.
- Headless tests of every page, with pictures an agent can look at.

## Design notes

- **Browser first.** The owner needs no Rust for it. A trial on 2026-12-22 built Rune's `web-hello` in the
  container: 310 s cold, 9.2 MB with gzip. It was not opened in a browser yet.
- **The Mac application matters for speed.** Frame times count only there (F-03).
- **Recordings are not the evidence of F-03.** Its measuring program decides whether a speed target is met. A
  recording shows how the whole gallery behaves on any computer, browsers included. It counts the processor's
  work per frame and the gaps between frames, not the moment a frame reaches the display.
- **Browsers tell little about the computer.** They give the browser's name, the number of processors and
  perhaps the graphics adapter, but no memory use and no refresh rate.
- **The recording interfaces were tried.** On 2026-12-22 a prototype with Rune's frame report, the save dialog,
  `procwatch` and `web-sys` passed `cargo check` for Linux and `wasm32`; it was not run.
- **The pages are small applications.** They show the components as a host uses them, not the story catalogue.
- **A page says what exists.** A built page has no notice for the parts of its area that are not built yet.
- **The gallery raises the contrast where it counts.** Edges of controls and quiet text are made stronger; lines that only
  separate stay quiet. Version 2 raised all lines, which made every card and table look boxed in.
- **Distances come from the design layer.** On 2026-12-25 the pages set about 100 distances of their own, so neither the
  density nor a theme reached them. With this version both do, and a theme repository can show the gallery in its look.
- **Without WebGPU** Rune draws on the CPU. Rune draws video with WebGPU, so the video page may only show its
  message there.
- **The manifest was tried.** On 2026-12-22 an example with these Rune features, revision `24916ef`, passed
  `cargo check` for Linux and `wasm32`. The Mac was not tried: the container has no Mac target.

## Out of scope

Signing for distribution, Windows and Linux applications, an Intel Mac build, pages for the story catalogue, a
control for the density, a theme of its own, and publishing the gallery on the internet.

## Decisions by the owner

| Date | Question | Decision |
|---|---|---|
| 2026-12-21 | Where is the Mac application built? | on the Mac, by a script |
| 2026-12-22 | Browser or native? | both: browser for every stop, native where speed matters |
| 2026-12-22 | Prerequisites on the Mac? | the script checks them first and explains what to install |
| 2026-12-22 | Measuring on other computers? | a command line switch, and a switch in the browser, record speed, computer and events for the agent |
| 2026-12-25 | Look of the gallery? | distances from the design layer, density `Regular`; then `rune-theme-projectious` fills the layer; then page layouts and chart colors |
