# workspace-and-checks: overview (feature, v1)

Non-normative. Requirements (`WSC-NNN`) are in `requirements.md`, values in `interfaces.toml`.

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
