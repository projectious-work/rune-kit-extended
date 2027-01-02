# Changelog

All notable changes to this project are documented in this file. The format is
based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [1.1.0] - Unreleased

### Added

- F-155: Scene tree with parents, handing over and finished frames (`tree`). Joints, more shapes, collision layers, a
  walking figure and vehicles in the physics. Going back to earlier moments of a simulation. Worlds can be copied and
  stored and go on bit by bit. Physics on several processor cores (`physics-threads`).
- F-156: 3D scenes can have light: a sun, lamps, shadows, sky and haze, and bodies with pictures, relief, metal and
  glow. Figures with joints move; `tools::load_model` reads them from glTF files with their pictures and motions.
  People can fly through a 3D scene with pointer, touch and keys, and applications can guide its camera.
- F-157: Path finding on grids and navigation meshes, tile maps with a reader for Tiled, particles, gamepad events and
  spatial hearing in `rune-kit-extended-sim`; tile maps, sparks and lamps with shadows in 2D scenes; the package
  `rune-kit-extended-devices` for speakers and gamepads.
- F-158: Ropes, cloth, cushions and balloons that push rigid bodies and can tear (`physics-2d`, `physics-3d`); several
  players in one run with a server that decides, over bad lines (`together`), and a feed of what is near; worlds that
  load in parts, with an origin that moves along (`regions`); many distant objects as a few meshes of blocks
  (`blocks`). The scene gallery has the pages Soft bodies, Large world and Together.
- F-159: Marks on every view (`MarkLayer`, feature `marks`): numbered points, circles, underlines, highlights and
  frames with comments, by mouse, finger or keyboard. They stay at their place through zoom, sorting and changes, or
  say that the place is gone. `write_marks` and `read_marks` store them.
- F-160: An editor for LaTeX (`LatexEditor`, feature `latex`) with problems at their lines, suggestions, a quick look
  at the formula or TikZ drawing at the caret, and the way between a line and its place on the page. The application
  runs LaTeX.
- F-160: `PageView` reports a chosen place and shows one (`on_place`, `show_place`), and pages can bring their words
  with their places (`PageContent::with_words`).
- F-161: `Mesh::with_levels`, `set_poses` for 2D and 3D scenes, and the examples `scene-speed` and `gallery_speed`.
- F-163: The gallery takes `--control <socket>`, so that scripts and agents can use it by command in a debug build.
  Every control of the library has a name of its own, and a guide shows how to use them.
- F-164: Applications can offer commands to scripts and AI agents on the same device (`CommandDesk`, `CommandPanel`,
  `CommandSign`, feature `commands`; package `rune-kit-extended-adapter-commands` with an MCP server). The access is
  off until a person turns it on, and commands that ask wait for their approval.
- F-168: A mailbox (`MailboxView`, `MailComposer`, feature `mailbox`): messages by day and thread with actions of the
  application, also as a swipe; a reading pane that blocks pictures from outside until the user allows them; and a
  form to write with recipients as chips, files and the quoted text. The application fetches and sends.
- F-169: Conversations between people (`TalkView`, `ChannelList`, `QuestionPage`, feature `talks`): messages with
  threads, reactions, mentions, files and states, a list of channels with unread numbers, and a plain form for forums
  with votes and a best answer. Older messages load on scrolling up without a jump, and new ones do not pull the view
  away. The application sends and stores the messages.
- F-169: `AttachmentStrip` shows files with their state, to open, save, remove or try again.
- F-170: Users can put a form together without code (`FormDesigner`, feature `form-designer`): fields, repeated
  groups, sections and pages by drag or by keys, settings and conditions for each field, and the real form as a
  preview. The form is data (`FormDesign`) with changes that can be undone; before a change loses answers, the
  designer asks.
- F-170: `Form` can have pages, sections and two columns (`FormLayout`), number fields (`FieldKind::Number`), limits
  for numbers and days (`Rule::Range`, `Rule::Days`) and values to start with.
- F-171: Users write rules in the form of a sentence (`RuleEditor`, feature `rule-editor`): a trigger, conditions,
  actions in order and branches with otherwise. Values of the trigger go into the fields of actions, steps move by
  pointer and keyboard, and a trial run shows for an example what the rule would do. The application runs the rules.
  `RuleLine` shows one on a line.
- F-171: Conditions on any values that the application names, without a table (`ConditionEditor`, feature
  `conditions`).

### Changed

