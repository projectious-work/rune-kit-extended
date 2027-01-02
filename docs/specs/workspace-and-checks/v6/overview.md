# workspace-and-checks: overview (feature, v6)

Non-normative. Requirements (`WSC-NNN`) are in `requirements.md`, values in `interfaces.toml`.

## Changes from v5

`CHANGES.md` lists them. The architecture catalog can now name features of several later parts at once: a feature whose own modules do not
exist yet is announced, also when it uses modules that others have. A feature without a module of its own
says `announced = true` in the catalog. The checks of version 5 stay as they are for all code that exists.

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

## Scope and non-goals

In scope: the manifest, the structure rules and the command that checks them. Not in scope: the platform builds
(`platform-build-trial`), the compatibility record itself (`compatibility-record`) and the token contract.

## Success criteria

- Every new feature passes the checks, each merged on its own and in any order.
- `cargo xtask check` reports the same as before for everything else.

## Assumptions and dependencies

- `compatibility-record@v3`, which is approved together with this version.
- `rune-kit-extended-architecture@v9`, which is approved together with this version.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Announced features are found by comparing the catalog with the manifest and the files | a list of them in this specification | each new module would need a new version of the checks |
| `xtask` names the version of the architecture that it reads | always the highest frozen one | freezing an architecture would change the checks without a change of code and tests |
| The theme is pinned by commit | by tag | a tag can be moved |

## Risks

| Risk | Level | Response |
|---|---|---|
| Someone deletes a whole feature, and it counts as announced | low | its tests and the compatibility record fail |
| The theme names this crate under another name | low | review; the rule reads the package name, not the alias |

## Open points

None.

## Release and rollback

Nothing for hosts. The checks change with the merge; taking the commit back restores version 4.
