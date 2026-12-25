# rune-kit-extended-architecture: changes from v4 to v5

**Rationale:** concept v4 offers the projectious.work theme as a choice (`RKE-087` to `RKE-089`) and shows Rune's standard
components in the gallery (`RKE-090`).

**Added requirements:** `RKA-094`, `RKA-095`, `RKA-096`.

**Changed requirements:** `RKA-074` (allows `rune-theme-projectious` as an optional dependency).

**Retired requirements:** none.

**Catalog:** module `view.theme_projectious`, feature `theme-projectious` and table `upstream_examples` added; the fitness
functions `no-theme-dependency` and `build-settings` allow what they need; `compatibility_record` names the theme. Nothing
else changed, so feature specifications based on version 4 stay valid. The checks of `workspace-and-checks` need its next
version before the module is implemented, as they already do for `view.themes`.

**Decisions:** `ADR-0009`.

**Files that differ from v4:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md`,
`summary.md`, `diagrams/component.toml`, `diagrams/container.toml`, `diagrams/context.toml`. `FREEZE.sha256` of v4 is not copied.

**Format:** the summary, the answers in `SPEC.toml`, the pictures and the sections that company standards v5.0.0 asks for are
new. They add no requirement.
