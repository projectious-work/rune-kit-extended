# upstream-inventory: acceptance journeys (feature, v1)

Each journey is observable; the cited requirements make it testable. Journeys J3 to J5 start each step
from a clean checkout, change one thing and run the named fitness function: it exits with 1 and prints
the violation line in the format of `output`.

## J1 Look up what Rune provides for a capability

1. Open the matrix and find a data grid row that cites `RKE-027`: it has an identity `data-grid.<slug>`,
   a feature of the catalog, a classification, a status and the entry `kit_table` in `Rune` (`UPI-020`,
   `UPI-021`, `UPI-022`, `UPI-024`, `UPI-025`).
2. In the inventory, the line `Rune revision:` names the pinned revision in full, and the entry
   `kit_table` lists an item path ending in `Table` and one ending in `TableState`, the feature
   `rune-kit/table`, a source link at the pinned revision and its class (`UPI-001`, `UPI-002`, `UPI-003`,
   `UPI-004`, `UPI-006`, `UPI-007`, `UPI-009`).
3. `upstream/src/kit_table.rs` names both items, and one of its tests asserts an observable result
   (`UPI-013`, `UPI-015`, `UPI-016`).
4. `cargo xtask fitness upstream-inventory` prints `ok upstream-inventory` and the summary, and exits
   with 0 (`UPI-036`, `UPI-037`).
5. For every item path in the inventory, the definition at the pinned revision in Rune's sources, the
   re-exports and modules on its path and its `impl` block carry no `#[doc(hidden)]` (`UPI-005`).

## J2 Follow a gap

1. An entry of class N has a gap, an `Issue` value and a roadmap item that exists in `roadmap.yaml`
   (`UPI-008`).
2. Its module has a doc test ```` ```compile_fail,E0603 ```` (or another error code) or a `gap_` test, and
   the test command reports it as passed (`UPI-018`, `UPI-036`).
3. If the gap's roadmap item is in `report.items`, that item's section names the entry after
   `**Gaps:**`; if its `Issue` is `not filed`, `## Upstream issues` holds a draft with title,
   reproducer, expected and actual behaviour (`UPI-031`, `UPI-033`).

## J3 Break the inventory

Run `cargo xtask fitness upstream-inventory`.

1. Shorten the revision in the line `Rune revision:` (`UPI-001`).
2. Remove the column `Gap` from a table header, or the last cell from one row (`UPI-002`).
3. Give two entries the same identity, or an entry the class `X` (`UPI-003`).
4. Write an item path as `Table` without a crate, or a feature value as `table` (`UPI-004`).
5. Remove `rune_kit::Kit::with_ext` from the entry `kit_ext`, or rename the entry `kit_timeline`
   (`UPI-006`).
6. Remove `rune-kit/zoom-pan` from every entry (`UPI-007`).
7. Set the `Gap` of an entry of class N to `—`; set the `Issue` of a gap to `—`; name the roadmap item
   `F-99` (`UPI-008`).
8. Write a source link with the 7-character revision `834d403` (`UPI-009`).

## J4 Break the evidence

Run `cargo xtask fitness upstream-inventory`.

1. Remove the `[workspace]` table from `upstream/Cargo.toml`, or set `publish = true` (`UPI-010`).
2. Enable the Rune Kit feature `sortable` that no entry lists, or turn on `rune`'s default features, or
   set another `rev` (`UPI-011`).
3. Change one Rune package in `upstream/Cargo.lock` to another revision, or add a path dependency named
   `rune-theme-test` (`UPI-012`, `UPI-011`).
4. Delete the module of one entry, or add `upstream/src/helpers.rs` (`UPI-013`).
5. Remove `#![deny(warnings)]` from `upstream/src/lib.rs` (`UPI-014`). With it in place, add an unused
   `use rune::El;` to a test module: the test command fails (`UPI-014`, `UPI-036`).
6. Remove the only use of `rune::El::on_wheel` from `upstream/src/wheel_input.rs`; writing it in a
   comment instead does not count (`UPI-015`).
7. Remove every assertion from the tests of an entry of class R, or mark its only test `#[ignore]`
   (`UPI-016`, `UPI-036`).
