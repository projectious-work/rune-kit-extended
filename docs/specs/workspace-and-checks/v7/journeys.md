# workspace-and-checks: acceptance journeys (feature, v7)

Each journey is observable; the cited requirements make it testable.

## J1 Check a clean checkout

1. Clone the repository and run `cargo xtask check`: the steps `fmt`, `clippy`, `doc`, `test` and
   `fitness` print `ok`, a catalog function that no frozen specification defines yet prints `skip` with its roadmap item,
   the summary says 0 failed, and the exit code is 0 (`WSC-012`, `WSC-013`, `WSC-014`, `WSC-020`).
2. `cargo tree` shows as workspace packages only `rune-kit-extended`, `xtask` and those of `companion_packages`, and the crate
   depends on none of them, apart from the TeX engine with the feature `latex-engine` (`WSC-001`).
3. The manifest has the values of `manifest`, and `rust-toolchain.toml` pins 1.99.1, as Rune does
   (`WSC-002`, `WSC-003`).
4. `src/lib.rs` forbids unsafe code and re-exports `rune` and `rune_kit` (`WSC-007`).
5. `cargo doc` documents every module of the catalog, each with its documentation comment (`WSC-005`).

## J2 Break a rule

Each step starts from a clean checkout and runs `cargo xtask fitness`; it exits with 1 and prints the
violation line in the format of `output`.

1. Add `use rune_kit::Kit;` to `src/model/grid.rs`: `model-without-rune` (`WSC-018`).
2. Add `use crate::view::grid::X;` to `src/view/charts.rs`: `module-dependencies` names both modules
   (`WSC-018`, `WSC-019`). Add `use crate::{view::grid};` instead: the same function fails.
3. Remove the `cfg` attribute of `model.time` in `src/model/mod.rs`: `module-layout` (`WSC-006`).
4. Use `canvas` in `src/view/grid.rs`: `render-boundary`. Write `canvas` in a comment or a string
   instead: no violation (`WSC-019`).
5. Write `Color::hex(0x336699)` in `src/view/charts.rs`: `no-literal-color`.
6. Write `std::fs::read("x")` in `src/model/base.rs`: `no-ambient-access`; Clippy also rejects it
   (`WSC-008`).
7. Write `pub use rune_kit::*;` in `src/lib.rs`: `no-glob-reexport`. Remove `#![forbid(unsafe_code)]`:
   `no-unsafe`.
8. Turn on Rune's default features, or set `debug = true` in the profile, or remove the linker of one
   Linux target: `build-settings` (`WSC-009`, `WSC-010`).
9. Add `"rune-kit/chart"` to the feature `patterns`: `build-settings` (`WSC-004`).
10. Change one Rune package in `Cargo.lock` to another revision: `one-rune-revision`.
11. Add a path dependency on a package named `rune-theme-test`: `no-theme-dependency`.

## J3 Run parts of the gate

1. `cargo xtask fitness no-unsafe build-settings` prints exactly those two lines and the summary
   (`WSC-015`).
2. `cargo xtask fitness no-such-check` prints the known identities and exits with 2 (`WSC-015`,
   `WSC-014`).
3. `cargo xtask fitness --root <copy>` on a copy with a violation reports it, while the checkout itself
   passes (`WSC-016`).
4. Change a module's `depends_on` in the catalog: the result of `module-dependencies` follows the
   catalog without a change to `xtask` (`WSC-017`).
5. `cargo xtask fitness feature-matrix` type-checks each feature alone; with only `patterns`, neither
   `jiff` nor `rune-markdown` is in the dependency tree, and `rune-font` is no direct dependency (`WSC-018`).

## J4 Build with the bundled linker

1. On Linux without `ld.lld` on the `PATH`, `cargo build` succeeds, and the binary's `.comment` section
   names LLD (`WSC-010`).
2. With `ld.lld` on the `PATH`, that one is used on `aarch64`; on `x86_64` the toolchain's own stays in use (`WSC-010`).
3. The README shows hosts the profile (`WSC-011`).
4. The script passes its arguments unchanged and starts only `cc`, `rustc` and the linker (`WSC-024`).

## J5 Measure the build budget

1. `cargo xtask budget` empties `target/budget`, builds the tests with all features, changes the
   modification time of one test file, builds again and prints the budget line (`WSC-021`).
2. `docs/performance.md` has an entry with date, machine, Rune revision, both times and the budget
   (`WSC-022`).
3. During the run, `xtask` starts only `cargo` and `rustc` and writes only under `target/` (`WSC-023`).

## J6 Changes of version 2

1. `Cargo.toml` lists `upstream`, `trial` and `examples/mobile` in `workspace.exclude`; each holds a workspace of its own,
   and `cargo xtask check` neither builds nor scans them (`WSC-001`).
