# workbench-examples: requirements (feature, v2)

Normative, *EARS* style. IDs `WBX-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Page

- **WBX-001** The gallery SHALL show each workbench of `page.benches` on a page of its own, listed below the
  heading *Workbenches* and saying in one sentence what it shows. The state of each SHALL stay when pages change.
- **WBX-002** Each workbench but `customers` SHALL be one file with its own state, made-up data and view, which uses
  no other file of the gallery. Its head comment SHALL name the parts it uses, where an application's data go in and
  which events it answers.
- **WBX-003** Every action of a workbench SHALL be possible by keyboard, and each SHALL stay usable in a window of
  `page.smallest_usable`.
- **WBX-004** *Ctrl*+*K* or *Cmd*+*K* and the button *Commands* SHALL open a command palette with the main actions
  of the shown workbench and the ways to the other three.
- **WBX-005** Data that several views show SHALL have one owner; after a change no view SHALL show the value before.

## Analytics

- **WBX-010** The workbench SHALL show a grid with groups and totals, a time chart and a Pareto chart in one
  dashboard.
- **WBX-011** The filter and the search of the grid SHALL be the only filter. Choosing a month or a product in a
  chart SHALL filter the grid to it, and choosing it again SHALL remove that filter.
- **WBX-012** A chart SHALL apply every filter except the one of its own column. The time chart SHALL show the
  selected rows of the grid as a series of their own.
- **WBX-013** One action SHALL remove every filter, the search and the selection.
- **WBX-014** While no row passes the filters that a chart applies (`WBX-012`), its panel SHALL say so instead of
  showing earlier values.

## Project

- **WBX-020** The workbench SHALL show the plan with editing and a baseline, the work of the people and the
  properties of the current task together. A task chosen in the plan or in the work SHALL be current in all three.
- **WBX-021** A change from the plan, from the work of the people, from the properties or from the control that gives a task to a person SHALL
  go into one history. Undo and redo SHALL work on it by buttons and by *Ctrl* or *Cmd* with *Z* and *Y*; one button SHALL bring
  back the plan of the start, as a step that can be undone too.
- **WBX-022** A change that the plan does not allow, or a value that cannot be read, SHALL change nothing and be
  answered with a reason.
- **WBX-023** After every change the workbench SHALL name each person who is over-allocated, with the first week,
  or say that nobody is.
- **WBX-024** In the plan the user SHALL be able to create, rename, arrange and delete tasks (`gantt-editing@v3`). A new or a deleted task
  SHALL appear in and leave the other panels with the same step.
- **WBX-025** In the panel of the people the user SHALL be able to move work, give it to someone else, change its amount, and add and
  remove people (`planning-views@v3`). The properties SHALL show the share of the current task in percent and take another one.

## Report

- **WBX-030** The workbench SHALL show a document with an outline, a chart block and a plan block, and a side panel
  that changes the growth and the delay.
- **WBX-031** After a change in the side panel the text, the table, the chart and the plan SHALL show the new values.
- **WBX-032** One action SHALL put the source of the document on the clipboard.

## Quality

- **Interaction capability (accessibility):** 100 % of the actions work by keyboard (`WBX-003`).
- **Reliability (recoverability):** undoing every step brings back the plan of the start exactly (`WBX-021`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none of its own: all data are made up in the program, and no
network or file takes part. *Tampering:* values typed into the properties are read and checked before they are taken
(`WBX-022`); edits and pasted text of the orders are untrusted and are checked by `data-grid@v4` before they are
taken; blocks of the report are read by `document-blocks@v1` with its limits. *Information disclosure:* the
clipboard gets the report only on the user's action (`WBX-032`). *Denial of service*, *spoofing*, *repudiation* and
*elevation of privilege* do not apply: one process, no accounts, data of a fixed size.

**Data and class:** made-up orders, people and figures, class public. **Retention and deletion:** nothing is stored.
**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
