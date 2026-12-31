# rune-kit-extended: acceptance journeys (concept, v5)

Each journey is observable; the cited requirements make it testable.

## J1 A developer adds one capability

1. Add the library with only the data grid selected (`RKE-003`, `RKE-004`).
2. Build the example with a neutral `Kit`: the grid is complete in light and dark (`RKE-012`).
3. Inspect the dependency list: no WebView or JavaScript runtime (`RKE-006`).

## J2 A theme author applies a brand

1. Read the token contract: each chart token has purpose, type, unit, derivation, states and the
   behavior when omitted (`RKE-068`).
2. Read the compatibility record and pin the same Rune revision (`RKE-069`).
3. Override one chart token: the chart uses it, and host code is unchanged (`RKE-013`).
4. Render the published stories in the theme's own gallery with its own `Kit` (`RKE-070`).
5. Search the library, except the optional color themes and the module of the projectious.work theme, for brand names and
   values: none are found. Its dependency tree, examples included, holds no theme package but `rune-theme-projectious`,
   and that of a host that does not select it holds none (`RKE-008`, `RKE-055`).
6. A later release renames a token: the changelog lists it with a migration note (`RKE-071`).

## J3 An analyst explores data

1. Select a row, sort by two columns and filter: the same row stays selected (`RKE-026`, `RKE-027`).
2. Freeze the first column and page through the data (`RKE-027`).
3. Edit a date cell with the date editor, then paste a block of cells: the host receives one change
   for each (`RKE-059`).
4. Group and total a decimal column: the total is exact (`RKE-028`, `RKE-030`).
5. Change the filter while data loads: the late answer to the old filter is not shown (`RKE-031`).
6. Export the result: a cell starting with `=` is neutralized (`RKE-032`, `RKE-054`).
7. Store the view configuration and restore it later (`RKE-029`).
8. Use the host's own filter operator and cell formatter (`RKE-061`).

## J4 A person reads a chart without a mouse

1. Focus the chart: the summary is announced (`RKE-017`, `RKE-037`).
2. Move through the values by keyboard and open them as a table (`RKE-016`, `RKE-037`).
3. Meet a gap in the data: it is named as missing, not as zero (`RKE-034`).
4. Zoom in; new data arrives; the viewport does not move (`RKE-035`, `RKE-036`).
5. Export the data as CSV and the picture as PNG, SVG or PDF (`RKE-060`).
6. Tell the candles and the average line in the same plot apart in grayscale (`RKE-018`, `RKE-033`).

## J5 A planner moves a task

1. Open a plan across a daylight-saving change: dates and durations are correct (`RKE-038`,
   `RKE-039`).
2. Drag a task: a preview appears. On release the host receives one proposal (`RKE-040`, `RKE-014`).
3. The host rejects it: the task returns to its place (`RKE-015`).
4. Repeat with the keyboard (`RKE-016`).
5. Load a plan with a dependency cycle: its tasks are reported (`RKE-042`).
6. Open the same plan as a roadmap (`RKE-041`).
7. Link two tasks start-to-start with a lag of two days over a weekend: the work calendar skips the
   weekend (`RKE-062`, `RKE-064`).
8. Assign a person at half capacity to two overlapping tasks: shown as overlap, not over-allocation;
   at full capacity, as over-allocation (`RKE-063`).

## J6 A reader opens an untrusted document

1. Open a document with a script tag: nothing runs (`RKE-051`).
2. It refers to a remote image: no request is made (`RKE-050`, `RKE-053`).
3. Activate a link: the host receives the target (`RKE-052`).
4. Meet an invalid chart block: the reason and its source are shown (`RKE-045`).
5. Search the document and zoom a diagram (`RKE-043`, `RKE-044`).
6. Copy its text and its source (`RKE-066`).
7. Edit the document beside its preview, and undo through the host (`RKE-065`).

## J7 A developer handles bad input

1. Pass an empty data set: the empty state appears (`RKE-020`).
2. Pass an infinite value and a duplicate row identity: typed errors are returned, no panic
   (`RKE-021`).
3. Replace the supplied texts with another language (`RKE-022`).
4. Turn on reduced motion: nothing slides or grows (`RKE-019`).

## J8 A developer builds a form

1. Change a field and leave it: it is marked touched and changed (`RKE-023`).
2. A start date after the end date produces a cross-field error (`RKE-023`).
3. Reset one property in the inspector (`RKE-024`).
4. Find and run a command in the palette (`RKE-025`).
5. Pick items from a tree, move them to a second list, add tags, and drop a file: the host receives
   the file reference and reads it (`RKE-058`).