- F-155: The fingerprint of a physics world also covers spin; old recordings with physics name a difference.
- F-159: The button of a conversation without comments says "Add" instead of "Reply".
- F-161: Scenes keep what did not change and leave out what does not show; a data grid with a provider builds keys of
  missing rows faster.

## [Unreleased]

### Added

- Workspaces: `Docking` holds panels in tabs that users split, float, close and move to windows of their own; `Ribbon`
  shows the commands of an editor in tabs and groups that get smaller when room is short (`workbench`).
- Notices (feature `notices`): a notification center with a bell, an activity history, guided tours and a quick start.
- An AI conversation (`Conversation`, feature `assistant`): streamed answers with sources, steps, files and actions to
  approve. The application talks to the service.
- `LogView`, `ResourceCatalog` and `StatusCard` (feature `operations`): lines that arrive, to follow, filter and
  search, and services with their state and use.
- Data grid: trees, detail rows, column groups, pinned rows, colors and bars for values. Users join filters with and
  and or, keep views under a name, change many rows after a preview, fill and paste blocks of cells, and draw a chart
  from selected cells.
- Forms take dates, lists, several lines and groups of fields that repeat. New inputs (`special-inputs`): a list with
  columns, stars, texts of a fixed form, one-time codes, signatures, QR codes and barcodes.
- All texts of the library in German with `german` and `german_label`.
- Charts: stacked and horizontal bars and areas, bubbles, donut, slope chart, connected points, bands, differences,
  error bars, trend lines, notes on values, an overview strip, one zoom for several charts, an index chart and a
  calendar heatmap.
- Charts have clearer axes: a mark at every label, the same distances on both axes, room beside the data and titles close
  to their labels.
- Special charts (`SpecialChart`, feature `charts-special`): gauge, bullet, funnel, radar, violin, ridgeline, swarm,
  Marimekko, horizon, scatter matrix, parallel axes, contour, spectrogram, hexagon, polar, ternary and Smith charts.
  With `ChartBuilder` users put a chart together from the columns of a table.
- Every flat chart kind of a spreadsheet, also in the chart builder: bars to the left, two axes, stacked and smooth
  lines, curved trends, pies, rings, and prices without an opening.
- `Dumbbells` compares two values of each row on one line, such as the median and a percentile; `Events` shows when things
  happened; `Xy` draws points, lines and functions on axes that move and zoom, `Formula` reads a typed function, and
  `Flow` shows directions as arrows and streamlines (`charts-special`).
- `Tally` draws a ring with one segment for each counted thing. An `Xy` chart shows a part of itself larger (`Detail`), has a
  magnifier that moves with the pointer, and colors a line by a value (`Shade`).
- Mathematical formulas in the notation of TeX, alone or inside a sentence, read aloud in English and German, with export
  (feature `math`). Users write them in TeX with a preview, marked mistakes and buttons for signs, also in the
  Markdown and the block editor.
- Documents, the block editor, the AI conversation and the print view set formulas in the notation of TeX (feature `math`).
- Documents, the block editor and the print view number theorems, proofs, formulas, figures, tables and sections, and
  references to them follow (`ReferenceRules`).
- Songs with chords from ChordPro that move to another key, pictures of fingerings and tablature (feature `chords`).
- Free canvas (feature `canvas`): draw shapes, arrows, texts and frames on a ground without edges, with tables, boards, time
  lines, presentations and Excalidraw files. Teams draw together with the pointers of the others in sight, and work with
  sticky notes, boards into which cards snap, mind maps, comments, voting, planning poker, a session timer, hidden writing
  and 20 templates.
- Drawings as in textbooks (feature `drawings`): automata that read a word, and Petri nets that fire; geometric figures with
  computed angles and lengths, textbook axes and set diagrams; circuits with IEC or US signs, and logic diagrams that compute
  their values; entity diagrams in two notations, and process chains with branches; timing diagrams and the bit fields of
  registers and packets, also from WaveJSON; syntax diagrams from EBNF text or from rules; commutative diagrams and proof
  trees with formulas; mind maps around a concept in the middle; Feynman diagrams; and quantum circuits with controls and
  measurements. Most of them arrange themselves.
- `SourceEditor`, a text beside a drawing, with suggestions at the caret, a help and marked mistakes. Automata are written and
  read as text, and users drag their states (`DrawingView::editable`). `EntryEditor` holds the values of a chart in a table
  beside it.
