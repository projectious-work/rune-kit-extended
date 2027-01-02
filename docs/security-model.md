# Security model

What this library protects, what it leaves to the application that uses it, and how each protection is checked. It
extends the section "Security and data" of the
[architecture specification](specs/rune-kit-extended-architecture/v5/requirements.md). Report a weakness as
[SECURITY.md](../SECURITY.md) describes, not in a public issue.

Status of a protection: **met** (with its evidence), **partly met**, **planned** or **out of scope**.

## What there is to protect

| Asset | Why it matters |
|---|---|
| Data of the application: cells, documents, plans, clipboard content | It can be confidential, and it keeps the class that the application gives it |
| Stored arrangements of tables, dashboards and pivot tables | They contain column names and filter values, so they have the class of their data |
| The responsiveness of the application | The library draws on the thread of the window; work without end stops everything |
| The files, network and processes of the user | The library runs with the rights of the application |
| The releases and the documentation site | Developers build what they find there |

## Trust boundaries

The library has no accounts, credentials, network connections, cryptography or stored data. It runs inside an
application, and that application is trusted: a bug in its code is not an attack on the library. Everything that the
application passes through from other people is not trusted.

```mermaid
flowchart LR
    others["Text from others:<br/>documents, data blocks, pasted text,<br/>stored arrangements, cell values"]
    app["Application (trusted)"]
    lib["rune-kit-extended"]
    rune["Rune: text layout,<br/>Markdown, images, drawing"]
    out["Clipboard, CSV and TSV files"]
    others --> app --> lib --> rune
    lib -->|"proposals, link targets"| app
    lib --> out
```

| Actor | Can do |
|---|---|
| Author of a document, table or stored file | Choose every byte of it, within the limits below |
| User of the application | Everything that the application allows; the library adds no permission check |
| Application | Everything; it decides on each proposal, opens links and loads images |

## Threats at each surface

The letters are those of *STRIDE*: spoofing, tampering, repudiation, information disclosure, denial of service,
elevation of privilege. A letter that is missing does not apply to the surface.

### Library

