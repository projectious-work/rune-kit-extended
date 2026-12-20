# rune-kit-extended-architecture: acceptance journeys (architecture, v1)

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
5. Add a theme crate as a development dependency: the gate fails (`RKA-074`).
6. Change the Rune revision in the manifest only: the compatibility check fails (`RKA-061`).
7. Add a public token field without a contract entry, or a matrix path that does not exist: the gate
   fails (`RKA-062`, `RKA-069`).
8. Turn on Rune's default features or dependency debug information: the gate fails (`RKA-076`, `RKA-077`).

## J3 Upgrade Rune

1. Set a new revision: the lock file holds one Rune source (`RKA-009`).
2. Fix the build: the model layer is unchanged; drawing changes are in `view.render` (`RKA-006`,
   `RKA-001`).
3. No hidden Rune item is used; a missing one is in the inventory, with a program that reproduces it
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

1. Draw 100,000 samples 800 points wide: drawn elements stay within a fixed multiple of 800, and a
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

1. A document over `document_bytes`: `limit_exceeded` with that name, before parsing (`RKA-056`).
2. A `javascript:` link is plain text; an `https:` link becomes an event (`RKA-057`).
3. An image without a resolver: a placeholder (`RKA-058`).
4. A `rune-chart` block with an unknown field: `invalid_block` with its path, the source is shown
   (`RKA-044`).
5. Two documents use different block renderers (`RKA-043`); Markdown and Mermaid come from Rune Kit
   (`RKA-042`).
6. Export the text `=1+1` and the integer -5 as CSV: `'=1+1` and `-5` (`RKA-059`).
7. No error text contains document content (`RKA-060`).

## J10 Use a chart by keyboard

1. Focus the chart: role, name and summary are in the accessibility tree (`RKA-045`).
2. Move to the next point: it is announced (`RKA-045`).
3. Open the table: its values equal the chart's (`RKA-046`).
4. Replace the message set with German texts (`RKA-041`).
5. Replace `ChartTokens` through the `Kit` (`RKA-038`).

## J11 Hand over to a theme

1. A theme crate depends on the crate by tag with the feature `stories` and lists the stories
   (`RKA-063`, `RKA-054`).
2. It renders `grid.basic.selection` with its own `Kit` (`RKA-063`).
3. In this repository, the same story passes in neutral light, neutral dark and the test `Kit`; an
   overridden token is used, a derived one follows the base `Kit`, and selection survives a theme change
   (`RKA-073`).
4. After M1, renaming a token field is listed as a breaking change (`RKA-064`).

## J12 Accept a release

1. `docs/performance.md` names the reference desktop (`RKA-048`).
2. Run the workloads: each 95th percentile is at most 16.7 ms; the record has all fields of `RKA-070`,
   and `chart-history` is recorded without a target (`RKA-047`, `RKA-070`).
3. With 100 times more rows, the number of built elements is the same (`RKA-049`).
4. Headless tests and stories exist for each view (`RKA-052`).
5. Native inspection of each configuration in the compatibility record is recorded (`RKA-053`).

## J13 Set up a development build

1. Start the development container: Cargo's target directory is on a persistent volume, not in the folder
   shared with the host (`RKA-079`).
2. Build the tests with all features from a clean target directory: Linux links with `lld`, and the
   build finishes within `build_budget` (`RKA-078`, `RKA-080`).
3. Change one test file and build again: the rebuild finishes within `build_budget` (`RKA-080`).
4. Rebuild the container and build again: Rune is not compiled again (`RKA-079`).
5. The dependency tree has Rune without its default features, and `docs/performance.md` records both
   times with the machine and the revision (`RKA-076`, `RKA-080`).
