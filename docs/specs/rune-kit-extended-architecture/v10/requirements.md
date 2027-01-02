# rune-kit-extended-architecture: requirements (architecture, v10)

Normative, *EARS* style. IDs `RKA-NNN` are unique in this slug and never reused. Names, dependency
rules, limits, error codes and workloads are in `interfaces.toml`, which prevails for those values.
Terms are defined in `rune-kit-extended@v5`. **The crate** means the library package
`rune-kit-extended`. **Model layer** means its modules `model.*` (under `src/model/`); **view layer** means
its modules `view.*` (under `src/view/`).

## Quality goals

- **RKA-001** The design SHALL rank its quality goals as listed in `quality_goal`: modifiability, then
  performance efficiency, then testability. Where two goals conflict, the higher one wins.

## Crate and modules

- **RKA-002** The repository SHALL contain the crate and, from the roadmap phase that builds them, the
  library packages of `companion`, and no other library package. The gallery SHALL be an
  example of the crate. The workspace MAY contain development packages with `publish = false`, such as
  `xtask`; the crate SHALL NOT depend on them, and benchmarks and fixtures SHALL NOT be compiled into it.
- **RKA-003** Modules of the model layer SHALL NOT use an item of a crate of the Rune repository. Their
  tests SHALL run without a GPU, a window or a theme.
- **RKA-004** Public items SHALL be reached as `rune_kit_extended::model::<name>` and
  `rune_kit_extended::view::<name>`, where `<name>` is the part of the module identity after the layer,
  so that a host names one dependency.
- **RKA-005** Modules SHALL depend on each other only as listed in `module.depends_on`. The module
  graph SHALL be acyclic.
- **RKA-006** Only the module `view.render` SHALL use Rune's shape, canvas, pointer, wheel and text
  measurement interfaces. Other view modules SHALL build on it and on Rune Kit components.
- **RKA-007** Each capability area SHALL be a Cargo feature as listed in `feature`. The default feature
  set SHALL be empty. Every single feature and all features together SHALL compile.
- **RKA-008** Where a feature is not enabled, the dependencies that only it needs SHALL NOT be in the
  host's dependency tree.
- **RKA-068** Public items SHALL be reached through named modules. The crate SHALL NOT re-export Rune
  Kit with a glob, and SHALL NOT wrap a Rune Kit component that a host can use unchanged.
- **RKA-074** The crate, its examples and its tests SHALL NOT depend on a theme crate, also not as a
  development dependency, with one exception: `rune-theme-projectious`, as an optional dependency that only the feature
  `theme-projectious` enables. The module `view.themes` is part of the crate and not a theme crate.
- **RKA-094** The projectious.work theme SHALL be reached through the module `view.theme_projectious` behind the feature
  `theme-projectious`. The module SHALL decide for every token group of the crate whether the theme's values are assigned to it or it derives
  from the `Kit`, and SHALL hold no value of its own. No other module SHALL use that module or name the theme.
- **RKA-095** The dependency on `rune-theme-projectious` SHALL name a tag or a commit. That version SHALL depend neither
  directly nor through another package, development dependencies included, on the crate, and SHALL pin the Rune revision of
  `RKA-009`. When the Rune revision changes, the theme SHALL change first.

## The TeX engine

- **RKA-106** The TeX engine SHALL live in the package `rune-kit-extended-tex`, which SHALL NOT depend on the crate or on a crate of the
  Rune repository. The crate SHALL depend on it only with the feature `latex-engine`, and only `model.typeset` SHALL name it. It is no
  companion package: `RKA-086` does not apply to it, but `RKA-019`, `RKA-026`, `RKA-027`, `RKA-055`, `RKA-056` and `RKA-060` do. It SHALL
  forbid unsafe code.

## Scenes and simulation

