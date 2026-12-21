# workspace-and-checks: acceptance journeys (feature, v1)

Each journey is observable; the cited requirements make it testable.

## J1 Check a clean checkout

1. Clone the repository and run `cargo xtask check`: the steps `fmt`, `clippy`, `doc`, `test` and
   `fitness` print `ok`, three catalog functions print `skip` with their roadmap items, the summary
   says 0 failed, and the exit code is 0 (`WSC-012`, `WSC-013`, `WSC-014`, `WSC-020`).
2. `cargo tree` shows two workspace packages, `rune-kit-extended` and `xtask`, and the crate does not
   depend on `xtask` (`WSC-001`).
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
   `jiff` nor `rune-markdown` is in the dependency tree (`WSC-018`).

## J4 Build with the bundled linker

1. On Linux without `ld.lld` on the `PATH`, `cargo build` succeeds, and the binary's `.comment` section
   names LLD (`WSC-010`).
2. With `ld.lld` on the `PATH`, that one is used (`WSC-010`).
3. The README shows hosts the profile (`WSC-011`).
4. The script passes its arguments unchanged and starts only `cc`, `rustc` and the linker (`WSC-024`).

## J5 Measure the build budget

1. `cargo xtask budget` empties `target/budget`, builds the tests with all features, changes the
   modification time of one test file, builds again and prints the budget line (`WSC-021`).
2. `docs/performance.md` has an entry with date, machine, Rune revision, both times and the budget
   (`WSC-022`).
3. During the run, `xtask` starts only `cargo` and `rustc` and writes only under `target/` (`WSC-023`).