6. Enter 1.234,5 with a German locale: the value is 1234.5 (`RKE-058`).

## J9 A developer upgrades

1. Read the release notes: they name the version and its Rune revision (`RKE-049`).
2. Check the documentation: every capability shown as available has an example (`RKE-047`).
3. Build for each platform configuration in the compatibility record, including the web, and run the
   headless tests; mobile is listed as investigated (`RKE-046`, `RKE-069`).
4. Load the large examples: interaction stays fluent (`RKE-048`).
5. Review the capability matrix: each entry says reuse, extend or new, its status, and links to
   source, example and tests (`RKE-005`, `RKE-072`).

## J10 A developer builds a workbench

1. Arrange a grid, a chart and a plan in resizable dashboard panels (`RKE-067`).
2. Filter in the grid: the chart and the plan show the same subset; select a row: both highlight it
   (`RKE-067`).

## J11 A planner follows a simulated warehouse

1. Open a workbench with a 3D scene, a grid, a chart and a plan. Orbit the scene by pointer and by keyboard
   (`RKE-074`).
2. Select a vehicle in the scene: its grid row, chart series and task are highlighted. Select another row:
   the scene follows (`RKE-075`).
3. Run, pause, step once and speed up. All views show the same simulated time (`RKE-078`, `RKE-080`).
4. Replay the run from its seed and commands: the snapshots are equal (`RKE-078`).
5. Walk the object list with a screen reader (`RKE-076`).
6. Open it in a browser without WebGPU: the scene says it cannot be drawn and shows the list; grid, chart
   and plan work (`RKE-077`, `RKE-006`).

## J12 A developer runs a simulation on a server

1. Build a program with the simulation only: no Rune package is in its dependency tree (`RKE-079`).
2. Add rigid bodies: only then does a physics package appear (`RKE-081`).
3. Build a host with only grid, charts and planning: no scene, simulation or physics package appears
   (`RKE-082`).

## J13 A user chooses a color theme

1. The developer selects the color themes and offers their list. The application still starts in the neutral look
   (`RKE-083`).
2. The user chooses Tokyo Night: grid, charts and plan change together; their distances and fonts do not
   (`RKE-084`), and all texts stay legible (`RKE-085`).
3. The developer reads the notice: source, copyright and license of Tokyo Night are named (`RKE-086`).
4. The developer removes the selection: the names of the themes are no longer in the program (`RKE-083`).

## J14 A user chooses the projectious.work theme

1. The developer selects the theme and offers it beside the neutral look, which the application still starts with
   (`RKE-087`).
2. The user chooses it: buttons, grid, charts and plan take the colors, fonts and distances of the brand together, and all
   texts stay legible (`RKE-087`, `RKE-089`).
3. The theme releases other values and the developer updates it: the components follow, without a change of values in this
   product (`RKE-088`).
4. The developer removes the selection: the package is no longer in the dependency tree (`RKE-055`, `RKE-087`).

## J15 A reviewer compares standard and extended components

1. Open the gallery: it lists the components of this product, each marked and with what it adds to Rune, and Rune's standard
   components without a mark (`RKE-090`).
2. Choose the projectious.work theme and open "Buttons" and "Core charts": both are drawn in it (`RKE-087`, `RKE-090`).

## J16 A person works on a phone

1. Open the gallery on a phone: the pages stand below each other, the navigation is at the bottom, and nothing lies under the
   edge of the display or the keyboard (`RKE-093`, `RKE-094`).
2. Zoom a chart with two fingers and hold a finger on a point: its values appear (`RKE-091`).
3. Move a task and sort a table with a finger only; no control is too small to hit (`RKE-091`, `RKE-092`).
4. Ask the phone for reduced motion: panels open and close without movement (`RKE-115`).

## J17 A clerk works in tables and forms

1. Open an order in place, filter with "or", and keep the view under a name (`RKE-098`).
2. Fill a range and run an action on 40 rows: the count is shown before (`RKE-098`).
3. Fill in an invoice with repeated lines, a date and a signature, in German (`RKE-095`, `RKE-097`).
4. Print the list, and read a comment in the notification center (`RKE-096`, `RKE-113`).

## J18 An analyst builds a chart

1. Choose fields of a table: a stacked bar chart appears (`RKE-099`, `RKE-100`).
2. Add a note, then show the same values on a map without a network connection (`RKE-100`, `RKE-107`).
3. Choose a year in the overview below a long series; the trend line follows (`RKE-114`).

## J19 A planner books people

1. Book a person twice in one hour: the overlap is marked (`RKE-101`).
2. Set a deadline that a task misses: the view shows it and moves nothing (`RKE-102`).
3. Hand the plan to MS Project: what it cannot hold is listed (`RKE-103`).

