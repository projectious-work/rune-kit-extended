---
title: Choose the parts you need
description: "Each component, chart and drawing has a Cargo feature, so that an application compiles only what it shows."
weight: 12
icon: puzzle
---

{{< callout type="info" title="Ahead of the last release" >}}
This page describes the development version. In v0.2.1 you choose whole areas only.
{{< /callout >}}

Each of the 139 parts of the library is a Cargo feature. None is on by default. An application that shows one Kanban board
and one circuit turns on two features:

```toml
[dependencies]
rune-kit-extended = { git = "https://github.com/projectious-work/rune-kit-extended", tag = "v1.1.0", features = ["kanban-board", "circuits"] }
```

A part turns on what it needs. Everything else is not compiled, and packages that only other parts need do not
get into your application.

## Three kinds of features

| You want | Use | Example |
|---|---|---|
| Single parts | the feature of the part | `kanban-board` |
| A whole area | the feature of the area, which turns on all its parts | `charts-core` |
| Everything | `full` | the gallery |

An area means what it always meant: an application that uses areas changes nothing. Names that end in `-base` hold what the
parts of an area share. They come along by themselves and can change in any release, so do not name them.

Four features stand across the parts. `file-export` adds export to each part that can do it, `formulas` shows formulas in
texts, `serde` stores views, and `themes` brings the color themes.

## What it saves

Seconds to compile this library after Rune is compiled, in a development build on four processor cores (2027-01-02):

| One part | Seconds | Its whole area | Seconds |
|---|---|---|---|
| `kanban-board` | 2.5 | `patterns` | 4.7 |
| `grid-table` | 4.2 | `data-grid` | 8.8 |
| `gauge-chart` | 6.7 | `charts-special` | 14.9 |
| `gantt` | 6.9 | `planning` | 13.2 |
| `circuits` | 7.4 | `drawings` | 22.0 |
| | | `full` | 85.3 |

`kanban-board` brings 52 packages into an application, most of them Rune itself, and `full` brings 94.

The size of the finished program changes less than these numbers, because the linker already leaves out code that
nobody calls. What counts is the time to compile, and packages that are not there.

## All parts

The third column names other parts that come along.