- **RKA-086** Scenes and simulation SHALL live in the packages of `companion`, not in the crate. The crate,
  its examples and its tests SHALL NOT depend on a companion package. Each companion package SHALL have its own
  examples and tests, and `rune-kit-extended-scene` its own stories. The example `scene-gallery` of `rune-kit-extended-scene` SHALL show the scenes, alone
  and linked to views of the crate; for these views it takes the place of the crate's gallery in `RKA-052` and
  `RKA-053`.
- **RKA-087** The package `rune-kit-extended-sim` SHALL NOT depend on a crate of the Rune repository or on
  the crate. Physics and entity libraries SHALL be Cargo features of it that are off by default. `RKA-019`,
  `RKA-026`, `RKA-027`, `RKA-055`, `RKA-056` and `RKA-060` SHALL also apply to every companion package; its
  feature specification adds the limits for scene files. For adapters `RKA-101` prevails.
- **RKA-088** Scene views SHALL follow the shape `view` and link to other views only through `LinkContext`
  and the public types of the crate.
- **RKA-089** Scenes SHALL draw through Rune's public compositor interface on Rune's GPU device. A companion
  package SHALL NOT open a second GPU device or window, and SHALL NOT read pixels back for display. It SHALL offer
  its painters for the host's `EffectRegistry` and SHALL NOT install a compositor of its own.
- **RKA-090** If a scene needs a GPU feature that is missing, or needs the GPU while Rune draws only with its
  CPU renderer, then its view SHALL show the state `Failed` with a message and the scene's object list. While
  Rune is still preparing the GPU, the view SHALL show `Loading`. A 2D scene SHALL also draw with the CPU
  renderer. Every painter SHALL support Rune's CPU
  renderer, at least with a plain background, so that other custom drawing keeps working there.
- **RKA-091** In browsers the product SHALL draw with WebGPU, or with Rune's CPU renderer where WebGPU is
  missing. No package SHALL enable a WebGL feature.

## Upstream

- **RKA-009** All Rune crates SHALL come from one Git revision, pinned by full commit hash in the
  workspace manifest.
- **RKA-010** The crate SHALL re-export `rune` and `rune_kit`, so that a host can use the same
  revision by name.
- **RKA-011** When the Rune revision changes, the release SHALL be treated as a breaking change:
  a new minor version before 1.0 and a new major version from 1.0.
- **RKA-012** The product SHALL NOT call Rune items that are hidden from its documentation, with two exceptions, both in
  `view.render`:
  1. `src/view/render/still.rs` and its submodules make a drawing of an element for the export (`chart-export@v1`), because Rune
     gives the pixels of an element but not its shapes. They MAY read the hidden items of `El`, change them in a copy that they
     make, build the rows of a list, and add the button of the export to a toolbar of the view. A test SHALL compare the
     drawing with the pixels of Rune.
  2. `src/view/render/input.rs` MAY call `on_gesture_arena_handler_when`, because no documented item lets a finger scroll a view
     and leaves the press of a mouse to the controls in it (`TCH-021`).

  Nothing else SHALL call such items. An exception SHALL end when Rune offers a documented way, and each change of the Rune
  revision SHALL check both.
- **RKA-013** If a required Rune interface is missing, then the gap SHALL be isolated in
  `view.render`, recorded in the upstream inventory and reported upstream as an issue.
- **RKA-071** Before a gap is recorded, a minimal program in the repository SHALL reproduce it at the
  pinned revision.
- **RKA-075** The toolchain file SHALL pin the Rust version that the pinned Rune revision pins. That
  version is the minimum supported Rust version.

## Build settings

- **RKA-076** The crate SHALL depend on `rune` and `rune-kit` with default features off. It SHALL enable
  only the Rune features in `build.rune_features` and the Rune Kit features of its enabled Cargo
  features. Features in `build.rune_test_features`, `build.rune_test_target_features` and
  `build.rune_kit_test_features` SHALL be enabled only for development dependencies.
- **RKA-077** The workspace manifest SHALL build dependencies without debug information in the `dev`
  profile, which tests inherit. Because Cargo applies profiles only from the top-level project, the
  README SHALL show hosts the same setting.
