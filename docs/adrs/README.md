# Architecture decision records

One file per decision, numbered in order: `NNNN-<slug>.md`. Only the owner accepts a decision. An
accepted record is not rewritten; a later record supersedes it and says so.

| ADR | Title | Status |
|---|---|---|
| [0001](0001-architecture-style.md) | Modular monolith as architecture style | Accepted |
| [0002](0002-one-crate.md) | One crate with a model layer that does not use Rune | Accepted |
| [0003](0003-rune-revision-and-distribution.md) | One pinned Rune revision, releases as Git tags | Accepted |
| [0004](0004-own-plot-engine.md) | Own plot engine on Rune's shapes | Accepted |
| [0005](0005-host-owned-state.md) | The host owns state; views emit proposals | Accepted |
| [0006](0006-time-library.md) | `jiff` with a built-in time zone database | Accepted |
| [0007](0007-build-settings.md) | Lean build settings | Accepted |
| [0008](0008-scenes-and-simulation-packages.md) | Scenes and simulation in packages of their own | Accepted; "no engine" superseded by 0010 |
| [0009](0009-projectious-theme-dependency.md) | This crate knows the projectious.work theme, not the reverse | Proposed |
| [0010](0010-engine-core-without-editor.md) | An engine core without an editor, drawn by a renderer of our own | Accepted |
| [0011](0011-stability-from-1-0.md) | What stays stable from version 1.0 | Accepted |
| [0012](0012-a-feature-for-each-part.md) | Each part is a Cargo feature, and areas are bundles | Proposed |
