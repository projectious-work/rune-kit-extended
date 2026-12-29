# workspace-and-checks: changes from v3 to v4

**Rationale:** since `rune-kit-extended-architecture@v5` there are two new modules with a feature each: the color themes and the theme of
projectious.work. The checks have to know them.

1. The checks read version 6 of the architecture catalog, and a later frozen one without a new version of this specification.
2. A feature that the architecture names already, but whose code does not exist yet, is no violation.
3. Color values may be written in `view.themes`.
4. The crate may depend on `rune-theme-projectious`: optional, at a full commit hash, and only through its own feature.
   `no-theme-dependency` checks the first and the last, `build-settings` the hash, and `feature-matrix` that no other feature brings
   the theme in. `WSC-004` therefore also names what a feature enables of Rune (`rune/<f>`) and of dependencies (`dep:<d>`).
5. The development dependencies hold Rune Kit, and Rune the further features `icc` and `svg`, as the gallery's examples of Rune's own
   components need them (`rune-kit-extended-architecture@v6`).
6. Corrected: the version of the crate is not fixed at 0.0.0, and on `x86_64` the linker is always that of the toolchain.

**Added requirements:** `WSC-028`.

**Changed requirements:** `WSC-004`, `WSC-010`, `WSC-017`.

**Changed through `interfaces.toml` only:** `WSC-002`, `WSC-018`.

**Retired requirements:** none.

**Files that differ from v3:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v3 is not copied.

**Format:** the summary and the answers in `SPEC.toml` that the company standards ask for are new. They add no requirement.
