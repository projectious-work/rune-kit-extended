# workspace-and-checks: overview (feature, v3)

Non-normative. Requirements (`WSC-NNN`) are in `requirements.md`, values in `interfaces.toml`.

## Changes from v2

The architecture requires that view configurations can be stored under the feature `serde` (`RKA-018`) and allows the
crate `serde`, but version 2 left it out of the exact list of dependencies. Requirement identities stay.

| Change | Requirements | Needed by |
|---|---|---|
| `serde` is an optional dependency with `derive`, enabled only by the feature `serde` | WSC-002, WSC-004, `manifest` | F-08 (`DGR-009`), later F-37 |
| `feature-matrix` checks that no other feature brings it in | WSC-018, `fitness` | the same |

**Why `serde` and not code of our own:** it is the usual library for this in Rust, the company standards recommend it
(`LNG-RS-009`), and its licence, MIT or Apache-2.0, fits the crate's MIT.

**Not in this version:** the other proposals for these checks in `docs/dev-notes/E0-discovery.md`. They change how the
checks search, not what a host gets, and can follow in a later version.

## Goal

Contributors and agents check every structure rule of the architecture with one local command, and the
crate exists with all its modules and features, so that later features only fill modules in.

## What this feature delivers

- The workspace: the crate `rune-kit-extended` with every module of the architecture as an empty,
  documented file, every Cargo feature, the pinned Rune revision and the build settings of ADR-0007; the
  development package `xtask`.
- `cargo xtask check`, the fast gate of `RKA-050`, and `cargo xtask fitness` with eleven of the
  architecture's fitness functions plus `module-layout`. Three need documents of later features and are
  reported as skipped.
- `cargo xtask budget` and the first entry of `docs/performance.md`.
- `scripts/cc-lld.sh`, which links Linux builds with `lld` without a system package: the Rust toolchain
  already contains `lld`, behind its `gcc-ld` wrapper.

## Design notes

- The checks read the architecture catalog directly. When the module table changes in a new architecture
  version, the checks follow without code changes; the path names the version.
- The scanner is textual, not a Rust parser. It removes comments and literals first, so that names in
  prose do not count. Grouped crate imports are forbidden in module files, because a textual scanner
  cannot see which module they name, and the rule also helps human readers.
- `feature-matrix` is the slowest function: it type-checks the crate once per feature. Rune is compiled
  once per distinct set of Rune Kit features.

## Out of scope

The compatibility record (F-36), the token contract (F-04), the capability matrix (F-01) and the platform
builds (F-43).
