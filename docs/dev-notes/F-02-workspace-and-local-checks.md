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

## 2026-12-21 Post-integration review

**Roadmap item:** F-02. **Specification:** `workspace-and-checks@v1` (frozen), basis
`rune-kit-extended-architecture@v1` (frozen); neither changed. **Branch:** `fix/f-02-review-findings`.
**Reader:** contributors who change `xtask` or plan `workspace-and-checks@v2`.

An independent conformance review of the merged implementation reported twelve findings. Each fixed
finding has a negative test in `xtask/tests/review_findings.rs` (named `f<N>_...`) that fails on
`main` at `192e6ca` and passes now, or a unit test where noted.

| # | Finding | Fix |
|---|---|---|
| F1 | `cargo check`, `cargo tree` and `cargo metadata` in the fitness functions ran without `--locked`, so a run could rewrite the checked root's `Cargo.lock` | All three pass `--locked`; a lock file that does not fit the manifests fails the function with one violation line and the lock stays byte-identical |
| F2 | Path rules matched token pairs and missed groups: `use std::{fs, env};`, `use rune::text::{measure};`, `pub use rune_kit::{self, *};` | `no-ambient-access`, `render-boundary` (`text::measure`), `no-literal-color` and `no-glob-reexport` use the expanded paths of `scan::paths`; the scanner marks globs (`::*` and `*` in a group) and no longer reads a keyword as a path segment, so `use ::std::{net};` is the absolute path `::std::net` |
| F3 | `build-settings` compared dependencies and features only in part | `[dependencies]` and `[dev-dependencies]` are compared exactly with `manifest.dependencies` and `manifest.dev_dependencies` (versions, features as sets); build and target dependency sections are violations; each feature must enable exactly its `enables`, `rune-kit/<f>` for its `rune_kit_features` and `dep:jiff` where `manifest.jiff_features` lists it, so `rune/...`, `rune?/...`, `rune-kit?/...` and extra features fail; dev Rune must have exactly `rune_features` and `rune_test_features` |
| F4 | `module-dependencies` did not check that the catalog graph is acyclic (`RKA-005`, architecture `[[fitness]]`) | A cycle in `depends_on` plus `optional_depends_on` is a violation of the architecture catalog file, naming the cycle |
| F5 | The scanner ended the character literal `'\''` at the escaped quote, which could hide code | The character after a backslash belongs to the escape; unit test `escaped_quote_in_char_literal_ends_the_literal` and test `f5_...` |
| F6 | The layers `model` and `view` were hard-coded | Layers, their directories and layer files come from `[[layer]]` `id` and `path`; module identities must name a catalog layer |
| F7 | Multi-line Cargo errors were printed as several lines; a missing `src/`, an unreadable module file and missing catalog tables or keys were swallowed or defaulted | Messages are printed as one line (line breaks become ` / `); these cases are setup errors (`xtask: <reason>`, exit 1); the catalog loader requires every table, list and key it reads, so for example no `[[module]]` or no budget key fails instead of passing vacuously or giving limit 0 |
| F8 | `check extra` and `budget x` said "unknown command" | They say `<command> takes no arguments`, exit 2; an unknown command is named |
| F9 | Source collection followed symbolic links out of the root | Collection uses the entry's own file type: a symbolic link under `src/` (file or directory, also `src` itself) is **reported as a violation** of each source-scanning function and not followed; `module-layout` and `no-unsafe` read their files the same way. Reported rather than skipped, because Cargo would compile the linked file |
| F10 | `budget` opened `tests/smoke.rs` for appending to set its time | Opened for writing only, without append or truncation; unit test `touch_keeps_the_content_and_sets_the_time` (it cannot fail on the old code, whose content also stayed the same; the change removes the append access) |
| F11 | `feature-matrix` reads warnings from Cargo's JSON messages instead of `RUSTFLAGS=-D warnings` as the spec says | Not changed. Method: `cargo check --locked --lib --message-format=json` per feature set; a `compiler-message` of level `warning` or `error` whose `package_id` is `rune-kit-extended` is a violation; Cargo replays cached messages of fresh units, so warm runs report them too. Setting `RUSTFLAGS` would rebuild Rune per flag change |
| F12 | `crate_names` read only `[dependencies]` and `[dev-dependencies]` | `[target.<cfg>.dependencies]` and `[target.<cfg>.dev-dependencies]` count too |

**Left for `workspace-and-checks@v2`:**

- F8: `--help` is not specified; adding it needs a spec change (`usage_errors` lists what exits 2).
- F10: `WSC-023` says `xtask` writes only under `target/`, but `WSC-021`'s rebuild measurement needs a
  change to a test file; v2 should name the probe file's modification time as the one exception.
- F11: the rule of `feature-matrix` names `RUSTFLAGS=-D warnings`; v2 should name the JSON method
  above, which is equivalent for the crate's own warnings.
- F4: the feature spec's rule of `module-dependencies` should name the acyclic check that the
  architecture catalog requires.
- Not part of the findings: `build-settings` reads `Cargo.toml`, `Cargo.lock` and
  `.cargo/config.toml` without the symbolic-link check of F9; v2 could extend `WSC-023`'s reading rule to
  them.

## 2026-12-22 Version 2 and the verification of the review fixes

**Roadmap item:** F-02. **Specification:** `workspace-and-checks@v2` (frozen), basis
`rune-kit-extended-architecture@v2` (frozen). **Branch:** `feat/e0-impl`. **Reader:** contributors who
change `xtask` or add a fitness function or command.

**Implemented behavior.**

- The manifest has the development dependencies of v2, also the target-specific ones, and `upstream` and
  `trial` are excluded from the workspace. `build-settings` compares every dependency section exactly.
- The pinned revision is `rev` of `[dependencies] rune`. `one-rune-revision` checks every dependency
  from the Rune repository in `Cargo.toml` and every locked Rune package against it.
- Fitness functions of frozen feature specifications are read from their catalogs
  (`xtask/src/extension.rs`). To implement one, add it to `EXTENSIONS` in `xtask/src/fitness/mod.rs`;
  until then it is printed as skipped. `capability-matrix-paths` (F-01) is implemented.
- `-h`, `--help` and `<command> --help` print the usage. A new command adds its line to `USAGE` and to
  `asks_for_help` in `xtask/src/main.rs`.

**Defects repaired**, found when the review fixes of the entry above were verified; each has a test in
`xtask/tests/verification_findings.rs` that failed before:

- The scanner missed a path after `..` and an absolute path after `->`, `=>` or a lifetime, read an
  alias in a group as a path, stopped at a group inside a group, and split `std::r#fs`.
- A missing or malformed `.cargo/config.toml` or `Cargo.lock`, or a source that cannot be read, stopped
  the whole run. It is now a violation and the other functions run. A catalog that cannot be read and a
  missing `src/` remain setup errors.
- A link was only noticed as the last part of a path. All files are now read through
  `xtask/src/files.rs`, which looks at every part.
- An unknown name in `depends_on` passed; messages could span lines or hold absolute paths.

**Limits.** The scanner is still textual. It does not check nested workspaces (`upstream/`, `trial/`)
for the pinned revision (`WSC-027`): no rule of the catalog names them.