| Feature | Part | Also turns on |
|---|---|---|
| **Controls and states** | | |
| `access-list` | who may do what, as a list |  |
| `action-approval` | approval of an action before it runs, such as one of an AI agent | `forms` |
| `breadcrumbs` | the path to the current place |  |
| `command-palette` | a search over all commands |  |
| `conflict-list` | two versions of a value, one to choose |  |
| `connection-status` | whether the application is connected |  |
| `file-drop` | a field for files |  |
| `forms` | forms with validation and groups of fields |  |
| `kanban-board` | a board with columns and cards |  |
| `number-input` | a field for numbers with units |  |
| `pagination` | pages of a long list |  |
| `permission-notice` | what the user may not see, and why |  |
| `property-inspector` | the properties of what is chosen | `forms` |
| `record-picker` | a list with columns to choose from |  |
| `save-status` | whether changes are saved |  |
| `session-expired` | a notice to sign in again |  |
| `source-editor` | a text with suggestions, help and marked mistakes beside a drawing |  |
| `stepper` | the steps of a longer task |  |
| `tag-input` | several short texts in one field |  |
| `transfer-list` | two lists to move entries between |  |
| `tree-picker` | a choice from a tree |  |
| `version-history` | versions of a document, with a comparison |  |
| **Special inputs** | | |
| `barcodes` | QR codes and barcodes |  |
| `masked-input` | texts of a fixed form and one-time codes |  |
| `rating` | stars |  |
| `signature-pad` | a signature by hand |  |
| **Workspaces** | | |
| `dashboard` | panels that users arrange |  |
| `docking` | panels in tabs, to split and to float | `dashboard` |
| `ribbon` | commands in tabs and groups |  |
| **Tables** | | |
| `bulk-actions` | a change to many rows, with a preview | `grid-table` |
| `entry-table` | a small table to enter values | `grid-table`, `source-editor` |
| `filter-builder` | filters joined with and and or | `grid-table` |
| `grid-controls` | the bar above a grid: search, columns, groups | `grid-table` |
| `grid-table` | the data grid itself |  |
| `pivot-tables` | pivot tables |  |
| `saved-views` | views of a grid under a name | `grid-table` |
| **Charts** | | |
| `donut-chart` | donut |  |
| `index-chart` | series compared to a common start | `series-chart` |
| `series-chart` | lines, steps, areas, bars, points, bands and trends over axes |  |
| `slope-chart` | two points in time |  |
| `sparklines` | small charts in a line of text |  |
| `financial-chart` | candles and OHLC with volume |  |
| `calendar-heatmap` | a value for each day | `statistical-chart` |
| `delivery-charts` | burn-down, cumulative flow and similar charts of a team |  |
| `statistical-chart` | histogram, box plot, heatmap, waterfall and Pareto |  |
| `hierarchy-chart` | treemap and sunburst | `breadcrumbs` |
| `sankey-chart` | flows between stages |  |
| `chart-builder` | users put a chart together from a table | `charts-financial`, `charts-network`, `charts-statistical`, `distribution-chart`, `dumbbell-chart`, `event-chart`, `field-chart`, `funnel-chart`, `gauge-chart`, `hexbin-chart`, `horizon-chart`, `marimekko-chart`, `multivariate-chart`, `pie-chart`, `polar-chart`, `radar-chart`, `smith-chart`, `tally-chart`, `ternary-chart`, `vector-chart`, `xy-chart` |
| `distribution-chart` | violin, ridgeline and swarm |  |
| `dumbbell-chart` | two values of each row on one line |  |
| `event-chart` | when things happened |  |
| `field-chart` | contours and spectrograms |  |
| `funnel-chart` | funnel |  |
| `gauge-chart` | gauge and bullet |  |
| `hexbin-chart` | many points in hexagons |  |
| `horizon-chart` | many series in little height |  |
| `marimekko-chart` | shares in width and height |  |
| `multivariate-chart` | scatter matrix and parallel axes |  |
| `pie-chart` | pie and rings |  |
| `polar-chart` | values around a center |  |
| `radar-chart` | several qualities on axes around a center |  |
| `smith-chart` | Smith chart |  |
| `tally-chart` | a ring with one segment for each counted thing |  |
| `ternary-chart` | shares of three parts |  |
| `vector-chart` | directions as arrows and streamlines |  |
| `xy-chart` | points, lines and functions on two free axes |  |
| `map-view` | offline maps from GeoJSON |  |
| **Plans and calendars** | | |
| `capacity-plan` | work compared with the time of a team | `resource-plan` |
| `gantt` | Gantt chart |  |
| `plan-calendar` | the tasks of a plan in a calendar |  |
| `portfolio` | several projects on one page |  |
| `resource-plan` | who works on what |  |
| `roadmap` | roadmap |  |
| `task-network` | the network of tasks with its critical path |  |
| `resource-booking` | bookings of rooms, devices and people | `schedule-calendar` |
| `schedule-calendar` | a calendar by the hour, with repeated appointments |  |
| **Documents** | | |
| `document-reader` | the Markdown document viewer |  |
| `citations` | citations and a list of works from BibTeX | `document-reader` |
| `document-embeds` | chart and plan blocks in documents | `document-reader`, `gantt`, `series-chart` |
| `block-editor` | a document made of blocks |  |
| `markdown-editor` | a Markdown editor with preview |  |
| `ai-conversation` | a conversation with an AI service | `document-reader`, `action-approval` |
| **Diagrams and graphs** | | |
| `mermaid-diagrams` | Mermaid diagrams |  |
| `node-graph` | nodes and links in Rune Kit's node graph |  |
| `flow-editor` | an editor for flows with ports |  |
| `graph-editing` | editing of a node graph | `node-graph` |
| `network-map` | large networks |  |
| `topology` | systems and how they depend on each other |  |
| `tree-diagram` | trees such as organization charts |  |
| **Drawings as in textbooks** | | |
| `automata` | automata that read a word |  |
| `bit-fields` | bit fields of registers and packets |  |
| `circuits` | electric circuits |  |
| `commutative-diagrams` | commutative diagrams |  |
| `entity-diagrams` | entities and their relations |  |
| `feynman-diagrams` | Feynman diagrams |  |
| `geometry` | geometric figures |  |
| `logic-diagrams` | logic gates |  |
| `mind-maps` | mind maps |  |
| `petri-nets` | Petri nets that fire |  |
| `process-chains` | process chains with branches |  |
| `proofs` | proof trees |  |
| `quantum-circuits` | quantum circuits |  |
| `set-diagrams` | sets |  |
| `syntax-diagrams` | syntax diagrams from EBNF |  |
| `tikz` | drawings read from TikZ code |  |
| `timing-diagrams` | timing diagrams, also from WaveJSON |  |
| **Notations of a subject** | | |
| `pseudocode` | algorithms in pseudocode | `formulas` |
| `formulas` | formulas in the notation of TeX |  |
| `alignments` | aligned sequences |  |
| `membrane-proteins` | membrane proteins |  |
| `pedigrees` | pedigrees |  |
| `phylogenies` | trees of descent |  |
| `chemical-formulas` | formulas, reactions and structures |  |
| `chess-board` | diagrams, a board and games |  |
| `chord-sheets` | songs with chords, fingerings and tablature |  |
| **Files, images and operations** | | |
| `carousel` | pictures in a row |  |
| `file-manager` | folders and files | `breadcrumbs` |
| `image-compare` | two pictures on top of each other |  |
| `image-editor` | crop, turn and draw on a picture |  |
| `json-tree` | JSON as a tree |  |
| `page-view` | documents shown page by page |  |
| `activity-history` | what happened, by day | `notice-center` |
| `guided-tour` | a tour through an application |  |
| `notice-center` | a bell with notifications |  |
| `quick-start` | the first tasks of a new user | `notice-center` |
| `log-view` | lines of a log that arrive |  |
| `resource-catalog` | services with their state and use | `status-card` |
| `status-card` | the state of one service |  |
| **Free canvas and phones** | | |
| `free-canvas` | the canvas with its tools, the look panel, the contents and the map |  |
| `canvas-comments` | comments at places of the drawing | `free-canvas` |
| `canvas-create` | the panel with shapes, objects and templates | `free-canvas` |
| `canvas-library` | drawings that users keep | `free-canvas` |
| `canvas-poker` | planning poker | `free-canvas` |
| `canvas-session` | timer, voting and hidden writing | `free-canvas` |
| `canvas-slides` | frames as slides, and the presentation | `free-canvas` |
| `mobile-shell` | the frame of an application for phones |  |
| **Files out and in** | | |
| `file-export` | CSV, Excel, PNG, SVG and PDF from the parts that are on |  |
| `project-files` | plans from and to the XML format of Microsoft Project | `file-export` |
| `print-view` | pages for paper, with a preview | `file-export` |