- **RKA-078** The repository's Cargo configuration SHALL link Linux targets with `lld`, and the
  development container SHALL provide it.
- **RKA-080** On the machine of `build_budget`, with Rune's sources downloaded, a cold build of the
  crate's tests with all features and a rebuild after a change to one test file SHALL stay within
  `build_budget`. `docs/performance.md` SHALL record each measurement with the machine and the Rune
  revision.

## Compatibility and theme handoff

- **RKA-061** The file `compatibility.toml` in the repository root SHALL hold the fields of
  `compatibility_record`. A check SHALL fail if it differs from the manifests or the lock file.
- **RKA-062** `docs/token-contract.md` SHALL describe every public field of every token group with the
  fields of `token_entry`. A check SHALL fail if a public field has no entry.
- **RKA-063** Where the feature `stories` is enabled, the module `view.stories` SHALL expose a
  catalogue of the stories of every enabled feature, with the fields of shape `Story`. Each story SHALL
  build its element from a `Kit` that the caller passes.
- **RKA-064** Token groups, token fields and story identities SHALL be frozen with the release tag that
  completes roadmap phase E1 (Foundation) in `roadmap.yaml`. Removing or renaming one SHALL be a breaking change; adding one SHALL NOT.
- **RKA-072** A consumer project outside the workspace, using the dependency syntax of the
  documentation, SHALL build, and `cargo tree --duplicates` SHALL show no crate of the Rune repository.

## State and events

- **RKA-014** Each stateful view SHALL use a public state type that the host stores. The library SHALL
  hold no mutable global state.
- **RKA-065** A state type SHALL separate committed state (selection, sort, filters, viewport, column
  layout) from transient state (hover, pointer tracking, drag preview). Every change of committed state
  SHALL be reported as an event. Transient state SHALL NOT be serialized or reported.
- **RKA-015** A view SHALL report each completed user action as one value of its event type to one
  host-supplied handler.
- **RKA-016** When a drag or an edit completes, the view SHALL clear its preview and emit one
  proposal with the identity, the old value and the new value. From then on it SHALL draw the host's
  data only.
- **RKA-017** When a drag or an edit is cancelled or loses its target, the view SHALL clear the preview
  and emit nothing.
- **RKA-018** View configuration types SHALL support serialization under the feature `serde` and SHALL
  carry a schema version. If a stored version is unknown, then loading SHALL return
  `unsupported_version` and leave the current state unchanged.
- **RKA-019** The library SHALL NOT start threads or asynchronous tasks. Long computations in the model
  layer SHALL be plain functions over data that can move between threads, so that the host decides
  where they run.

## Data providers

- **RKA-020** When a view needs more data or an asynchronous validation, it SHALL emit a request with
  a request identity that increases for that view.
- **RKA-021** When the host applies an answer, the state SHALL accept it only if its request identity
  is current, and otherwise return `stale` and stay unchanged.
- **RKA-022** Loading, ready, empty and failed SHALL be explicit states of one type shared by all
  views.
- **RKA-066** When a newer request replaces an open one, or the view is reset, the view SHALL emit a
  cancellation event with the old request identity.

## Values and errors

- **RKA-023** Identities SHALL be opaque strings unique within their collection. If an identity occurs
  twice, then the model SHALL return `duplicate_id`.
- **RKA-024** Cell values SHALL have the kinds listed in `value`. A decimal SHALL be stored as an
  integer and a scale, and SHALL NOT be converted to binary floating point for sorting, sums or export.
- **RKA-025** If a chart value is not finite, then the model SHALL return `non_finite`. A missing value
  SHALL be its own kind.
- **RKA-026** Library code SHALL NOT panic on any input a public function accepts. Errors SHALL be
  typed and carry a stable code from `error`.