| Surface | Threat | Protection | Status and evidence |
|---|---|---|---|
| Markdown text | D: huge, deeply nested or slow text stops the window | `document_bytes`, `markdown_nesting` and the fixed limit `paragraph_effort`, all checked before drawing. The last one counts what is laid out together, the marks on neighbouring letters, and the lines, signs and elements of the whole document. A refused source leaves the old document | met: `doc001_*` and `doc008_*` in `tests/document_viewer.rs`, `tests/hostile_input.rs` |
| Markdown text | S, E: a link leads elsewhere or runs a program | Only `https`, `http` and `mailto` without invisible characters are links, others are plain text. The view opens nothing: the application gets the target and decides | met: `tests/document_viewer.rs` |
| Markdown text | S: invisible or right-to-left characters make a link look like another | The application gets the real target. The view does not mark such text | out of scope: show the target before you open it |
| Markdown text | E: HTML in the text runs code | HTML is shown as text; there is no browser engine | met: `doc024_*` |
| Images in a document | I: a remote image tells its server who reads | Without a resolver of the application nothing is requested | met: `doc022_*` |
| Images in a document | D: a small file unpacks to a huge picture | `image_bytes` and `image_pixels`. They are checked on the image that the application hands over, so it has to use Rune's own limits when it decodes | partly met: `doc023_*` |
| Data blocks for charts and plans | T, D: broken, contradictory or huge JSON | A strict reader: known fields only, no repeated field, limits for bytes, depth, items, blocks, days and slow texts. The summary of a chart shows only the beginning of slow texts. A block that is refused is shown as its text | met: `dbl003_*`, `tests/hostile_input.rs` |
| Mermaid text (from v0.2.1) | D: a huge diagram | `diagram_bytes` and the limits of Rune's own reader | met: tests of `view::document::state` and `tests/diagram_view.rs` |
| Graphs of the application (from v0.2.1) | D: links in the thousands stop the drawing | Limits for nodes and links; the search for routes has a fixed budget | met: `dgm026_*` |
| Pasted text | T: one paste changes many cells | A paste is one proposal, which the application applies or not and which undo takes back as a whole | met: `dgr033_*`, `dgr034_*`, `gra030_*` |
| Pasted text | D: a huge paste | `paste_bytes` and `paste_cells` | met: `tests/hostile_input.rs` |
| Values in tables and pivot tables, and the texts of their filters and totals | D: text that is slow to lay out, or many such texts at once | A cell draws only the letters that have a place in it. The slow texts of a view share one budget; above it only the beginning of a text is shown, in a wide cell too | met: tests of `model::base::effort`, `sec006_many_slow_texts_*`, `sec006_scrolling_*`, `dgr043_*`, `dgr050_*` |
| Versions of a record in the version history (from v0.2.1) | D: the same | The same budget for the list, the fields and the comparison. `document_bytes` limits a compared document, and one with too many marks on its letters is not compared | met: tests of `model::base::effort`, `tests/version_history.rs` |
| Values that an agent proposes (from v0.2.1) | S: a text hides characters or its end, so that the user approves something else | Hidden characters are shown by their code and every value is shown whole; the approved values are the checked ones. Eleven rare characters without a visible sign are not marked yet | partly met: `tests/action_approval.rs` |
| Values that an agent proposes (from v0.2.1) | D: a huge or slow proposal | Limits for actions and bytes, checked before anything else. Text that is slow to lay out is drawn in pieces, and marks that stand too close are written as codes | met: `tests/action_approval.rs`, tests of `model::base::effort` |
| Commands from other programs (from v1.1) | S, E: a program gets in unseen, widens its access or approves its own command | Off until a person turns it on; only the same user of the same device can connect; no message changes the access or counts as a yes; a line in the window while it is on | met: `src/model/command/tests.rs`, `crates/adapter-commands/tests/door.rs`, `tests/host_commands.rs`; the security test follows |
| Commands from other programs (from v1.1) | T: a text in the data talks an agent into a command | The application marks what cannot be undone as asking, and a person reads the checked values | partly met: the application decides what asks |
| Commands from other programs (from v1.1) | D: huge lines, many programs or commands, a program that reads nothing | Limits for bytes, programs and open commands; the window never waits for a program | met: `hcm_012_*`, `hcm_040_*`, `hcm_053_*`, `hcm_054_*` |
| Other texts of the application, such as titles of pages, buttons and options | D: the same | None beyond the rows here. The application limits their length | out of scope |
| Block editor and Markdown editor (from v1.0) | D: a huge or slow text is opened or pasted | The same limits as for a document, checked before the text is read; a paste that is too much changes nothing | met: `tests/hostile_input.rs`, `tests/block_editor.rs` |
| Block editor and Markdown editor (from v1.0) | S, E: a link leads elsewhere or runs a program | The same check as in a document | met: `tests/block_editor.rs`, `tests/markdown_editor.rs` |
| Notations: chemistry, biology, chess, chords, pseudocode, formulas, syntax and timing diagrams, bibliography (from v1.0) | D: broken, huge or deeply nested text | Each reader has limits for bytes, parts and depth, and names the place of a fault. Names are shortened before they are measured | met: `tests/hostile_math.rs` and the tests of each reader |
| Files of Microsoft Project (from v1.0) | T, D: a prepared XML file | No document type, limits for bytes, nodes, attributes and depth; what cannot be kept is listed. A view draws only the beginning of a long name | met: `tests/project_exchange.rs`, `tests/slow_names.rs` |
| Drawings and libraries of Excalidraw, by file or paste (from v1.0) | T, D: broken or huge content, very many forms in view | Limits for bytes, values, elements, points and pictures; one budget for what is drawn at once, above it forms are simplified | met: `tests/canvas_library.rs`, `tests/slow_names.rs` and the tests of `model::canvas::exchange` |
| Drawings of Excalidraw (from v1.0) | S, E: an element opens a prepared address | Only the addresses that a document allows are kept; the application decides whether it opens them | met: `cnv144_*` |
| Figures, circuits, family trees, plans and networks, from text or from the application (from v1.0) | D: few parts that need much work, such as lines that cross very often or days that lie far apart | Limits count the work and not only the parts: crossings, steps of a search, days and letters. Above them a drawing is simplified or refused | met: `tests/slow_names.rs`, `tests/circuit_drawings.rs`, `tests/gantt_arranging.rs` |
| Areas of a map from GeoJSON (from v1.0) | D: huge or jagged areas | Limits for bytes, areas, points and crossings, checked while reading | met: `tests/maps.rs` |
| 3D files in glTF (from v1.0) | T, D: numbers that point beyond the file, small files that grow | Every place is checked against the bytes; limits for bytes, nodes, triangles and depth count each use. The package opens no file: the application gets the name that the file states and must not use it as a path unchecked | met: `crates/scene/tests/hostile.rs` |
| Changes of others in a shared document or drawing (from v1.0) | D: one message with very many changes stops all windows | Limits for the changes of a message and for the work to merge them, the same in every window | met: `tests/joint_limits.rs`, `tests/co_editing.rs`, `tests/co_writing.rs` |
| Changes of others in a shared document or drawing (from v1.0) | S, R: someone sends changes, votes or comments in the name of another | None: the library does not know who sent a message. The server has to check the sender | out of scope: see what an application has to do |
| Names of people, comments, notices, activities, files and appointments (from v1.0) | D: slow or very long texts | One budget for all texts in view; a name on one line is shortened first | met: `tests/slow_names.rs`, `tests/slow_moves.rs` |
| Names of people and files (from v1.0) | S: invisible or right-to-left characters imitate another name | Hidden characters are shown by their code | met: tests of `model::base::unseen` |
| Answers of an AI model and its sources (from v1.0) | T, S, D: prepared or huge text | Shown as a document with its limits, and dense marks count over the whole conversation; nothing is run, links go through the same check | met: `tests/ai_conversation.rs`, `tests/slow_names.rs` |
| Messages between people, their names, files and questions (from v1.1) | T, S, D: prepared, endless or huge texts | Shown as plain text with limits; dense marks count over the whole conversation; hidden characters are shown by their code; addresses and files are only reported | met: `tests/talks.rs`, `tests/slow_names.rs` |
| Mail messages, their senders, recipients and files (from v1.1) | T, S, I, D: prepared, endless or huge texts, pictures that report a reader | Shown as a document with its limits; a name that holds another address gives way to the address; pictures from outside wait for the user, links and files are only reported | met: `tests/mailbox.rs`, `tests/slow_names.rs` |
| Log lines (from v1.0) | D: a flood of lines, or huge lines | Limits for lines and bytes; the oldest go first | met: `tests/log_view.rs` |
| Excel, SVG and PDF output, print (from v1.0) | E: a text becomes a formula or markup | Text is written as text and escaped; there are no formulas, scripts or links to other files | met: `tests/excel_export.rs`, `tests/chart_export.rs` |
| Tables from SQLite (from v1.0) | E: SQL in names, filters or values | Values are bound as parameters, names come from the table itself and are quoted | met: tests of `crates/adapter-sqlite` |
| Tables from SQLite (from v1.0) | D: searching or counting a huge table | Limits for rows and bytes of a block. There is no time limit; the application stops a query with the interrupt handle | partly met |
| Tables over HTTP (from v1.0) | I, D: keys in errors, huge or endless answers | Limits for bytes and time; addresses and keys are not in errors or debug output | met: `crates/adapter-http/tests/http.rs` |
| Stored layouts of docking, chart recipes, map views and saved games (from v1.0) | T, D: a damaged or foreign file | As for stored arrangements; a saved game names its game and version, the application checks the content | met: `tests/docking.rs`, `tests/chart_builder.rs`, `crates/sim` |
| CSV and TSV output | E: a cell becomes a formula in a spreadsheet | An apostrophe in front of text that begins like a formula; numbers stay numbers | met: `dgr020_*`, `dgr021_*`, `tests/hostile_input.rs`; see the first limitation |
| Stored arrangements | T, D: a damaged or foreign file | A schema version, a flat list instead of nested parts, limits, and a check against the existing columns and panels before use. Filters, sorted columns, filter values and slow texts of a table or pivot layout are limited | met: `dgr009_*`, `sec006_a_stored_arrangement_*`, `tests/hostile_input.rs` |
| Errors and logs | I: content of a cell or document appears in a log | Errors name a reason and a place, never the text; the library writes no log | met: `dbl004_*`, `dgr034_*`, `tests/hostile_input.rs` |
| Code of the library | E: it reads files, connects or starts programs | `unsafe` is forbidden, and lints refuse the file, network and process interfaces | met: `Cargo.toml`, `clippy.toml`, `cargo xtask check` |
| Decisions of the user | R: who changed what | None. The application records it if it has to | out of scope |

