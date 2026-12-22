# rendering-trial: requirements (feature, v1)

Normative, *EARS* style. IDs `RTR-NNN` are unique in this slug and never reused. Names, signatures, rules,
formats and defaults are in `interfaces.toml`, which prevails for those values. **Catalog** means
`docs/specs/rune-kit-extended-architecture/v2/interfaces.toml`. **Point** is Rune's logical unit; **device
pixel** is a point times the window scale. **The trial program** is the package of `trial`. **The reference
desktop** is the machine of `reference_desktop`. **The container** is the development container (Linux,
aarch64, no GPU).

## Values and scales

- **RTR-001** The crate SHALL provide the items of `item`, with the signatures, methods and traits given
  there, and the errors of `error`, each with its code.
- **RTR-006** `Window::new` SHALL return the errors of `window.errors`, and otherwise the window.
- **RTR-007** `Scale::position`, `Scale::value_at` and `Scale::band_range` SHALL follow the formulas of
  `scale`. For a value `v` inside the window, `value_at(position(v))` SHALL differ from `v` by at most the
  window's width times 1e-6.
- **RTR-009** `Scale::ticks` SHALL return the step and values of `ticks` for the scale's axis kind. Time
  ticks SHALL be in UTC.
- **RTR-014** A plot SHALL place all its layers with one x scale and one y scale, as `scene.axes` defines.
  Two plots with the same x axis kind, x window and width SHALL place the same x value at the same position.

## Layers, scene and steps

- **RTR-017** The layer constructors SHALL return the first error, by index, of the rules in `layer`.
  `add_layer` with an identity the plot already has SHALL return `DuplicateId`; `replace_layer` with an
  identity it does not have SHALL return `UnknownId`. After an error the plot state SHALL be unchanged.
- **RTR-019** A sample whose `y` is `None` SHALL be missing, not zero: it SHALL break a line, and bars and
  scatter markers SHALL leave it out.
- **RTR-020** Each operation SHALL run exactly the steps that `steps` lists for it, and none when it changes
  nothing. Each run SHALL increase its counter in `EngineStats`. A change of only the hover or the drag
  preview SHALL run only the step `overlay`.
- **RTR-022** The scene SHALL contain the primitives of `scene` and `mark`, in the order of `scene.order`,
  and the overlay those of `overlay`. Colors SHALL appear only as `PaintRole`.
- **RTR-026** The scene SHALL contain primitives only for data that intersects the viewport, plus the edge
  samples of a line (`mark.line`).
- **RTR-028** `reduce_line` SHALL return the sample indices that `reduction` defines.
- **RTR-030** A line layer SHALL draw the samples that `reduce_line` returns for the x window with one column
  per device pixel of the plot's width, rounded up: at most four per column, whatever the number of samples.
- **RTR-032** `PlotState::hit` SHALL find the item that the rules of `hit` define. The hit SHALL carry the
  layer's identity, the item's index in the data and its original value, never a reduced or rounded one.

## Zoom, pan, hover and drag

- **RTR-035** `PlotState::apply` SHALL handle each `PlotInput` as `input` defines. It SHALL ignore an input
  with a coordinate, distance, size or scale that is not finite, or with a size or scale that is not
  positive.
- **RTR-013** If a new viewport breaks `window.errors` or is narrower than `window.min_width`, then the plot
  state SHALL keep its viewport, run no step and report no event.
- **RTR-037** When an input changes the viewport, `apply` SHALL return one `PlotEvent::Viewport` with the new
  viewport. It SHALL never report hover or an unfinished interval drag.
- **RTR-038** While an interval drag is active, the overlay SHALL show the item shifted by a whole number of
  hours; the layer's data and the scene SHALL stay unchanged.
- **RTR-039** When an interval drag is released, `apply` SHALL clear the preview and, if the shift is not
  zero, return exactly one `PlotEvent::Proposal`. When the drag is cancelled, as `input.cancel` defines, the
  preview SHALL be cleared and nothing returned.