- **RKA-027** All unsafe code SHALL be forbidden in the crate.
- **RKA-067** The extension points in `extension_point` SHALL be public traits or function types. Each
  SHALL have a documented example that compiles.

## Plot engine

- **RKA-028** The engine SHALL compute in five steps: data, transform, scale, scene, paint. Each step
  SHALL depend only on the results of the steps before it, the viewport and the size.
- **RKA-029** Domain calculations SHALL use 64-bit floating point or integers. Values SHALL become
  32-bit only as positions relative to the plot's origin.
- **RKA-030** A scene SHALL contain geometry, text, hit regions and semantics. Colors SHALL appear in
  it only as paint roles, which `view.render` resolves from tokens.
- **RKA-031** When only hover, crosshair or selection changes, the engine SHALL NOT repeat the steps
  data, transform, scale or scene for the series. The engine SHALL count the runs of each step in the
  public type `EngineStats`, so that tests can observe this.
- **RKA-032** A line series SHALL draw at most four points per pixel column of the plot's width,
  whatever the number of samples. Reduction SHALL keep the first, last, minimum and maximum sample of
  each pixel column.
- **RKA-033** Tooltips and selection SHALL report original data values, never reduced or rounded ones.
- **RKA-034** Planning views SHALL use the engine's time scale, viewport, scene and hit testing.

## Time

- **RKA-035** A date, an instant and a time zone SHALL be separate types. Intervals SHALL include their
  start and exclude their end.
- **RKA-036** The host SHALL name the time zone of a view. The library SHALL NOT read the system time
  zone or the system clock; "now" SHALL be an input.
- **RKA-037** Time zone rules SHALL come from a database built into the release, not from files of the
  operating system.

## Touch and narrow windows

- **RKA-098** Panning, zooming and holding on a drawn area, such as a chart, plan or map, SHALL be recognized in `view.render` only and
  reach the other modules as the same viewport and selection changes as those of mouse and wheel. Other modules MAY use Rune's drag and
  touch events for moving whole elements.
- **RKA-099** A component SHALL choose its layout from the width that it gets and not from the kind of device or the size of the
  window. Its touch sizes SHALL follow `Kit::touch_controls`.
- **RKA-100** The two mobile triples SHALL be entries of `target`, so that `cargo xtask platform` checks them with all features.

## Data adapters

- **RKA-101** An adapter SHALL be a package of `companion`. `RKA-019`, `RKA-055` and the ban on network and file access SHALL NOT
  apply to it. Its addresses and credentials SHALL come from the host. It SHALL hold them only while it is open, and SHALL NOT write them
  to a message, log or file.
- **RKA-102** An adapter for SQL SHALL pass every value as a bound parameter. Names of tables and columns, sort directions and operators
  SHALL come only from fixed lists or from the list that the host gives.
- **RKA-105** `rune-kit-extended-devices` SHALL be the only companion package that reaches sound and gamepads of the computer. `RKA-019` SHALL
  NOT apply to the thread of its sound library. No other package of this repository SHALL depend on it, except examples.
- **RKA-195** Who works on something and where, and the merging of changes that were made at the same time, SHALL be parts of `model.base`.
  Every component where a user can change something SHALL use these parts and no own ones.
- **RKA-196** The library SHALL give a host messages to pass on and take those of others. It SHALL NOT open a connection, read a clock or
  sign anyone in for that.

## Tokens and text

- **RKA-038** Each token group listed in `token_group` SHALL be a public type that implements Rune's
  `KitExt` and derives a neutral default from the `Kit`.
- **RKA-039** Component code SHALL contain no literal color. Every color SHALL come from a token group
  or the `Kit`.
- **RKA-093** The color themes SHALL live in the module `view.themes` behind the feature `themes`, as data and one
  mapping to a `Kit`. No other module SHALL use that module or name a theme.
- **RKA-092** Component code SHALL contain no literal distance, corner radius, line width, text size or duration. Each SHALL
  come from a token group or the `Kit`; the group `Design` holds those that several components share.