## J20 An operator follows a system

1. Open the topology: a group shows a failed member; its log lines arrive below (`RKE-104`, `RKE-109`).
2. Ask the assistant and open a source of its answer (`RKE-108`).
3. Drag the log into a tab and a floating area (`RKE-110`).

## J21 An author writes a report

1. Write with blocks, a table and a mention; hand it out as Markdown and read it back unchanged (`RKE-105`).
2. Choose an image in the file manager and crop it (`RKE-106`).

## J22 A developer connects data and a model

1. Add the SQLite adapter: only then does its package appear in the dependency tree (`RKE-112`).
2. Load a glTF model and measure a distance in it (`RKE-111`).

## J23 A teacher prepares a lesson

1. Write a text with a formula, see it while typing, and refer to it by its number (`RKE-118`).
2. Describe an automaton and a circuit in a few lines; both arrange themselves, and each part has a name (`RKE-117`).
3. Read a chess game, a reaction and a song from their usual text; a mistake is told with its place (`RKE-119`).
4. Put notes, a chart and a picture on a canvas, connect them, store it and open it again (`RKE-116`).
5. Write the text together with a colleague: each sees where the other is, and no word of either is lost (`RKE-120`).

`RKE-001`, `RKE-002`, `RKE-007`, `RKE-009` to `RKE-011`, `RKE-056`, `RKE-057` and `RKE-073` are checked by
review of the scope.

## Verification

A requirement stands at the first journey that shows it.

| Requirements | Method | Proof |
|---|---|---|
| `RKE-003`, `RKE-004`, `RKE-006`, `RKE-012` | test | journey J1 |
| `RKE-008`, `RKE-055`, `RKE-013`, `RKE-068`, `RKE-069`, `RKE-070`, `RKE-071` | test | journey J2 |
| `RKE-061`, `RKE-026`, `RKE-027`, `RKE-059`, `RKE-028`, `RKE-029`, `RKE-030`, `RKE-031`, `RKE-032`, `RKE-054` | test | journey J3 |
| `RKE-016`, `RKE-017`, `RKE-018`, `RKE-033`, `RKE-034`, `RKE-035`, `RKE-036`, `RKE-037`, `RKE-060` | test | journey J4 |
| `RKE-014`, `RKE-015`, `RKE-038`, `RKE-039`, `RKE-040`, `RKE-041`, `RKE-042`, `RKE-062`, `RKE-063`, `RKE-064` | test | journey J5 |
| `RKE-043`, `RKE-044`, `RKE-045`, `RKE-065`, `RKE-066`, `RKE-050`, `RKE-051`, `RKE-052`, `RKE-053` | test | journey J6 |
| `RKE-019`, `RKE-020`, `RKE-021`, `RKE-022` | test | journey J7 |
| `RKE-023`, `RKE-024`, `RKE-025`, `RKE-058` | test | journey J8 |
| `RKE-005`, `RKE-046`, `RKE-047`, `RKE-048`, `RKE-049`, `RKE-072` | test | journey J9 |
| `RKE-067` | test | journey J10 |
| `RKE-074`, `RKE-075`, `RKE-076`, `RKE-077`, `RKE-078`, `RKE-080` | test | journey J11 |
| `RKE-079`, `RKE-081`, `RKE-082` | test | journey J12 |
| `RKE-083`, `RKE-084`, `RKE-085`, `RKE-086` | test | journey J13 |
| `RKE-087`, `RKE-088`, `RKE-089` | test | journey J14 |
| `RKE-090` | test | journey J15 |
| `RKE-091`, `RKE-092`, `RKE-093`, `RKE-094`, `RKE-115` | test | journey J16 |
| `RKE-095`, `RKE-096`, `RKE-097`, `RKE-098`, `RKE-113` | test | journey J17 |
| `RKE-099`, `RKE-100`, `RKE-107`, `RKE-114` | test | journey J18 |
| `RKE-101`, `RKE-102`, `RKE-103` | test | journey J19 |
| `RKE-104`, `RKE-108`, `RKE-109`, `RKE-110` | test | journey J20 |
| `RKE-105`, `RKE-106` | test | journey J21 |
| `RKE-111`, `RKE-112` | test | journey J22 |
| `RKE-116`, `RKE-117`, `RKE-118`, `RKE-119`, `RKE-120` | test | journey J23 |
| `RKE-001`, `RKE-002`, `RKE-007`, `RKE-009`, `RKE-010`, `RKE-011`, `RKE-056`, `RKE-057`, `RKE-073` | inspection | review of the scope |