2. The manifest has the development dependencies of `manifest`, including the target-specific `rune`
   entries for Linux, macOS and `wasm32`; adding any other target-specific dependency fails `build-settings`
   (`WSC-002`).
3. `cargo xtask --help` and `cargo xtask fitness --help` print the usage of `output.help` to standard
   output and exit with 0 (`WSC-026`).
4. With a frozen feature specification whose catalog defines a fitness function `x-demo`, `cargo xtask
   fitness` prints `skip x-demo: <item>` after the functions of `fitness` and accepts `x-demo` on the command
   line; when such a specification defines `compatibility-record`, it is handled at its pending position, and
   runs there once `xtask` implements it
   (`WSC-015`, `WSC-020`, `WSC-025`).
5. A symbolic link `src/model/base.rs` pointing outside the repository is reported by every
   source-scanning function and its target is not read (`WSC-023`).
6. `cargo xtask budget` leaves `tests/smoke.rs` byte-identical and changes only its modification time
   (`WSC-021`, `WSC-023`).
7. A catalog whose `depends_on` forms a cycle fails `module-dependencies`, naming the cycle (`WSC-018`).
8. Change `rev` of `rune` and `rune-kit` in `Cargo.toml` to another full hash and update the lock file: the
   gate passes without a change under `docs/specs/`. Change only one of them, or shorten it:
   `one-rune-revision` fails (`WSC-027`).

## J7 Changes of version 3

1. The manifest has `serde`, optional, with `derive`, and the feature `serde` enables it. Removing `optional = true`
   or enabling `dep:serde` in another feature fails `build-settings` (`WSC-002`, `WSC-004`).
2. Without the feature `serde`, `cargo tree -e normal --depth 1` does not list `serde`; with it, it does (`WSC-018`).

## J8 Changes of version 4

1. In a checkout without `src/view/themes.rs` and without the feature `themes`, `cargo xtask fitness` passes. Declare the
   feature only: `module-layout` names the missing file. Add the file only: `build-settings` names the missing feature
   (`WSC-028`).
2. Write `Color::srgb(…)` in `src/view/themes/table.rs`: `no-literal-color` reports nothing. Write it in `src/view/charts.rs`: `no-literal-color`
   (`WSC-018`).
3. Make the dependency on `rune-theme-projectious` not optional, name it in another feature, or pin a commit of the theme that
   depends on `rune-kit-extended`: `no-theme-dependency` fails (`WSC-002`, `WSC-018`). Shorten its
   `rev`: `build-settings` (`WSC-002`).
4. `cargo xtask fitness feature-matrix` finds the theme in the dependency tree of `theme-projectious` alone and of no other
   feature (`WSC-018`).
5. Leave `rune/woff2` out of the feature `theme-projectious`, or add it to another feature: `build-settings` (`WSC-004`).

## J9 Changes of version 5

1. Build with one of the new features that use dates: `jiff` is in the tree. Build with `mobile` only: it is not (`WSC-004`).
2. In a package `crates/demo`, leave out `#![forbid(unsafe_code)]`: `no-unsafe`. Read a file: `no-ambient-access`; in `crates/adapter-demo` it
   is allowed. Name another Rune revision: `one-rune-revision`. Leave it out of the members, or leave out its lints: `build-settings`
   (`WSC-029`).

## J10 Changes of version 6

1. Name a feature in the architecture catalog with one new module and one that an existing feature lists, and a second one without modules
   and with `announced = true`. `cargo xtask fitness` passes, and nothing asks for the features, the module or a dependency that only they
   have.
2. Add the file of the new module: `build-settings` names the first feature as missing. Remove the file and declare the first feature:
   `module-layout` names the missing file (`WSC-028`).
3. Name a feature without modules and without `announced`: `build-settings` names it as missing. Declare one with `announced = true` and
   without what its entry enables: `build-settings` names the difference (`WSC-028`).

## Verification

A requirement stands at the first journey that shows it.

| Requirements | Method | Proof |
|---|---|---|
| `WSC-001` to `WSC-003`, `WSC-005`, `WSC-007`, `WSC-012` to `WSC-014`, `WSC-020` | test | journey J1 |
| `WSC-006`, `WSC-008`, `WSC-009`, `WSC-018`, `WSC-019` | test | journey J2 |
| `WSC-015` to `WSC-017` | test | journey J3 |
| `WSC-010`, `WSC-011`, `WSC-024` | test | journey J4 |
| `WSC-021` to `WSC-023` | test | journey J5 |
| `WSC-025` to `WSC-027` | test | journey J6 |
| `WSC-004` | test | journey J7 |
| `WSC-028` | test | journeys J8 and J10 |
| `WSC-029` | test | journey J9 |
