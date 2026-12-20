# Architecture decision records

One file per decision, numbered in order: `NNNN-<slug>.md`. Only the owner accepts a decision. An
accepted record is not rewritten; a later record supersedes it and says so.

| ADR | Title | Status |
|---|---|---|
| [0001](0001-architecture-style.md) | Modular monolith as architecture style | Proposed |
| [0002](0002-separate-core-crate.md) | A core crate without Rune | Proposed |
| [0003](0003-rune-revision-and-distribution.md) | One pinned Rune revision, releases as Git tags | Proposed |
| [0004](0004-own-plot-engine.md) | Own plot engine on Rune's shapes | Proposed |
| [0005](0005-host-owned-state.md) | The host owns state; views emit proposals | Proposed |
| [0006](0006-time-library.md) | `jiff` with a built-in time zone database | Proposed |
