# gallery-application: changes from v3 to v4

**Rationale:** the owner asked on 2026-12-25 for a kitchen sink like that of `rune-theme-projectious`, extended by the
components of this product, with that theme as a choice.

1. A choice of themes in the title bar: neutral, projectious.work, projectious.work Deep.
2. Pages for Rune's standard components, below the pages of this product: all that the kitchen sink of the theme shows.
3. A mark on the pages of this product, with a sentence that says what they add to Rune.
4. The group "Components" is called "Forms and patterns", because "Components" no longer tells the two parts apart.
5. The basis is `rune-kit-extended-architecture@v5`.

**Added requirements:** `GAL-066` to `GAL-073`. `GAL-061` and `GAL-062` stay reserved for the open draft of further
pages, which becomes version 5.

**Changed requirements:** `GAL-002`, `GAL-010`, `GAL-011`, `GAL-013`, `GAL-042`, `GAL-043`, `GAL-047`, `GAL-063`, `GAL-064`.

**Changed through `interfaces.toml` only:** `GAL-034`, `GAL-056`.

**Retired requirements:** none.

**Files that differ from v3:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `design/buttons.png`, `design/marked.png`, `design/start-before.png`, `design/start.png`.
`FREEZE.sha256` of v3 is not copied.

**Format:** the summary, the answers in `SPEC.toml`, the pictures and the sections that company standards v5.0.0 asks for are
new. They add no requirement.