- **RKA-040** Series SHALL be distinguishable by mark shape or stroke pattern in addition to color.
- **RKA-041** Text supplied by the library SHALL come from one replaceable message set with English
  defaults. Number and date formatting SHALL be replaceable by the host.

## Motion, locale, linking and capture

- **RKA-081** Components SHALL read reduced motion from Rune's frame context
  (`system_reduced_motion`). While it is set, they SHALL complete position and size changes at once.
- **RKA-082** Locale conventions (decimal and grouping separators, date order, first day of the week)
  SHALL be values of the type `Locale` in `view.messages`, supplied by the host. The library SHALL
  contain values and texts for English, the default, and German, and no locale database. If locale number text cannot be
  parsed, then the result SHALL be `invalid_number`.
- **RKA-097** Texts and tokens that are added from version 7 on SHALL be types of their own beside `Messages` and `Design`, also in
  existing modules, each with a neutral default and replaceable by the host.
- **RKA-083** Views linked through one `LinkContext` SHALL share filter, selection and viewport. A
  change in one view SHALL be reported once, as an event of the context.
- **RKA-084** PNG export SHALL rasterize with Rune's `Runtime::paint_subtree_at_scale` or, from a running view, with
  `Tx::capture_subtree_with`. It SHALL be
  offered on the targets where the platform trial shows that this call succeeds; the capability matrix
  SHALL list them.
- **RKA-085** Grid and planning views SHALL accept from the host a set of item identities marked as
  pending, and SHALL draw those items with the paint role `pending`.

## Documents

- **RKA-042** Document views SHALL use Rune Kit's Markdown and Mermaid renderers. The library SHALL
  contain no second parser for either.
- **RKA-043** Embedded blocks SHALL be rendered by per-document renderers. The library SHALL NOT
  install process-wide renderers.
- **RKA-044** An embedded block SHALL be JSON with a schema name and version, validated completely
  before anything is drawn. Unknown fields SHALL be rejected.

## Accessibility

- **RKA-045** Every chart and planning view SHALL expose one focusable element with role, name and
  summary, and SHALL announce the current item while the user moves by keyboard.
- **RKA-046** The tabular alternative of a chart SHALL be built from the same data as the chart.

## Performance

- **RKA-047** On the reference desktop, each workload in `workload` SHALL have a 95th-percentile frame
  time of at most 16.7 ms in a release build. Frame time is defined in `measurement`.
- **RKA-048** The reference desktop (processor, graphics, memory, operating system, display size and
  scale) SHALL be named in `docs/performance.md` before the first measurement counts as evidence.
- **RKA-049** The number of built elements in grid and planning views SHALL depend on the visible
  area, not on the number of rows or tasks.
- **RKA-070** Each measurement SHALL record the 50th, 95th and 99th percentile frame time, processor
  and memory use, cold and warm start, the Rune revision, the build profile and the data. Workloads
  marked `stress` SHALL be recorded without a target. Filter and grouping time SHALL be measured
  separately from frame time.

## Verification

`RKA-001` and `RKA-053` are checked by review, not by test.

- **RKA-050** The local command `cargo xtask check` SHALL run the fast gate: formatting, lints, model tests and the fitness
  functions in `fitness`. No hosted CI SHALL be required.
- **RKA-051** Model algorithms SHALL have unit tests and property tests that use no Rune item and need
  no GPU, window or theme.
- **RKA-052** Each view SHALL have headless tests for keyboard, pointer, accessibility tree and
  rejected changes, and a gallery story with a stable identity in light and dark.
- **RKA-096** Code that the gallery takes from Rune's own gallery or from the kitchen sink of `rune-theme-projectious` SHALL stand
  in the folder of `upstream_examples`, with the license texts, the revisions it comes from and a list of the changes. The library SHALL contain none of it. The lints
  of the workspace that `upstream_examples.lints_off` names need not hold there.
