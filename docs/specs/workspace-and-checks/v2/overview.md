# workspace-and-checks: overview (feature, v2)

Non-normative. Requirements (`WSC-NNN`) are in `requirements.md`, values in `interfaces.toml`.

## Changes from v1

Version 2 collects what the post-integration review of F-02 and the drafts of F-01, F-03, F-36, F-43 and
F-44 need from these rules (owner, 2026-12-21). Requirement identities stay; none is removed.

| Change | Requirements | Needed by |
|---|---|---|
| Nested workspaces `upstream/` and `trial/`, excluded from the root workspace | WSC-001 | F-01, F-03 |
| Development dependencies gain `cpu-boot`, `devtools`, `embedded-fonts` and `png`, and target-specific `x11` (Linux), `metal-backend` and `macos-media` (macOS), `web-browser` and `web-video` (`wasm32`) for the gallery example; `procwatch`, `serde_json` and `web-sys` for its recordings | WSC-002 | F-44 |
| Fitness functions defined by other frozen feature specifications run, and replace pending ones | WSC-015, WSC-020, WSC-025 | F-01, F-36, later F-04 |
| The pinned Rune revision is read from `Cargo.toml` instead of being written here | WSC-027, `manifest`, `one-rune-revision` | F-46, the Rune upgrade routine |
| `--help` | WSC-026 | review finding F8 |
| Listed exceptions to WSC-023: the budget's probe file, and commands added by frozen feature specifications | WSC-023 | review finding F10, F-43, F-44 |
| Symbolic links under `src/` are violations and not followed; target-specific dependencies count as crate names | WSC-023, `scan` | review findings F9, F12 |
| `module-dependencies` also checks that the catalog graph is acyclic | `fitness` | review finding F4, `RKA-005` |
| `feature-matrix` method recorded: JSON compiler messages instead of `RUSTFLAGS` | `fitness` | review finding F11 |

The budget of `build_budget` must still hold with the larger development dependencies; F-44 measures it.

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