- Algorithms in pseudocode with formulas, from the notation of `algpseudocode` or from steps, with a line to mark (feature
  `algorithms`).
- Citations and a list of works: `CitedView` reads BibTeX and leads from a citation to its work and back (feature
  `bibliography`).
- Chemistry (feature `chemistry`): formulas and reactions from mhchem, structures from SMILES or chemfig, and reaction schemes.
- Chess (feature `chess`): diagrams, a board to play on, and games with comments and side lines, read and written as FEN and
  PGN.
- Biology (feature `biology`): sequence alignments with consensus and logo, membrane proteins with helical wheels, trees of
  descent, angular and round, and pedigrees.
- Offline maps (feature `maps`): countries or own regions from GeoJSON with values, places and connections.
  They stay fluent while they are moved, because small shapes are drawn with less detail.
- Graphs (feature `node-editor`): networks of up to 10,000 nodes that arrange themselves in five ways, hierarchies
  that open and close, systems with groups and states, and an editor for graphs with ports and undo.
- Editors (feature `editors`): `MarkdownEditor` with a toolbar and a live preview, and `BlockEditor` with tables,
  pictures, mentions and a command menu. `Comments` and `CommentBadge` hold conversations on places in documents and
  records.
- Working together: every editor shows who else is there and where, and merges what several people change at the same time,
  with undo of one's own steps (`Presence`, `Shared`, `PeopleBar`). The application passes the messages on.
  `JointBlocks::blocks` and `JointBlocks::from_blocks` carry a shared document to someone who joins over a network,
  exactly as everyone has it.
- Views for files and images (feature `viewers`): a JSON tree, an image carousel and comparison, a file manager, a
  view for PDF and converted office documents, and an image editor. The application reads files, decodes images and
  draws pages.
- Export (`export`): one button saves a chart, map, network, tree, plan, calendar or board as CSV, Excel, PNG, SVG or PDF,
  and a grid as Excel, CSV or PNG. A host turns it off for each view with `Exporter::enabled`.
- A print view with preview and PDF (`print`), and Microsoft Project XML with deadlines, constraints and pauses
  (`exchange`).
- Planning: the Gantt view shows the critical path, slack, outline numbers, deadlines, constraints, split tasks and
  groups, and edits them. Boards can have lanes. Portfolio views compare projects, scenarios and shared capacity.
- Calendars by the hour and views of bookings (feature `scheduling`), in any time zone, with appointments that repeat
  by a rule with exceptions.
- Phones: two fingers zoom charts, plans and maps, a held finger shows a value; tables become cards, dashboards a
  stack, and toolbars fold. `MobileShell` (feature `mobile`) is the frame of an application for phones. The gallery
  runs on them too, and as an app for iOS and Android.
- Tools of a view that have no room stand in a menu at the end of their line. `FoldedToolbar` takes sentences, entries
  for the menu only and keys (`ToolItem::note`, `in_menu`, `shortcut`), and `build_in` puts a menu above the window.
- `Motion` in `Design`: durations and curves for movements that show what changed, which respect the wish for less
  motion.
- Packages of their own in `crates/`: adapters that read a table from SQLite or an HTTP service, simulation in fixed
  steps with physics, and 2D and 3D scenes. The library does not depend on them.
- Gallery: a page for each of these, smaller groups in the navigation, and a sign for each page.
- The gallery in a browser loads in parts: the frame comes first, then the group of the page that is open, then the rest.
- Appointments have a menu and a form: open, copy, delete, repeat, answer an invitation (`appointment-editing`). The calendar
  shows a work week, week numbers and a time scale, takes a new time by a drag, and has `ScheduleSide` with search, a small
  month and categories beside it.
- Tree diagrams, network maps and topologies can be edited: drag, link, rename, add, delete, undo and redo (`on_edit`,
  `EditHistory`).
- The Gantt view creates, renames, deletes and arranges tasks (`structure`); the roadmap and the calendar move tasks and their
  ends by dragging, keys or buttons (`editable`).
- The graph of nodes and links can be edited in the same way (`GraphView::on_edit`, `GraphData`, `GraphChange`).
- The resource and capacity views move work, give it to others and change its amount; the network links, creates, renames and
  deletes tasks; the portfolio moves projects.
