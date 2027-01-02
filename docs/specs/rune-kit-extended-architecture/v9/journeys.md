# rune-kit-extended-architecture: acceptance journeys (architecture, v8)

Each journey is observable; the cited requirements make it testable.

## J1 Build only what is needed

1. Scan the model layer: it uses no Rune item, and its tests pass headless without a GPU or window
   (`RKA-003`).
2. Build an external program with only `patterns`: neither the Markdown parser nor `jiff` is in its
   dependency tree. With only `data-grid`, `jiff` is present and the Markdown parser is not (`RKA-007`,
   `RKA-008`).
3. The program names one dependency and uses `rune` through it (`RKA-004`, `RKA-010`).
4. Build it as a project outside the workspace with the documented dependency lines: `cargo tree
   --duplicates` shows no Rune crate (`RKA-072`).
5. It uses Rune Kit's `Table` directly next to `DataGrid`; nothing collides (`RKA-068`).

## J2 Run the fast gate

1. Run the local check command: it exits 0 without a hosted service (`RKA-050`).
2. Add a use of `view.grid` in `view.charts`: the gate fails and names both modules (`RKA-005`).
3. Draw a shape outside `view.render`, use a literal color, open a file, add `unsafe`: each fails the
   gate (`RKA-006`, `RKA-039`, `RKA-055`, `RKA-027`).
4. Change a filter rule and run its tests: they need no GPU or window (`RKA-051`).
5. Add a theme crate other than `rune-theme-projectious` as a development dependency, or make that one a dependency that is
   not optional: the gate fails (`RKA-074`).
6. Change the Rune revision in the manifest only: the compatibility check fails (`RKA-061`).
7. Add a public token field without a contract entry, or a matrix path that does not exist: the gate
   fails (`RKA-062`, `RKA-069`).
8. Turn on Rune's default features or dependency debug information: the gate fails (`RKA-076`, `RKA-077`).

## J3 Upgrade Rune

1. Set a new revision: the lock file holds one Rune source (`RKA-009`).
2. Fix the build: the model layer is unchanged; drawing changes are in `view.render` (`RKA-006`,
   `RKA-001`).
3. No hidden Rune item is used beside the two exceptions, which are checked again; a missing one is in the inventory, with a program that reproduces it
   (`RKA-012`, `RKA-013`, `RKA-071`).
4. The toolchain file names the Rust version of the new revision (`RKA-075`).
5. Release: the minor version rises (before 1.0), the crate carries it, and it is a Git tag
   (`RKA-011`, `RKA-002`, `RKA-054`).

## J4 Propose and reject a change

1. Drag a task and release: the handler receives one proposal with old and new interval (`RKA-015`,
   `RKA-016`).
2. Leave the model unchanged: the next frame shows the old position (`RKA-016`).
3. Drag again and press Escape: no event (`RKA-017`).
4. Build two views with two states: they do not affect each other (`RKA-014`).
5. Hover and drag: no event and no serialized change; sort: an event (`RKA-065`).

## J5 Load data in parts

1. Scroll: the grid emits request 1 and shows loading (`RKA-020`, `RKA-022`).
2. Change the filter: request 2 and a cancellation of request 1. Apply the answer to request 1:
   `Stale`, nothing changes (`RKA-021`, `RKA-066`).
3. Compute the filter on a thread the host started (`RKA-019`).
4. Restore a view configuration of a future version: `unsupported_version`, state unchanged (`RKA-018`).

## J6 Reject bad values

1. Two rows with the same identity: `duplicate_id` (`RKA-023`).
2. Add the decimals 0.1 and 0.2: exactly 0.3 (`RKA-024`).
3. An infinite sample: `non_finite`; a missing one is drawn as a gap (`RKA-025`).
4. Property tests with arbitrary input: no panic (`RKA-026`).
5. Compile the documented example of each extension point (`RKA-067`).

## J7 Explore a large chart

1. Draw 100,000 samples 800 points wide: at most 3,200 points are drawn, and a
   single-sample peak is visible (`RKA-032`).
2. Hover it: the original value is shown, and only the overlay is recomputed (`RKA-031`, `RKA-033`).
3. Two samples one millisecond apart in the year 2026 are at different positions after zooming in
   (`RKA-029`).
4. Change the theme: the scene is the same, the colors differ (`RKA-028`, `RKA-030`).
5. The Gantt view shows the same time axis (`RKA-034`).
6. In grayscale the series differ (`RKA-040`).

## J8 Plan across a clock change

1. A task from 00:00 on 28 March to 00:00 on 29 March 2027 in Europe/Berlin lasts 23 hours
   (28 March is the change to summer time) (`RKA-035`).
2. The same test gives the same result on a machine set to another zone and without time zone files
   (`RKA-036`, `RKA-037`).

