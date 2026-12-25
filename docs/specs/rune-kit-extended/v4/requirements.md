# rune-kit-extended: requirements (concept, v4)

Normative, *EARS* style. IDs `RKE-NNN` are unique in this slug and never reused. Terms:

- **Host**: the application that uses the library.
- **View**: a component that draws data and reports user actions.
- **Model**: data and rules that work without a window.
- **Event**: a typed value with which a view reports an action or a proposed change.
- **Rune**: the upstream UI framework with its crates `rune`, `rune-headless` and `rune-kit`.
- **Scene**: a two- or three-dimensional world of objects, seen through a camera.
- **Simulation**: a model that advances in steps of simulated time.
- **Color theme**: a named set of colors for the whole user interface, without fonts, spacing or images.
- **Brand theme**: the look of one organization, such as `rune-theme-projectious`.

## Problem

- **RKE-001** The product SHALL give Rune developers the data-intensive components that Rune Kit
  does not provide: data analysis in grids, charts with continuous scales, planning views, document
  views and the form and navigation patterns around them.

## Users

- **RKE-002** The product SHALL serve three user groups: application developers who use the
  components; theme authors who style them; and, through both, the people who use the resulting
  applications, including people who use a keyboard or assistive technology only.

## Scope

- **RKE-003** The product SHALL be a set of Rust libraries from one repository, with examples and
  documentation, licensed under MIT.
- **RKE-004** The product SHALL consist of nine capability areas, each selectable on its own: forms
  and patterns, data grid, charts, planning, documents, diagrams and graphs, workbench layouts, scenes,
  and simulation.
- **RKE-005** The product SHALL use a Rune component where one meets the requirement, and SHALL
  record for each capability whether it reuses, extends or adds to Rune.
- **RKE-006** The product SHALL render through Rune. On the desktop it SHALL NOT need a WebView, a
  browser DOM or a JavaScript runtime. In a browser it SHALL use only Rune's WebAssembly target, which
  draws with WebGPU, or with Rune's CPU renderer where WebGPU is missing.

## Non-goals

- **RKE-007** The product SHALL NOT fork or replace Rune or Rune Kit.
- **RKE-008** The product SHALL NOT contain a brand: no brand name, logo, brand font or brand color
  value in library code or defaults. The only exceptions are the optional color themes of `RKE-083` and the name of
  the theme of `RKE-087`; the values of that theme stay in its own package.
- **RKE-055** The product, its examples and its development tools SHALL NOT depend on any package that
  holds a theme, except on `rune-theme-projectious` for `RKE-087`. For a host this dependency SHALL be optional and off by
  default. The product SHALL NOT depend on a package that depends on the product.
- **RKE-009** The product SHALL NOT provide a database, a file transport, a network client, user
  accounts, or storage of host data.
- **RKE-010** The product SHALL NOT be a complete spreadsheet or project management application. It
  SHALL NOT provide a spreadsheet formula engine or an automatic project scheduler in this concept
  version.
- **RKE-056** The product SHALL NOT contain business logic of a particular application.
- **RKE-073** The product SHALL NOT be a game engine with its own editor, asset store or window loop, and
  SHALL NOT claim engineering accuracy for a simulation. The host names and validates its solver.
- **RKE-057** The first release SHALL NOT be required to match all capabilities of the reference
  products; the capability matrix (`RKE-072`) shows what is available.
- **RKE-011** The product SHALL NOT copy code, assets or the visual identity of the products used as
  functional references.

## Product capabilities: all components

- **RKE-012** When a host uses a component without a theme, the component SHALL be complete and
  legible in light and dark appearance, with values derived from the host's Rune `Kit`. Legible means
  a contrast ratio of at least 4.5:1 for text, and 3:1 for large text and non-text elements, against
  their background (WCAG 2.2 level AA).
- **RKE-013** When a theme overrides the product's design tokens, every component SHALL use the
  overriding values without changes to host code.