- Drawings are written and read as text, with suggestions, help and marked mistakes: Petri nets, mind maps, entity diagrams,
  process chains, proofs and commutative diagrams (`diagram-texts`), circuits, logic diagrams, Feynman diagrams, quantum
  circuits, figures and sets (`figure-texts`). Curves of a figure can be formulas.
- Suggestions, help and marked mistakes for the source texts of notations, in English and German (`notation-source`). Families,
  proteins with their crossings, reaction schemes and chess positions with marks are read from a text.
- The functions of a chart can be written as text (`Functions`).
- Values of charts and places of maps are changed by dragging, by touch and by keys (`on_move`, `ValueMove`, `SpecialMove`,
  `PlaceMove`), and an application can ask an entry table for its mistake (`EntryState::mistake`).
- Parts of Petri nets, commutative diagrams, Feynman diagrams, circuits, logic diagrams and figures are dragged, entries of sets
  and concepts of a mind map go to another place, all with one change of the text (`drag-parts`).
- The usual code of TikZ is read and drawn, and what is left out is named (`tikz-reader`).
- Formulas, texts with formulas, algorithms and comments can be selected and copied; a formula gives its source in LaTeX
  (`text-copying`).
- Gallery: almost every page can be changed, in a text or a table beside the drawing, by dragging or by keys.
- Each release has a bill of materials for every package, a record of its build and tests, and checksums; a page explains how
  to check them.
- An example of working together over a network: a small server and windows that share a document, notes, a board and a canvas
  (`examples/together`).
- The documentation says what stays stable from 1.0 and how to move from v0.2.1.
- Structs that applications build and that may grow have a `new`, such as `ColumnSpec::new`, `Place::new` and `Access::new`.
- The user changes the widths of the columns by mouse, finger or keys: in the tables of charts and maps, the Gantt view,
  roadmap, resources, capacity, bookings and portfolio, pivot tables, the list of files and the tables of the block editor.
  Small tables fade at the edge where more rows or columns are hidden.
- Every text of the views can be selected and copied, also labels in charts and drawings and what approvals, notices and
  the version history say. Cells of a table are copied together.

### Changed

- **Breaking:** `PlanChange` has the variants `Rename`, `Place`, `Add` and `Remove`, so an exhaustive `match` needs arms for them.
  They arrive only with `structure(true)`. `RoadmapEvent` and `CalendarEvent` are no longer `Eq`.
- **Breaking:** Enums that will grow, such as events, filters and kinds, are non-exhaustive: a `match` over them needs an arm for
  the rest. `PlanProposal` and `BoardProposal` are built only by the library.
- **Breaking:** `FieldSpec` is non-exhaustive, so that fields of forms can describe more later: build it with `FieldSpec::new`
  and its methods instead of field by field.
- **Breaking:** `Messages`, `ChartTokens`, `GraphTokens`, `Series`, `Look` and `PlanProposal` have new fields; `Filter`,
  `FieldKind`, `FieldError`, `FormEvent`, `Mark`, `PaintRole` and `Primitive` have new values. `line_of` returns only points.
- A small selected part of a drawing has a thin frame instead of a wide band.
- In the calendar the keys 2 to 6 choose work week, week, month, agenda and year.
- Pivot tables: fields float with the pointer to a visible place, a menu takes the place of the arrows, every function
  can be chosen by name and stands below the name of a value, and the list of fields can be folded away. Tabs of the
  docking and files show their name while they are dragged.
- The neutral look has larger headings and more room in panels and around pages; `Design::look` gives any `Kit` the whole
  look in one call. `docs/specs/design-layer/v5/CHANGES.md` says how to keep the old sizes.
- Tables and pivots write values for people: Yes and No, numbers with groups and days with the name of their month.
  Totals and titles of groups are lighter, and a row that could not be loaded says so once.
- Lines, points, axes and arrows of all charts, networks and plans are stronger and share their widths. Dashed lines keep
  their pattern while a chart is moved, labels have no boxes, and bars of several series differ by their fill. The cumulative
  flow draws straight lines from day to day. Connected points and slope charts have strong lines, and all numbers of a heatmap
  have one readable color.
- Data lines are 2.25 points wide, and axes are as strong as text. `ChartTokens` has a width for every line of a drawing, and
  `ArrowTip` the size of an arrow head.
- The columns of a data grid share its width until the user changes one, and those of a board fit into it where they can.
- In a color theme, cards, tables and fields stand out from the window: `c.page` is no longer the background of the theme,
  `c.bg_base` is.
