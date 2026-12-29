# document-viewer: changes from v1 to v2

**Rationale:** with the feature `diagrams` on, Rune draws Mermaid fences in documents, but v1 checked only the size of
the whole document. `RKA-056` asks for `diagram_bytes`.

1. `DocumentLimits` has the field `diagram_bytes`. A host that writes out all fields has to add it.
2. A document that would stop the application is refused with the new limit name `paragraph_effort`.

**Added requirements:** `DOC-007`, `DOC-008`.

**Changed requirements:** none.

**Changed through `interfaces.toml` only:** `DOC-001` (the fields of the limits).

**Retired requirements:** none.

**Sections:** the sections that the standards require since version 5.0.0 were added; they change no requirement.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`. New: `summary.md`.
`FREEZE.sha256` of v1 is not copied.
