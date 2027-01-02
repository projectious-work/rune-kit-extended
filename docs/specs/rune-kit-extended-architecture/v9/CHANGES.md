# rune-kit-extended-architecture: changes from v8 to v9

**Rationale:** the library can set LaTeX documents itself (`latex-engine@v1`, F-166). The engine is large and needs nothing of Rune, so it
is a package of its own that an application compiles only if it wants it.

**Added requirements:** `RKA-105`.

**Changed requirements:** none.

**Retired requirements:** none.

**Catalog:** the crate `rune-kit-extended-tex` is new. The feature `latex-engine` is new, with the modules `model.typeset` and
`view.typeset`; `view.render` may use `model.typeset` where it is compiled. No module that is there depends on the new ones otherwise.
Feature specifications based on version 8 stay valid.

**Files that differ from v8:** `CHANGES.md`, `SPEC.toml`, `diagrams/container.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v8 is not copied.