## All areas

| Feature | Other areas | Parts |
|---|---|---|
| `patterns` |  | `access-list`, `action-approval`, `breadcrumbs`, `command-palette`, `conflict-list`, `connection-status`, `file-drop`, `forms`, `kanban-board`, `number-input`, `pagination`, `permission-notice`, `property-inspector`, `record-picker`, `save-status`, `session-expired`, `source-editor`, `stepper`, `tag-input`, `transfer-list`, `tree-picker`, `version-history` |
| `special-inputs` | `patterns` | `barcodes`, `masked-input`, `rating`, `signature-pad` |
| `workbench` | `patterns` | `dashboard`, `docking`, `ribbon` |
| `data-grid` | `patterns` | `bulk-actions`, `entry-table`, `filter-builder`, `grid-controls`, `grid-table`, `pivot-tables`, `saved-views` |
| `charts-core` | `patterns` | `donut-chart`, `index-chart`, `series-chart`, `slope-chart`, `sparklines` |
| `charts-financial` | `charts-core` | `financial-chart` |
| `charts-statistical` | `charts-core` | `calendar-heatmap`, `delivery-charts`, `statistical-chart` |
| `charts-network` | `charts-core` | `hierarchy-chart`, `sankey-chart` |
| `charts-special` | `charts-financial`, `charts-network`, `charts-statistical` | `chart-builder`, `distribution-chart`, `dumbbell-chart`, `event-chart`, `field-chart`, `funnel-chart`, `gauge-chart`, `hexbin-chart`, `horizon-chart`, `marimekko-chart`, `multivariate-chart`, `pie-chart`, `polar-chart`, `radar-chart`, `smith-chart`, `tally-chart`, `ternary-chart`, `vector-chart`, `xy-chart` |
| `maps` | `charts-core` | `map-view` |
| `planning` | `patterns` | `capacity-plan`, `gantt`, `plan-calendar`, `portfolio`, `resource-plan`, `roadmap`, `task-network` |
| `scheduling` | `planning` | `resource-booking`, `schedule-calendar` |
| `document-view` | `patterns` | `document-reader` |
| `bibliography` | `document-view` | `citations` |
| `embeds` | `document-view`, `charts-core`, `planning` | `document-embeds` |
| `editors` | `document-view` | `block-editor`, `markdown-editor` |
| `assistant` | `document-view` | `ai-conversation` |
| `diagrams` | `patterns` | `mermaid-diagrams`, `node-graph` |
| `node-editor` | `diagrams` | `flow-editor`, `graph-editing`, `network-map`, `topology`, `tree-diagram` |
| `drawings` | `node-editor` | `automata`, `bit-fields`, `circuits`, `commutative-diagrams`, `entity-diagrams`, `feynman-diagrams`, `geometry`, `logic-diagrams`, `mind-maps`, `petri-nets`, `process-chains`, `proofs`, `quantum-circuits`, `set-diagrams`, `syntax-diagrams`, `tikz`, `timing-diagrams` |
| `algorithms` | `math` | `pseudocode` |
| `math` | `patterns` | `formulas` |
| `biology` | `charts-core` | `alignments`, `membrane-proteins`, `pedigrees`, `phylogenies` |
| `chemistry` | `patterns` | `chemical-formulas` |
| `chess` | `patterns` | `chess-board` |
| `chords` | `patterns` | `chord-sheets` |
| `viewers` | `patterns` | `carousel`, `file-manager`, `image-compare`, `image-editor`, `json-tree`, `page-view` |
| `notices` | `patterns` | `activity-history`, `guided-tour`, `notice-center`, `quick-start` |
| `operations` | `patterns` | `log-view`, `resource-catalog`, `status-card` |
| `canvas` | `patterns` | `free-canvas`, `canvas-comments`, `canvas-create`, `canvas-library`, `canvas-poker`, `canvas-session`, `canvas-slides` |
| `mobile` | `patterns` | `mobile-shell` |
| `export` | `patterns` | `file-export` |
| `exchange` | `planning`, `export` | `project-files` |
| `print` | `export`, `patterns` | `print-view` |

`stories`, `themes`, `theme-projectious` and `serde` stand alone; the [reference](reference.md#cargo-features) describes them.

## If something is missing

The compiler says `could not find` or `is gated behind the ... feature`, and names the feature that brings the type. Add it to the
list in your `Cargo.toml`.