- **RKE-014** The host SHALL own all application data, persistence, authorization and undo history.
  A view SHALL report a change as an event and SHALL NOT change host data itself.
- **RKE-015** When the host rejects a proposed change, the view SHALL show the host's unchanged data.
- **RKE-016** Every pointer action SHALL have a keyboard equivalent.
- **RKE-017** Every interactive element SHALL expose an accessible name, role and state through
  Rune's accessibility tree.
- **RKE-018** Information SHALL NOT be conveyed by color alone.
- **RKE-019** While the environment requests reduced motion, components SHALL NOT animate position
  or size.
- **RKE-020** Where a component shows data, it SHALL define its empty, loading and error states.
- **RKE-021** If input data is invalid, then the component SHALL report a typed error or show a
  described error state. It SHALL NOT panic and SHALL NOT draw the invalid value as if it were valid.
- **RKE-022** All user-visible text that the product supplies SHALL be replaceable by the host.
- **RKE-061** The host SHALL be able to add its own cell editors, filters, formatters, chart marks,
  tooltips, decorations and data providers.

## Product capabilities: forms and patterns

- **RKE-023** The product SHALL provide a form model with touched and changed state, conditional
  fields, cross-field validation and asynchronous validation.
- **RKE-024** The product SHALL provide a property inspector with nested groups, reset to default and
  invalid-value display.
- **RKE-025** The product SHALL provide pagination, breadcrumbs, a stepper, a command palette, and
  presets for empty, loading, error and no-result states.
- **RKE-058** The product SHALL provide hierarchical selection, transfer lists, tag input, a file drop
  zone whose file access the host performs, and number input that follows the user's locale.

## Product capabilities: data grid

- **RKE-026** Rows and columns SHALL have stable identities. When data is sorted, filtered or
  replaced, selection SHALL follow the row identity, not the visual position.
- **RKE-027** The grid SHALL support sorting by several columns, filters per column and across
  columns, visibility, order, width and freezing of columns, and paged or continuous loading.
- **RKE-059** The grid SHALL let the host render cells and choose typed editors per column. It SHALL
  report each edit and each paste as one change.
- **RKE-028** The grid SHALL keep integer and decimal values exact from input to display, sorting,
  aggregation and export.
- **RKE-029** The view configuration SHALL be storable by the host separately from the data.
- **RKE-030** The grid SHALL support facets with counts, grouping and aggregates.
- **RKE-031** Where data comes from a host-supplied provider, the grid SHALL request it in parts and
  SHALL ignore answers to requests that are no longer current.
- **RKE-032** The grid SHALL export the visible or selected data as CSV and TSV.

## Product capabilities: charts

- **RKE-033** Charts SHALL share one engine with linear, logarithmic, temporal and categorical
  scales, and SHALL combine lines, areas, bars, points and candlesticks in one plot.
- **RKE-034** Charts SHALL distinguish a missing value from zero and SHALL NOT interpolate missing
  values unless the host asks for it.
- **RKE-035** Charts SHALL support tooltips, crosshair, zoom, pan, range selection and a viewport
  shared between charts.
- **RKE-036** When data is appended, a chart SHALL keep the user's viewport unless it follows the
  latest data.
- **RKE-037** Every chart SHALL provide a text summary and access to its values by keyboard and as a
  table.
- **RKE-060** A chart SHALL export its data as CSV and, where Rune can capture it, its picture as PNG.

## Product capabilities: planning

- **RKE-038** The product SHALL show tasks as a hierarchy beside a calendar-time axis, with progress,
  milestones, dependencies and baselines.
- **RKE-039** Planning SHALL distinguish dates from instants, and SHALL give correct positions and
  durations across daylight-saving changes, leap years and month boundaries.
- **RKE-040** When a user moves or resizes a task, the view SHALL show a preview and then propose one
  change that the host accepts or rejects.
- **RKE-041** The product SHALL provide roadmap, calendar and resource views on the same planning
  model.