- **RKA-053** Where a native machine or browser of a configuration in the compatibility record is
  available, the gallery example SHALL be run and inspected on it before a release, and the result
  recorded in the compatibility record.
- **RKA-079** Before a release, the crate SHALL build with all features for every entry of `target`
  with the command and on the host named there, and the headless test suite SHALL pass on a Linux host.
  A configuration SHALL be listed as supported only when both hold. The compatibility record SHALL
  state for each configuration the level it reached, from `compatibility_record.levels`.
- **RKA-069** `docs/capability-matrix.md` SHALL list every capability of the concept with its
  classification, its status and the paths of its source, example and tests. A check SHALL fail if a
  path does not exist or an available capability has no example.
- **RKA-073** Each story SHALL be tested in neutral light, neutral dark and a test `Kit` with
  non-neutral colors. The tests SHALL show that an overridden token is used, that a derived token
  follows a change of the base `Kit`, and that committed state survives a change of theme.

## Distribution

- **RKA-054** A release SHALL be a Git tag `vX.Y.Z`. While Rune is not available from a package
  registry, the documentation SHALL describe the dependency by Git tag. Themes SHALL depend on a tag or
  a commit, not on a branch.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: time behavior | 95th percentile of the frame time at most 16.7 ms on the reference desktop | `RKA-047` |
| Maintainability: modifiability | one Rune revision in the lock file; drawing changes only in `view.render` | `RKA-006`, `RKA-009` |
| Maintainability: testability | model tests without window, GPU and Rune | `RKA-051` |
| Flexibility: installability | 0 dependencies of features that are not enabled | `RKA-008` |

## Security and data

- **RKA-055** The library SHALL NOT use the file system, network or process interfaces of the standard
  library. Lints SHALL enforce this.
- **RKA-056** Untrusted input SHALL be checked against the limits in `limit` before it is parsed,
  decoded or expanded. If a limit is exceeded, then the result SHALL be `limit_exceeded` with the limit's name.
- **RKA-057** Link targets SHALL be emitted as events. Targets whose scheme is not in the host's allow
  list SHALL be shown as plain text. The default list is in `policy`. Relative targets and `#` anchors
  SHALL be emitted as events of their own kinds; the view SHALL NOT resolve them.
- **RKA-058** If the host supplies no resource resolver, then the document view SHALL show a
  placeholder for each image and request nothing.
- **RKA-059** Delimited text SHALL be written as `delimited_text` defines. Text cells SHALL be prefixed
  as `policy` defines unless the host sets the export option `neutralize_formulas` to false. Values of
  the kinds Integer, Decimal and Float SHALL NOT be prefixed.
- **RKA-060** The library SHALL NOT log or put into error messages the content of cells, documents or
  clipboard data.

**External surfaces and trust boundaries (*STRIDE*):**

| Surface | Threat | Control |
|---|---|---|
| Markdown and Mermaid text | Denial of service; misleading links | `RKA-056` (`document_bytes`, `markdown_nesting`, `diagram_bytes`), `RKA-057` |
| Embedded JSON blocks | Tampering; denial of service | `RKA-044`, `RKA-056` |
| Image references | Information disclosure by remote request; denial of service by large images | `RKA-055`, `RKA-058`, `RKA-056` (`image_bytes`, `image_pixels`) |
| Pasted TSV | Tampering with many cells; denial of service | one proposal per paste (`RKA-016`), `RKA-056` |
| CSV and TSV export | Formula injection in a spreadsheet | `RKA-059` |
| Rune and third-party crates | Supply chain | `RKA-009`; committed lock file |

**Data and class:** host data passes through memory and keeps the host's class. The library creates view
configuration, which can contain column names and filter values and therefore has the class of the data
it refers to.

**Retention and deletion:** no data store. State is freed when the host drops it. Clipboard content
written on a user's copy action belongs to the operating system.

**Secrets and credentials:** none. **Authentication, authorization and tenants:** none, the host decides
(`RKE-014`). **Cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