- **RTR-041** When the host does not apply a proposal, the scene SHALL equal the scene before the drag. When
  the host applies it with `replace_layer`, the scene SHALL show the item at the proposed span.

## Drawing with Rune

- **RTR-042** `PlotSurface::build` SHALL return the elements of `surface` and draw the scene, then the
  overlay, clipped to the element, each primitive in the color that `paint_role` gives for its role and the
  `Kit` passed to `build`.
- **RTR-044** The base layer SHALL be cached with Rune's `memo`. It SHALL be built again when the scene's
  primitives or the colors from the `Kit` differ, and SHALL NOT be when only the overlay changes.
- **RTR-045** `PlotSurface` SHALL translate Rune's input as `surface_input` defines and pass each value to
  the handler set with `on_input`.
- **RTR-046** `PlotSurface` SHALL draw tick labels as `tick_label` defines, with the text of the function set
  with `tick_format` or else the default text.
- **RTR-047** The root element SHALL have the role `img` and the given name. Canvases and tick labels SHALL
  NOT appear in the accessibility tree.

## Measuring program

- **RTR-049** The repository SHALL contain the trial program as `trial` defines, in a Cargo workspace of its
  own, with every Rune package at the root manifest's revision. `cargo xtask check` SHALL NOT build it. It
  SHALL draw only through `PlotSurface` and change plots only through `PlotState`.
- **RTR-052** The trial program SHALL accept the commands of `trial.command` and exit as `trial.exit`
  defines.
- **RTR-053** The command `run` SHALL open the window of `trial.window`, play the data and script of one
  entry of `workload`, and quit after the time of `trial.timing`. The data SHALL be the same in every run. The
  script SHALL depend only on the time since the first frame, not on the frame rate.
- **RTR-058** The command `measure` SHALL run every workload three times, each as a child process, and write
  the files of `results`. If a run fails or logs no counted frame, then it SHALL go on with the next run and
  exit with 1 at the end.
- **RTR-059** The trial program SHALL compute frame times, frames per second, percentiles and the other figures
  as `figures` defines.
- **RTR-074** On macOS, `measure` SHALL read the values of `results.machine` itself, before the first run,
  and ask the person nothing. A value it cannot read SHALL be `unknown`.

## Evidence

- **RTR-065** A session SHALL be evidence for `RKA-047` only when it meets every condition of
  `results.evidence`. Sessions in the container are rehearsals: they SHALL be recorded as such and never cited
  as evidence.
- **RTR-069** `docs/performance.md` SHALL contain the entries of `performance_doc`, including a verdict for
  each evidence session: a workload is within target when its 95th percentile is at most 16.7 ms and it drew
  at least `figures.min_frames_per_s`. If a workload without `stress` is not, then the verdict SHALL say that
  ADR-0004 is to be reopened before F-10 starts.

## Security and data

- **RTR-072** The trial program SHALL write only into its output directory, read no other file, open no
  network connection, and start no program except itself and, on macOS, the commands of `machine_command`,
  with exactly the arguments given there and without a shell.
- **RTR-073** The files and output of the trial program SHALL contain no serial number, host name, user name
  or absolute path. It SHALL keep only the listed value of each command's output, not the output itself.

**External surfaces and trust boundaries (*STRIDE*):** the library part is pure computation over data the
host passes in. The trial program is a development tool with the rights of the person who starts it; its
inputs are its command line, its generated data, its own frame logs and the output of three macOS system
tools, called by absolute path. Tampering with recorded results is visible in review. Information disclosure
is limited by `RTR-073`; one session is limited to about 4 minutes (`RTR-053`, `RTR-058`).

**Data and class:** synthetic data, frame times, processor and memory figures, and the model, chip, memory,
macOS version, display and uptime of the measuring computer. Class public: they describe a computer model,
not a person. **Retention:** output directories stay on the computer, ignored by Git, until the person
deletes them; only results files of evidence sessions are committed.

**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
