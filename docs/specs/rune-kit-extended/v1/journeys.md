# rune-kit-extended: acceptance journeys (concept, v1)

Each journey is observable; the cited requirements make it testable.

## J1 A developer adds one capability

1. Add the library with only the data grid selected (`RKE-003`, `RKE-004`).
2. Build the example with a neutral `Kit`: the grid is complete in light and dark (`RKE-012`).
3. Inspect the dependency list: no WebView or JavaScript runtime (`RKE-006`).

## J2 A theme author applies a brand

1. Override one chart token: the chart uses it, and host code is unchanged (`RKE-013`).
2. Search the library for brand names and values: none are found (`RKE-008`).

## J3 An analyst explores data

1. Select a row, sort by two columns and filter: the same row stays selected (`RKE-026`, `RKE-027`).
2. Group and total a decimal column: the total is exact (`RKE-028`, `RKE-030`).
3. Change the filter while data loads: the late answer to the old filter is not shown (`RKE-031`).
4. Export the result: a cell starting with `=` is neutralized (`RKE-032`, `RKE-054`).
5. Store the view configuration and restore it later (`RKE-029`).

## J4 A person reads a chart without a mouse

1. Focus the chart: the summary is announced (`RKE-017`, `RKE-037`).
2. Move through the values by keyboard and open them as a table (`RKE-016`, `RKE-037`).
3. Meet a gap in the data: it is named as missing, not as zero (`RKE-034`).
4. Zoom in; new data arrives; the viewport does not move (`RKE-035`, `RKE-036`).
5. Tell the candles and the average line in the same plot apart in grayscale (`RKE-018`, `RKE-033`).

## J5 A planner moves a task

1. Open a plan across a daylight-saving change: dates and durations are correct (`RKE-038`,
   `RKE-039`).
2. Drag a task: a preview appears. On release the host receives one proposal (`RKE-040`, `RKE-014`).
3. The host rejects it: the task returns to its place (`RKE-015`).
4. Repeat with the keyboard (`RKE-016`).
5. Load a plan with a dependency cycle: its tasks are reported (`RKE-042`).
6. Open the same plan as a roadmap (`RKE-041`).

## J6 A reader opens an untrusted document

1. Open a document with a script tag: nothing runs (`RKE-051`).
2. It refers to a remote image: no request is made (`RKE-050`, `RKE-053`).
3. Activate a link: the host receives the target (`RKE-052`).
4. Meet an invalid chart block: the reason and its source are shown (`RKE-045`).
5. Search the document and zoom a diagram (`RKE-043`, `RKE-044`).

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

## J9 A developer upgrades

1. Read the release notes: they name the version and its Rune revision (`RKE-049`).
2. Check the documentation: every capability shown as available has an example (`RKE-047`).
3. Run the gallery on each tier 1 platform and start the web example (`RKE-046`).
4. Load the large examples: interaction stays fluent (`RKE-048`).
5. Review the capability inventory: each entry says reuse, extend or add (`RKE-005`).

`RKE-001`, `RKE-002`, `RKE-007` and `RKE-009` to `RKE-011` are checked by review of the scope.