8. Write `std::fs::read("x")` in a module (`UPI-017`).
9. Remove the gap doc test of an entry of class N; or change its error code to one the compiler does not
   produce, so that the doc test fails (`UPI-018`, `UPI-036`).
10. Indent one line of a module wrongly (`UPI-019`).
11. Rename an item path in the inventory and in its module to `rune::El::on_wheel_typo`: the test command
    fails to compile and the function names `upstream/Cargo.toml` (`UPI-036`, `UPI-038`).

## J5 Break the matrix

Run `cargo xtask fitness capability-matrix-paths`.

1. Change the header of a table, so that no table remains (`UPI-020`).
2. Give a row the identity `grid.sort` (no such area) or the identity of another row (`UPI-021`).
3. Remove the only row that cites `RKE-032`, or cite `RKE-033` in a data grid row (`UPI-022`).
4. Remove the row `charts.ohlc`, or set its feature to `charts-core` (`UPI-023`).
5. Set a `Feature` to `charts`, a `Classification` to `reused` or a `Status` to `done` (`UPI-024`).
6. Name the entry `kit_tabel` in `Rune`, or set `Rune` of a reuse row to `—` (`UPI-025`).
7. Name the source path `src/view/../lib.rs`, a path that does not exist, or an example under `src/`
   (`UPI-026`).
8. Set a row to available without an example, or without a target; give a planned row the target
   `wasm32-unknown-unknown` (`UPI-027`).
9. Link `` [`src/lib.rs`](src/lib.rs) `` instead of `../src/lib.rs` (`UPI-028`).

## J6 Plan E0 and E1 from the report

1. The report names the pinned revision and its date (`UPI-029`).
2. It has one section per item of `report.items`, headed with id and title from `roadmap.yaml`, each with
   the five labels in order (`UPI-030`); every id after `**Builds on:**` and `**Gaps:**` is an entry
   (`UPI-031`).
3. The section of F-08 has one line per capability of `RKE-026`, `RKE-027` and `RKE-059`, each met, partly
   met or not met, with a reason (`UPI-032`).
4. It has the sections `## Upstream issues`, `## Proposed changes` and `## Questions for the owner`; each
   proposed change names the specification version or roadmap item, the change and the reason
   (`UPI-033`, `UPI-034`).
5. The implementation of this feature changes no file under `docs/specs/`, and in `roadmap.yaml` at most
   the status of F-01 (`UPI-034`).

## J7 Run the gate

1. `cargo xtask check` prints `ok capability-matrix-paths` and `ok upstream-inventory` after the functions
   that existed before, then the skipped ones; `capability-matrix-paths` is not among them, and the
   summary says 0 failed (`UPI-037`, `UPI-035`).
2. `cargo xtask fitness capability-matrix-paths upstream-inventory` prints exactly those two lines and the
   summary (`UPI-037`).
3. A violation in a table row names the document and the row's line; one in a manifest or lock file
   names the file without a line (`UPI-038`).
4. In a copy of the repository, add a Rune Kit feature to a feature of the catalog: `upstream-inventory`
   reports the feature as missing from the inventory, without a change to `xtask` (`UPI-038`, `UPI-007`).
5. During the run, `xtask` starts only `cargo` (and what Cargo starts), writes only under `target/`, and
   `upstream/Cargo.lock` is unchanged (`UPI-039`).
6. The run passes in the development container, without a GPU, a display or a theme, and no evidence
   test opens a file, a connection or a process (`UPI-017`).
7. `cargo metadata` of the workspace and `cargo tree` of the crate do not contain `upstream-evidence`,
   and `cargo test --workspace` does not compile it (`UPI-040`, `UPI-010`).

## J8 Upgrade Rune

1. Set a new revision in the workspace manifest only: `upstream-inventory` fails and names the inventory's
   revision line, `upstream/Cargo.toml` and `upstream/Cargo.lock` (`UPI-001`, `UPI-011`, `UPI-012`,
   `UPI-038`).
2. Update the evidence package and the inventory to the new revision: an item that no longer exists makes
   the test command fail in that entry's module (`UPI-036`, `UPI-015`).
