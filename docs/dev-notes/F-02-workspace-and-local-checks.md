# F-02 Workspace and local checks: development note

## 2026-12-21 First implementation

**Roadmap item:** F-02. **Specification:** `workspace-and-checks@v1` (draft), basis
`rune-kit-extended-architecture@v1` (draft). **Status:** implemented on `feat/f-02-workspace-and-checks`;
the item stays `planned` until its specification is frozen (`RMP-017`). **Reader:** contributors and
agents who change the crate or its checks.

**Implemented behavior.** The crate exists with all 22 modules of the architecture catalog as documented
empty files, compiled per feature as the catalog says, all 14 Cargo features, the pinned Rune revision
and the build settings of ADR-0007. `cargo xtask check` runs formatting, Clippy, documentation, tests and
twelve fitness functions; `cargo xtask fitness` and `cargo xtask budget` run parts. The checks read the
architecture catalog directly, so a new module table needs no code change.

**Decisions and deviations.**

- Linux builds link through `scripts/cc-lld.sh` with the `lld` inside the Rust toolchain. No system
  package and no container change are needed, so `RKA-078`'s container clause holds already. Plain
  `cargo build` uses it too.
- The source scanner is textual: it removes comments and literals and resolves `crate::`, `self::`,
  `super::` and groups. `use crate::{...}` is forbidden in module files, as the specification says.
- `feature-matrix` reads warnings from Cargo's JSON messages instead of setting `RUSTFLAGS`, which would
  rebuild Rune for every flag change.
- `xtask` has its own `clippy.toml`: the library's ban on file, process and clock calls does not apply to
  a development tool.

**Specification corrections found while implementing** (all on the specification branch, before any
freeze): the single-feature `cfg` form (Clippy rejects `any()` with one element); the rule for
`rune-markdown` (Rune Kit's `mermaid` enables its `markdown`); `linux_targets` was inside the `[profile]`
table, which made the linker check pass without checking anything; output streams, order and usage
errors were open.

**Tests.** 87 acceptance tests in `xtask/tests/`, written from the specification by a separate session
that did not see the implementation; 3 are ignored by default (full fitness run, two linker builds) and
pass with `--ignored`. Plus unit tests of the scanner and path resolution. A warm `cargo xtask check`
takes 11 s; the feature matrix alone 55 s cold, 9 s warm (container disk, 6 jobs).

**Known gaps.** `cargo xtask check` itself (WSC-012), the budget command (WSC-021 to WSC-023) and the
programs the linker script starts (WSC-024) are checked by running them, not by automated tests.

**Follow-up.** Fitness functions `compatibility-record` (F-36), `token-contract-complete` (F-04) and
`capability-matrix-paths` (F-01) are reported as skipped until those items deliver their documents.