- The dates first planned are gray bars behind the tasks of a plan, with a legend.
- The plan is calmer: open work is pale inside its edge, finished work has the full color, summary bars are thin and gray,
  and lines to later tasks have at most one bend.
- A card on a board floats at the pointer while it is dragged, and the column below shows where it goes.
  `KanbanBoard::closed` names columns that take no cards from others.
- Charts say times and numbers as people read them, have a quiet legend, keep their tools beside the title on a phone,
  and never put a label on top of data.
- A Mermaid diagram opens at a size that can be read and at its beginning. *Fit* shows all of it.
- A tree diagram grows downwards where there is little width; `TreeDiagramState::set_directions` sets both directions.
- Calendars by the hour, bookings, repetitions and printed plans and tables write days, numbers and yes or no as people
  read them. A format of the application still comes first.
- `ViewConfig` and `Query` have a new field `condition`; a stored arrangement now has version 2, and version 1 is
  still read.
- `PlotInput` has the new value `Zoom`, `PlanChange` has `Pauses`, `Deadline` and `Constraint`, `BoardEvent` has
  `LaneFolded`, and `Place` and `BoardCard` have a field `lane`. A `match` over all values, or a value built field by
  field, needs one more line.
- The look of projectious.work follows version 1.0.0 of its theme: links, selected rows and marks are blue, and buttons,
  switches and option fields are flat. Heat maps and maps run through the brand's color steps, and text follows the text size
  of the system. Cards, tables and fields stand on `c.bg_base`, a host fills its window with `c.page`.
- The gallery in a browser draws only the examples near the visible part.
- The activity history builds only the activities in view, so long histories open at once. The delivery notes shorten very
  long names, and a copy still holds them whole.

### Fixed

- Documents whose lines end with a carriage return alone, as in old files, are read like all others.
- Dragging work in the resource and capacity views stays fast in very large plans.
- The editor of source texts, charts and their tooltips stay fast with very long or dense texts and names.
- A conversation with an AI has one limit for dense texts over all its messages; what is above it is shown with codes, and
  copying an answer gives the original.
- Selected text in answers of the AI conversation and in log entries is marked.
- Choosing an appointment on another day no longer scrolls the calendar to its end.
- A document with tens of thousands of formulas among as many links or paragraphs is refused with `paragraph_effort`.
- Plans, boards, calendars and other views draw only the beginning of very long names, so that a file or text from others
  does not hold up the window. The data stay whole.
- Names of people and files show characters that hide something, such as those that turn the direction of writing, by their
  code.
- In a browser the list of suggestions of a source text stands below the typed word, and the first look at a wide diagram
  begins where the diagram begins.
- Long texts in table cells end with an ellipsis or wrap and no longer run into the numbers beside them. The search field of
  the data grid stays in its card on a phone.
- Chart titles no longer lie under their buttons, and the axis of a narrow Pareto chart no longer cuts its numbers.
- Bars in the month of the planning calendar are no longer cut on a phone.
- Toolbars, suggestions and choices that scroll show where they go on and no longer cut their edge.
- Letters in a sequence logo, names of frames on the canvas, wrapped help and errors of fields, and long notes of a chart no
  longer touch other text.

## [0.2.2] - 2027-01-01

For applications that use v0.2.1 and show documents or names from others. This release corrects how `DocumentView` reads two
kinds of documents and how charts show very long names. It is built for the same Rune, `6e57ad774e94`, and changes no interface.

### Fixed

- Documents whose lines end with a carriage return alone, as in old files, are read like all others.
- A document with tens of thousands of formulas among as many links or paragraphs is refused with `paragraph_effort`.
- Charts show only the beginning of a very long name: in the legend, at the axes, at the pointer and in their tables. Titles of
  columns in the data grid do the same. The data and the names for assistive technology stay whole.

## [0.2.1] - 2026-12-31

For developers who build data-intensive applications with Rune. This release adds pivot tables, more charts, diagrams, planning
with capacity and critical path, and themes to choose from, and it gives all components a calmer look. It is built for the same
Rune as 0.1.0, `6e57ad774e94`, and needs Rust 1.99.1. Most applications only change the version; see "Breaking changes".
There is no 0.2.0: that number was never published.

### Highlights

- New views: pivot tables, Kanban board, task network, capacity, Mermaid diagrams, treemap, sunburst and Sankey diagram.
- 75 color themes and the look of projectious.work, each behind a feature of its own.
- A reworked look: more room, one system of distances, quieter tools, and series colors that can be told apart without red or
  green vision.