## J9 Open an untrusted document

1. A document over `document_bytes`, or with lists nested deeper than `markdown_nesting`: `limit_exceeded`
   with that name, before parsing (`RKA-056`).
2. A `javascript:` link is plain text; an `https:` link, a relative link and a `#` anchor become events of
   their kinds (`RKA-057`).
3. An image without a resolver: a placeholder (`RKA-058`). A resolved image whose header declares more
   than `image_pixels`: `limit_exceeded` before decoding (`RKA-056`).
4. A `rune-chart` block with an unknown field: `invalid_block` with its path, the source is shown
   (`RKA-044`).
5. Two documents use different block renderers (`RKA-043`); Markdown and Mermaid come from Rune Kit
   (`RKA-042`).
6. Export the text `=1+1`, the integer -5 and the float -1.5 as CSV: `'=1+1`, `-5` and `-1.5`, lines end
   in CRLF; with `neutralize_formulas` off, `=1+1` (`RKA-059`).
7. No error text contains document content (`RKA-060`).

## J10 Use a chart by keyboard

1. Focus the chart: role, name and summary are in the accessibility tree (`RKA-045`).
2. Move to the next point: it is announced (`RKA-045`).
3. Open the table: its values equal the chart's (`RKA-046`).
4. Replace the message set with German texts (`RKA-041`).
5. Replace `ChartTokens` through the `Kit` (`RKA-038`). Replace `Design` too: the distances and corners of the grid, the
   chart and the forms change together (`RKA-092`).

## J11 Hand over to a theme

1. A theme crate depends on the crate by tag with the feature `stories` and lists the stories
   (`RKA-063`, `RKA-054`).
2. It renders `grid.basic.selection` with its own `Kit` (`RKA-063`).
3. In this repository, the same story passes in neutral light, neutral dark and the test `Kit`; an
   overridden token is used, a derived one follows the base `Kit`, and selection survives a theme change
   (`RKA-073`).
4. After E1, renaming a token field is listed as a breaking change (`RKA-064`).

## J12 Accept a release

1. `docs/performance.md` names the reference desktop (`RKA-048`).
2. Run the workloads: each 95th percentile is at most 16.7 ms; the record has all fields of `RKA-070`,
   and `chart-history` is recorded without a target (`RKA-047`, `RKA-070`).
3. With 100 times more rows, the number of built elements is the same (`RKA-049`).
4. Headless tests and stories exist for each view (`RKA-052`).
5. The crate builds for every target of the compatibility record and the headless tests pass; native
   inspections that were made are recorded (`RKA-079`, `RKA-053`).

## J13 Set up a development build

1. Build the tests with all features from a clean target directory: Linux links with `lld`, and the
   build finishes within `build_budget` (`RKA-078`, `RKA-080`).
2. Change one test file and build again: the rebuild finishes within `build_budget` (`RKA-080`).
3. The dependency tree has Rune without its default features, and `docs/performance.md` records both
   times with the machine and the revision (`RKA-076`, `RKA-080`).

## J14 Motion, locale, linking, capture and pending items

1. With reduced motion set in Rune's frame context, opening a group in the grid moves its rows in the
   same frame (`RKA-081`).
2. With a German `Locale` supplied by the test, "1.234,5" parses to 1234.5 and "1,2,3" gives
   `invalid_number` (`RKA-082`).
3. Two charts share one `LinkContext`: zooming one changes the viewport of both, and one event of the
   context is reported (`RKA-083`).
4. Export a chart as PNG headless: the pixels come from `Runtime::paint_subtree_at_scale`, and the
   capability matrix lists the targets (`RKA-084`).
5. The host marks a task as pending: it is drawn with the paint role `pending` until the host clears the
   mark (`RKA-085`).

## J15 Add scenes without touching the rest

1. Build a host with `data-grid`, `charts-core` and `planning`: no companion, physics or engine package is in
   `cargo tree` (`RKA-086`).
2. Build a program with only `rune-kit-extended-sim`: no Rune package is in `cargo tree`; a physics package
   appears only with its feature (`RKA-087`).
3. Put a scene view beside a grid with one `LinkContext`: selecting an object selects its row, and one event
   is reported (`RKA-088`).
4. Open and close the scene 100 times: one GPU device and one window exist (`RKA-089`).
5. Start with Rune's CPU renderer: a 3D scene shows its message and object list, a 2D scene is
   drawn, and the grid works (`RKA-090`).
6. Search all manifests for a WebGL feature: none is found (`RKA-091`).

## J16 Choose a color theme

1. Build a host with `data-grid` and `charts-core`: no theme name is in the program (`RKA-007`, `RKA-093`).
2. Add the feature `themes`, take the `Kit` of a theme and draw the grid and a chart with it: both follow, and no
   dependency was added (`RKA-008`, `RKA-074`, `RKA-093`).

