# diagram-view: changes from v1 to v2

**Rationale:** on a phone a flowchart opened at 29 percent, and nobody could read it. The design review of the version up to v1.0
found this (finding 37).

**Added requirements:** `DGM-006`.

**Changed requirements:** `DGM-004` (another drawing starts with the first look instead of a fit in the diagram view), `DGM-001`
(says what a fit shows; no change in what happens).

**Changed through `interfaces.toml` only:** none; `[values]` gets `first_look` and `first_look_at`.

**Retired requirements:** none.

**Sections:** the overview names the state of diagrams in documents, which `document-viewer@v2` settled. The summary describes only
what changes.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`. New:
`design/phone.png`. Not copied, because they still hold as they are: `design/diagram-as-text.png`, `design/diagram.png`,
`design/graph.png` and `FREEZE.sha256`.