### Added

**Data grid** (feature `data-grid`)

- Pivot tables: a model that totals the host's rows by fields on rows and columns, a view with both headers in place, folding,
  drill into totals and copy, and a field list that works by pointer and keyboard.

**Charts**

- Treemap, sunburst and Sankey diagram (feature `charts-network`): `HierarchyChart` and `SankeyChart` with exact values in
  readout and table, drill-down, keyboard, and small parts merged into "Other".
- Delivery charts (feature `charts-statistical`): burn-down, burn-up, cumulative flow, cycle time and throughput from plain
  records of work items, with a report of the records that were left out.

**Planning** (feature `planning`)

- `NetworkView`: a plan's tasks in layers from left to right, walking and selecting links by keyboard and pointer, and critical
  tasks and links as the host marks them.
- `Plan::critical_path` gives earliest and latest times, total and free slack, critical tasks and links in working time; `marks`
  hands them to the network view and `slack_text` words them.
- `Capacity` and `CapacityView`: utilization and over-allocation of resources and groups per day, week or month, with the
  causing tasks.
- Work calendars may state working hours per weekday and exceptions per date; without them nothing changes. The critical path
  counts them for timed tasks.

**Diagrams and documents**

- Diagram and graph views (feature `diagrams`): `DiagramView` draws Mermaid text with limits, zoom, pan and fit, and shows the
  text with the reason where it cannot be drawn. An application for the browser also serves `mermaid.wasm`, see the
  documentation of `DiagramView`. `GraphView` shows nodes and links at the host's positions, with selection, a walk along links
  by keyboard and a list of the nodes.
- `DocumentLimits::diagram_bytes`: with the feature `diagrams`, a document with a longer Mermaid diagram is refused before it is
  laid out.

**Forms and patterns** (feature `patterns`)

- `NumberInput` in the separators of `Locale` with exact decimals, `TagInput`, `TransferList`, `TreePicker` for large hierarchies
  with later loaded branches, and `FileDrop`, which hands Rune's file handles to the host and reads nothing. `Locale` has
  `decimal` and `group` and is compiled with `patterns`.
- `KanbanBoard`: cards in columns with work-in-progress limits, moved by pointer, keys or buttons; the application accepts or
  rejects each proposed move.
- `ActionCatalog` and `ActionApproval` let users approve what an AI agent wants to do. The application declares the kinds of
  action; a proposal with anything else is refused before the user sees it. The list shows every checked value whole, marks
  hidden characters, and hands out the same values to run. Actions with a warning have to be selected by hand.
- `VersionHistory` lists the earlier versions of a document or record, compares one with the present version by line and word or
  by field, and asks before it is restored. The application keeps the versions and restores them. `compare_records` compares two
  records without a view.
- `AccessList` and `AccessSummary`: what the application can reach, such as folders, services and agents, with a button to end
  each active access, and one line of it for a status bar.

**Dashboards** (feature `workbench`)

- A panel can fill the whole dashboard: with the new button in its header, a double click on the header or Alt+Enter. The same
  ways and Escape bring all panels back, with every divider and scroll position as before. `DashboardState::maximize` does it
  from the application, and `DashboardEvent::MaximizedChanged` reports it.

**Themes**

- 75 well-known color themes, such as Tokyo Night, Catppuccin, Gruvbox and Nord (feature `themes`). Each gives a readable `Kit`
  and series colors for charts. `THIRD_PARTY_THEMES.md` names their sources and licenses.
- The look of projectious.work (feature `theme-projectious`), with values also for distances, charts and plans.

**Gallery and documentation**

- The documentation site has the gallery, to try every component in the browser. Its pages link to the matching examples.
- Pages for all new components, a list in the title bar that changes the theme, and all of Rune's own standard components, 214
  examples on 38 pages. Pages with components of this library carry the mark "Extended" and a sentence that says what it adds.
- Documentation: new pages for themes, reference and troubleshooting.
- `THIRD_PARTY_NOTICES.md` lists the third-party parts that an application built with this library can contain, and the notices
  that it has to ship. The browser build of the gallery contains them. `scripts/check-licenses.sh` checks the licenses of all
  dependencies.
- `scripts/build-web.sh` builds Rune's program for Mermaid diagrams too; without it, a browser shows them as text.

### Changed