### Gallery, documentation site and tools

| Surface | Threat | Protection | Status and evidence |
|---|---|---|---|
| Arguments of the gallery | T: an existing file is overwritten | A recording is written to a new file only | met: `create_new` in `examples/gallery/native.rs` |
| Address of the browser gallery | T: a prepared link | The part after `#` only selects a page from a fixed list | met: `examples/gallery/browser.rs` |
| Local web server of `scripts/build-macos.sh` | I: others in the network read files | It listens on `127.0.0.1` and serves the build folder | met: the script |
| Preview server of `scripts/docs.sh` | I: others in the network read the draft pages | None: it listens on all addresses, so that it works from a container. The pages are public anyway | out of scope: run it in a network that you trust |
| Documentation site | T, E: foreign code in a page | Static pages, no foreign scripts, no forms, no cookies: met. Each page brings a content security policy that allows files of this site only; the build stops without one. The gallery allows its one script by a hash | met: `scripts/docs.sh`, `scripts/docs-gallery.sh` |
| Publishing the site | T: another state than the reviewed one | `scripts/docs-deploy.sh` publishes `origin/main` only and refuses a changed working tree | met: the script |
| Dependencies | T, E: a changed or weak package | `Cargo.lock` is committed, Rune is fixed to one commit, and `scripts/check-licenses.sh` checks sources, licenses and known weaknesses before a release | met: `deny.toml`, `cargo xtask check` |