## J17 Choose the projectious.work theme

1. Build a host with `data-grid` and `charts-core`: `cargo tree` holds no `rune-theme-projectious` (`RKA-008`, `RKA-074`).
2. Add the feature `theme-projectious`: the tree holds it once, and one source revision of the Rune crates (`RKA-009`,
   `RKA-094`, `RKA-095`).
3. Take the `Kit` of the theme and draw the grid and a chart with it: both have the values of the brand (`RKA-094`).
4. Point the dependency to a version of the theme that depends on this crate: the gate fails (`RKA-095`).
5. Open the folder of the examples taken from Rune and from the theme's kitchen sink: licenses, revisions and changes are there (`RKA-096`).

## J18 Build the new areas side by side

1. Build a host with the feature `maps` only: no module of editors, schedules or operations is compiled (`RKA-007`, `RKA-008`).
2. Replace one text of a new module: all others keep their default (`RKA-097`).
3. Zoom a chart with two fingers and with the wheel: both report the same change of the viewport (`RKA-098`).
4. Give a table 360 points in a wide window: it takes its narrow layout (`RKA-099`).
5. Run `cargo xtask platform`: the type checks for iOS and Android are among its steps and pass (`RKA-100`).
6. Connect the SQLite adapter and filter for the text `'; DROP TABLE x`: the table still exists, and a column that the host did not
   name is refused (`RKA-102`).
7. Let the server refuse the credentials: neither the error nor its debug text contains them (`RKA-101`).

## J19 Turn on one part

1. Build a host with `kanban-board` only: no form, chart or editor is compiled (`RKA-007`, `RKA-008`).
2. Run `cargo xtask fitness feature-matrix`: each feature compiles alone and together with export, formulas and storage (`RKA-104`).
3. Add a feature to `Cargo.toml` that neither an area nor the page for hosts names: the test of the feature list fails (`RKA-103`).

## Verification

A requirement stands at the first journey that shows it.

| Requirements | Method | Proof |
|---|---|---|
| `RKA-003`, `RKA-004`, `RKA-007`, `RKA-008`, `RKA-068`, `RKA-010`, `RKA-072` | test | journey J1 |
| `RKA-005`, `RKA-006`, `RKA-074`, `RKA-076`, `RKA-077`, `RKA-061`, `RKA-062`, `RKA-027`, `RKA-039`, `RKA-050`, `RKA-051`, `RKA-069`, `RKA-055` | test | journey J2 |
| `RKA-001`, `RKA-002`, `RKA-009`, `RKA-011`, `RKA-012`, `RKA-013`, `RKA-071`, `RKA-075`, `RKA-054` | test | journey J3 |
| `RKA-014`, `RKA-065`, `RKA-015`, `RKA-016`, `RKA-017` | test | journey J4 |
| `RKA-018`, `RKA-019`, `RKA-020`, `RKA-021`, `RKA-022`, `RKA-066` | test | journey J5 |
| `RKA-023`, `RKA-024`, `RKA-025`, `RKA-026`, `RKA-067` | test | journey J6 |
| `RKA-028`, `RKA-029`, `RKA-030`, `RKA-031`, `RKA-032`, `RKA-033`, `RKA-034`, `RKA-040` | test | journey J7 |
| `RKA-035`, `RKA-036`, `RKA-037` | test | journey J8 |
| `RKA-042`, `RKA-043`, `RKA-044`, `RKA-056`, `RKA-057`, `RKA-058`, `RKA-059`, `RKA-060` | test | journey J9 |
| `RKA-038`, `RKA-092`, `RKA-041`, `RKA-045`, `RKA-046` | test | journey J10 |
| `RKA-063`, `RKA-064`, `RKA-073` | test | journey J11 |
| `RKA-047`, `RKA-048`, `RKA-049`, `RKA-070`, `RKA-052`, `RKA-053`, `RKA-079` | test | journey J12 |
| `RKA-078`, `RKA-080` | test | journey J13 |
| `RKA-081`, `RKA-082`, `RKA-083`, `RKA-084`, `RKA-085` | test | journey J14 |
| `RKA-086`, `RKA-087`, `RKA-088`, `RKA-089`, `RKA-090`, `RKA-091` | test | journey J15 |
| `RKA-093` | test | journey J16 |
| `RKA-094`, `RKA-095`, `RKA-096` | test | journey J17 |
| `RKA-097`, `RKA-098`, `RKA-099`, `RKA-100`, `RKA-101`, `RKA-102` | test | journey J18 |
| `RKA-103`, `RKA-104` | test | journey J19 |
| `RKA-195`, `RKA-196` | inspection | review of the components, and the fitness rules on network and time |