- **RKE-042** If task dependencies form a cycle, then the product SHALL report the tasks in it.
- **RKE-062** Dependencies SHALL support the types finish-to-start, start-to-start, finish-to-finish
  and start-to-finish, each with a lag.
- **RKE-063** Resource allocations SHALL state their unit. Planning SHALL distinguish hours of work
  from a share of capacity, and bars that only overlap from a resource that is over-allocated.
- **RKE-064** Planning SHALL apply work calendars with the non-working days and hours that the host
  defines.

## Product capabilities: documents, diagrams and graphs

- **RKE-043** The product SHALL show Markdown documents with outline, search, selection, copy and
  link handling, using Rune's Markdown renderer.
- **RKE-044** The product SHALL show Mermaid diagrams, using Rune's renderer, with zoom, pan and fit.
- **RKE-045** Where the host enables it, a document SHALL embed charts and plans from validated data
  blocks. If a block is invalid, then the document SHALL show the reason and the block's source in
  its place.
- **RKE-065** The product SHALL provide a Markdown editor with a preview beside it. The host SHALL own
  its undo history.
- **RKE-066** A user SHALL be able to copy a document's text and source.

## Product capabilities: workbench layouts

- **RKE-067** The product SHALL provide dashboard layouts with resizable panels that share a filter
  and a selection, and application layouts built on Rune Kit's dock and shell components.

## Product capabilities: scenes

- **RKE-074** The product SHALL show 2D and 3D scenes that the host supplies, inside a normal layout beside
  grids, charts and plans, with camera control by pointer and keyboard.
- **RKE-075** Scene objects SHALL have stable identities. Selecting one SHALL work like selecting a row or
  a task, so that a scene, a grid, a chart and a plan can share one selection.
- **RKE-076** Every scene SHALL offer its objects as an accessible list with name and state.
- **RKE-077** If a scene cannot be drawn on a device, then the view SHALL say so and show the object list.
  The rest of the application SHALL keep working.

## Product capabilities: simulation

- **RKE-078** The product SHALL provide a simulation clock with fixed steps, pause, single step, speed,
  and replay from a seed and a recorded list of commands. A replay with the same build on the same platform
  SHALL give equal snapshots at every step.
- **RKE-079** A simulation SHALL run without a window, a GPU and Rune.
- **RKE-080** A simulation SHALL publish read-only snapshots with simulated time. Scenes, grids, charts and
  plans SHALL read the same snapshot.
- **RKE-081** The product SHALL offer rigid-body physics, collision queries and the building blocks of games
  (input actions, sprites, animation, sound events, a heads-up display, and saved state that the host
  stores) as options, each selectable on its own.

## Product qualities

- **RKE-082** A host that does not select scenes or simulation SHALL get none of their dependencies, and
  no change in the behavior, build or public interface of the other areas.
- **RKE-046** The product SHALL support macOS, Windows and Linux desktops and desktop browsers through
  WebAssembly, in the configurations that the compatibility record lists. A configuration SHALL count
  as supported when the product builds for it and its headless tests pass. Mobile platforms SHALL NOT be
  described as supported until tests show it.
- **RKE-047** A capability SHALL be described as available only when a maintained example shows it and
  its tests pass.
- **RKE-048** Interaction SHALL stay fluent with 100,000 grid rows, 100,000 visible chart samples and
  10,000 tasks. The architecture defines the measurement.
- **RKE-049** The product SHALL be released as semantic versions. Each release SHALL name the one Rune
  revision it supports.
- **RKE-072** The product SHALL keep a capability matrix that lists each capability with its status
  (reuse, extend or new; available, partial, planned or unsupported) and the paths of its source,
  example and tests.

## Color themes

- **RKE-083** Where the host selects the color themes, the product SHALL offer well-known color themes, such
  as Tokyo Night and Catppuccin, by name. Without that selection, no name and no value of them SHALL be in
  the host's program. The neutral look SHALL stay the default in both cases.
- **RKE-084** A color theme SHALL hold colors only. The product SHALL NOT hold a brand theme, a logo or a font
  as one of them, and SHALL NOT claim a connection to the owner of a name.