## Limits to know

1. **Spreadsheets with another separator.** The apostrophe also protects the parts of a text after a semicolon or line
   end, because a program set to semicolons, as Excel is in some countries, cuts the file there. Other separators are
   not covered.
2. **Rune.** Text layout, Markdown and image decoding are Rune's. The limits above keep known slow inputs away from it,
   but the library cannot check its code. Update Rune with the releases of this library.
3. **Measured limits.** `paragraph_effort` is a measure for the fonts and the Rune revision that this library is tested
   with. Scripts for which a computer has no font take the longest; the limits count on that. Where only a very
   large font has a script, everyday text in it can take more than half a second for each page that is scrolled,
   and in a window that fills a large screen more than a second. An application that shows text from others in
   elements of its own has to limit it itself.
4. **Scripts with very many marks.** Long documents, from a few thousand letters on, are refused in Shan, in Khün in the
   Tai Tham script, and in Sanskrit with the accents of the Vedas. Their texts have as many marks on each letter as the
   prepared documents that stop the window while it scrolls. Applications for them have to split such a document.

## What an application has to do

- Open a link only after its own check, and show the real target.
- Load images only from places that it trusts, with Rune's limits for decoding.
- Check permissions before it applies a proposal: a disabled button is a hint, not a protection.
- Limit the length of names and titles that come from others, and of the values in a version history: 300,000 letters of
  everyday text in view at once take more than a second to draw in some scripts.
- Give stored arrangements the protection of the data that they describe.
- Check on the server who sent a change, a vote or a comment, and that the sender may do it, before others get it.
- Limit the size of a message before you read it, and how many a window may send in a time.
- Do not use the name that a 3D file gives for its buffers as a path without a check.
- Run searches in large SQLite tables away from the window thread, and stop them with the interrupt handle.
- Limit the size of a file before you hand its text to a reader.

## Rules that do not apply

Authorization, tenants, sessions, tokens, cookies, CORS, TLS, request limits, health endpoints and containers: the
product has no server. Cryptography, credentials and retention: it has none and stores nothing. Risks of AI models
(`SEC-038`): it contains no model and no agent tool; the views for agent approvals only show what the application hands
them, and that text counts as text from others. *OWASP Top 10* (`SEC-003`): of its classes only injection, vulnerable
components and security misconfiguration touch the static site; they are the last three rows above.