- The default density is `Regular` instead of `Compact`: distances are a third larger, and rows are 28 points high instead of 24.
- Separate controls stand further apart in toolbars, legends, inspectors, forms, filters and the column manager. All components
  choose a distance by its purpose, so a theme that changes `space.related` moves all of them.
- Small text is at least 12 points on lines of 16. `Design::apply` hands it to Rune's own controls too.
- The panels of a dashboard stand apart like cards with round corners. The room between two of them resizes them. The header of a
  panel shows its buttons without a box, and a long title ends in an ellipsis.
- Charts show their tools as signs at the end of the title's line instead of a row of buttons below it. Each sign has a name for
  screen readers and as a hint. The entries of the legend have no box.
- The series of a chart have colors of their own, which can be told apart without red or green vision and do not look like a
  warning or an error. A theme that sets `ChartTokens::series` keeps its colors.
- The details below the resource and the calendar view name their title first, with a button beside it that closes them.
- The search field of `FilterBar` fills the line that it has to itself, and `ColumnManager` offers the columns to group by as
  buttons with their names.
- Gallery: every page has the same head and the same left edge, and all distances come from the design layer. The group
  "Components" is called "Forms and patterns".

### Breaking changes and migration

- `Messages` and `DocumentLimits` have more fields. An application that writes out all fields of one of them no longer compiles:
  end the list with `..Messages::default()` or `..DocumentLimits::default()`.
- To keep the tighter look of 0.1.0, use `Design::with_density(Density::Compact)`.
- Text above the new limit `paragraph_effort` is refused, see "Security". Handle `ModelError::LimitExceeded` where your
  application calls `DocumentState::set_source`.

### Fixed

- A dashboard panel can be dragged by the move handle in its header, not only by the rest of the header. The hint of the handle
  now names dragging too.

### Security

- A document or data block from others can no longer stop the application with enormous paragraphs, words, tables or
  lists. `DocumentState::set_source` and `DiagramState::set_source` refuse it with the limit `paragraph_effort`. It
  counts what is laid out together: about a million English letters or 150,000 of another script in one paragraph, list
  or short document, and fewer joined signs. In the labels of a diagram, about 10,000 letters of a script that few fonts
  can draw count as much. It also refuses more than 500,000 lines, 400,000 signs of Markdown (`|` counts three times),
  100,000 paragraphs and other elements, or 40,000 elements in one list or quote. So it does with a longer passage with
  more accents, vowel signs and other marks on its letters than nearly every language has. `VersionComparison::of_text`
  refuses such a text with the same limit.
- Texts that are slow to draw show their beginning only, in table cells of any width and wherever many of them stand together: pivot
  tables, filters, totals, the version history and the summary of a chart in a document. `ActionApproval` still shows all;
  from a passage with far more marks on its letters than nearly every language has, it writes them as codes.
- A table cell draws only the letters that have a place in it. It looks as before; its hint shows the first 1,000 letters,
  and its name for screen readers, copying and export have the whole text. Pivot tables, filters and totals show at most
  1,000 letters of a value.
- `ViewConfig::check` and `PivotLayout::check` refuse a stored arrangement with more than 256 filters or sorted columns,
  more than 100,000 filter values, or texts that would stop the application. Filters with many values are applied faster.
- CSV output also protects text from becoming a formula in a spreadsheet that is set to semicolons: an apostrophe goes in
  front of a formula after a semicolon or line end inside a text. `neutralize_formulas` turns it off as before.
- CSV and TSV output puts the apostrophe also in front of text where a space, a quote or an invisible character stands before
  the formula, and where the formula begins with a full-width sign such as `＝`.
- `revealed` and `ActionApproval` show the code of more characters that draw nothing: U+FFF0 to U+FFF8, U+FFFC and U+1D159.
  `LinkTarget::read` refuses them and more invisible characters in the target of a link.
- Documentation site and browser gallery: each page has a content security policy, and Mermaid is updated to 12.4.1, which
  has no known weakness.

### Known issues

- Text with many marks in scripts for which few fonts exist scrolls slowly; the [security model](docs/security-model.md)
  explains why it is not refused.
- Narrow rings of a sunburst have no label; the table beside the chart has their values.
- For Windows and Intel Macs the crate is only compiled from Linux, not tested.
- In a browser without WebGPU the gallery draws on the processor, which is slower.
- Some capabilities are partial; the [capability matrix](docs/capability-matrix.md) names them.