- **RKE-085** With each color theme, every component SHALL reach the contrast of `RKE-012`.
- **RKE-086** The product SHALL name the source, the copyright holder and the license of each color theme that
  others made, and SHALL take only themes whose license lets a host with any license of its own use them.

## The projectious.work theme

- **RKE-087** Where the host selects it, the product SHALL offer the theme of `rune-theme-projectious` as a choice, adapted
  so that everything that the product adds to the theming of Rune, such as distances, has the values of that brand or follows
  from them. Without that selection, neither its name nor its values
  SHALL be in the host's program. The neutral look SHALL stay the default in both cases.
- **RKE-088** The product SHALL read the values of that theme from its package and SHALL NOT hold copies of them. It SHALL
  need nothing from that package that a user of plain Rune does not get as well.
- **RKE-089** With that theme, every component SHALL reach the contrast of `RKE-012`, except where
  its specification names a deviation that the brand has to solve.

## Gallery

- **RKE-090** The product's gallery SHALL show the standard components of Rune beside those of the product, so that a
  reviewer sees both in one application and in each theme that the product offers. The standard components SHALL be at least those
  that the gallery of `rune-theme-projectious` shows. The gallery SHALL mark what the product adds to Rune, and say what it adds.

## Theme integration

- **RKE-068** The product SHALL publish a token contract that states, for each token, its purpose,
  type, unit, neutral derivation, the appearances and states it covers, and what happens when a theme
  omits it.
- **RKE-069** The product SHALL publish a machine-readable compatibility record with its version, the
  Rune revision, the package and feature names, the Rust toolchain and the tested platforms.
- **RKE-070** The product SHALL publish a catalogue of stories with stable identities, which a
  downstream gallery can render with its own `Kit`.
- **RKE-071** The token contract and the story identities SHALL be frozen before a theme integrates
  them. Later changes SHALL be listed in the changelog with migration notes.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: capacity | fluent with 100,000 grid rows, 100,000 visible samples and 10,000 tasks | `RKE-048` |
| Interaction capability: accessibility | text at least 4.5 to 1, large text and other elements at least 3 to 1 | `RKE-012`, `RKE-085`, `RKE-089` |
| Interaction capability: operability | every pointer action has a keyboard equivalent | `RKE-016` |
| Flexibility: installability | 0 packages of an area that the host did not select | `RKE-082`, `RKE-087` |

## Security and data

- **RKE-050** The product SHALL NOT open network connections, start processes, or read or write files.
  It SHALL receive data from the host and return events, text and images to it.
- **RKE-051** The product SHALL treat documents, embedded data blocks, pasted text, imported data and
  scene files as untrusted. It SHALL limit their size and SHALL NOT execute code or HTML from them.
- **RKE-052** When a user activates a link, the product SHALL hand the target to the host and SHALL
  NOT open it.
- **RKE-053** If a document refers to an image or another resource, then the product SHALL obtain it
  only through a resolver that the host supplies.
- **RKE-054** When text data is exported for spreadsheets, cells that a spreadsheet would read as a
  formula SHALL be neutralized by default.

**External surfaces and trust boundaries (*STRIDE*):** the boundary lies between the host and content
that the host did not write: documents, data blocks, clipboard text, data rows and scene files. Relevant threats are
tampering (formula injection, misleading links), information disclosure (remote images that reveal a
reader) and denial of service (oversized or deeply nested input, scenes with too many objects). Spoofing, repudiation and elevation
of privilege belong to the host, since the product has no identities or privileges.

**Data and class:** the product processes whatever the host passes in; the class is the host's. It
creates only view state, such as scroll position, selection and column layout.

**Retention and deletion:** the product has no data store. Data lives in memory until the host drops
it.

**Secrets and credentials:** none.

**Authentication, authorization and tenants:** none; the host decides before it passes data or accepts
a change (`RKE-014`).

**Cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections), `SDC-018` (no cryptography).