## [0.1.0] - 2026-12-25

The first release, for developers who build data-intensive applications with Rune. It brings data grids, charts,
planning views, forms, dashboard layouts and a document viewer, built on Rune Kit. It is built for Rune
`6e57ad774e94` and needs Rust 1.99.1; an application must use the same Rune revision. Interfaces can still change
before version 1.0.

### Highlights

- Data grid with sorting, filters, groups, editing with undo, and remote data read in blocks.
- Native charts, from line charts to candles and Pareto charts, and an editable Gantt view. On the reference desktop
  they draw at 60 frames per second.
- One set of design tokens that a theme overrides without a fork.

### Added

**Data grid** (feature `data-grid`)

- Sorting by several columns, filters, search, groups that fold, and totals that stay below the table.
- Exact decimals, selection, editing, copy and paste, CSV and TSV, a column manager and a filter bar.
- An edit history that proposes undo and redo. The grid never changes data itself: the application decides on each
  proposal.
- `RemoteRows`: a remote table read in blocks into a bounded cache, with retry of a failed block. Answers may come in
  any order, and late ones are refused.
- With the feature `serde`, a table arrangement can be stored and read, with a schema version.

**Charts** (features `charts-core`, `charts-financial`, `charts-statistical`)

- Line, step, area, bar and scatter charts with legend, tooltip, toolbar, reference lines and bands, and sparklines.
- Every chart has keyboard access to its values, a table and a text summary.
- Live charts: append samples with a history limit, and follow the latest data or keep the view.
- Candles or OHLC bars and volume on one time axis, with moving averages.
- Histogram, box plot, heatmap, waterfall and Pareto charts.
- One plot engine for all charts and plans, with zoom, pan, hover and drag, and linear, logarithmic, time and
  category scales.

**Planning** (feature `planning`)

- Gantt view with a task tree, milestones, progress, baselines and dependencies of four types, by pointer and keyboard.
- Gantt editing: move tasks, change start, end and progress, and create or delete dependencies. Each action is one
  proposal that the application accepts or rejects.
- Resource view with load against capacity, calendar view and roadmap view, all to read.

**Forms and patterns** (feature `patterns`)

- Forms with conditional fields and with immediate, cross-field and asynchronous validation.
- Property inspector for one or several objects, with groups, reset, search and mixed values.
- Command palette, pagination, breadcrumbs, a stepper, and one look for loading, empty, no-result and failed data.
- Connection and session states: online, offline, saving, conflicts and an expired session.

**Documents** (features `document-view`, `embeds`)

- Markdown viewer with outline, search and copying. It opens no link and requests no image itself; it reports links to
  the application.
- Chart and plan blocks in documents, from checked JSON data.

**Workbench** (feature `workbench`)

- Dashboard panels that the user moves, resizes, closes and restores, a layout value that the application can keep
  (stored with the feature `serde`), and recipes for application layouts.
- `LinkContext` lets linked views share a filter, a selection and a viewport.

**Themes**

- Design tokens for all component groups, which a theme overrides field by field, with a documented
  [contract](docs/token-contract.md).
- Design layer (`view.tokens::Design`): spacing, type, shape, depth, sizes, motion, icons and density, set in one place.
- Story catalogue (feature `stories`) with a specimen for each token group.
- Every text comes from `view.messages::Messages`, which an application can replace.

**Gallery, tools and documentation**

- Gallery application for desktop browsers and macOS, with recordings of speed and events, and four workbench examples
  to start from (`examples/gallery/bench_<name>.rs`).
- Local checks `cargo xtask check`, `fitness`, `budget` and `platform`, and a program in `trial/` that measures drawing
  speed.
- Compatibility record `compatibility.toml`, an inventory of what Rune provides, and a capability matrix.
- Documentation site, with a guide to a first chart.

### Known issues

- Spacing, typography and layout of the default look need work. That is planned for v0.2.0.
- In the project example of the gallery, a panel was reported not to move with its handle in a browser. The cause is
  not known yet.
- The headless tests passed on Linux and on macOS (Apple silicon). For Windows and Intel Macs the crate was only
  compiled from Linux.
- Some capabilities are partial; the [capability matrix](docs/capability-matrix.md) names them.

[Unreleased]: https://github.com/projectious-work/rune-kit-extended/compare/v0.2.2...main
[0.2.2]: https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.2.2
[0.2.1]: https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.2.1
[0.1.0]: https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.1.0
