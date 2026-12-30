# compatibility-record: acceptance journeys (feature, v3)

Each journey is observable; the cited requirements make it testable. "Copy" means a copy of the
repository checked with `cargo xtask fitness --root <copy> compatibility-record`, as `WSC-016` allows.

## J1 A theme author reads the record

1. Open `compatibility.toml` at a release tag: it parses as TOML, has `schema = 1` and every key of
   `record_key`, and no other (`CRC-001`, `CRC-002`).
2. Its `version` is the tag's version, and `rune.rev` is the full revision that every Rune package of
   `Cargo.lock` comes from (`CRC-003`, `CRC-004`, `CRC-025`).
3. `rune.packages` is `["rune", "rune-font", "rune-kit", "rune-markdown"]`; the author pins those that they use at `rune.rev` (`CRC-005`).
4. `features.diagrams.rune_kit` is `["menu", "mermaid", "node-graph", "zoom-pan"]`, and
   `features.export.rune_kit` is empty (`CRC-006`).
5. `toolchain` and `msrv` are both the channel of `rust-toolchain.toml` (`CRC-007`).
6. Each entry names target, os, architecture, graphics, tier, level, result, date, version and host;
   every target of the architecture catalog appears; the web has one entry for WebGPU and one for
   software drawing, both with `rune_features = ["web-browser"]` (`CRC-008`, `CRC-011`, `CRC-012`).
7. The README section `## Compatibility` names the file and the revision and shows the dependency lines
   to copy (`CRC-023`).

## J2 Break the record

Each step starts from a copy that passes and changes one thing. The function prints
`FAIL compatibility-record` and the violation line of the rule, in the format of the checks catalog,
naming the file without a line, and the exit code is 1 (`CRC-018`).

1. Delete `compatibility.toml`: only `R1` is reported. Write `version = ` without a value: only `R1`
   (`CRC-001`, `CRC-019`).
2. Add `rune.branch = "main"`, or set `schema = 2`: `R2` (`CRC-002`).
3. Change `version` in `Cargo.toml` only: `R3` (`CRC-003`).
4. Change the `rev` of `rune` in `Cargo.toml` only, or one Rune package in `Cargo.lock` only: `R4`
   (`CRC-004`). Shorten `rune.rev` to 12 characters: `R4`.
5. Remove `rune-kit` from `rune.packages`, or list the packages unsorted: `R5` (`CRC-005`).
6. Add a Cargo feature `extra = []` to `Cargo.toml` only, or add `rune-kit/chart` to `patterns` in
   `Cargo.toml` only: `R6` (`CRC-006`).
7. Set `msrv = "1.98.0"`, or change the channel in `rust-toolchain.toml` only: `R7` (`CRC-007`).
8. In one entry, set `os = "Linux"` for `aarch64-apple-darwin`; or `graphics = "OpenGL"`; or
   `target = "no-such-target"`; or `rune_features = ["no-such-feature"]`; or `date = "yesterday"`; or
   remove `host`: `R8` each (`CRC-008`).
9. Set `level = "headless"` on an entry with `linked = false`: `R9` (`CRC-010`).
10. Duplicate the WebGPU entry: `R10` (`CRC-011`).
11. Remove every entry of `x86_64-pc-windows-msvc`: `R11` (`CRC-012`).
12. Set `result = "failed"` on a supported entry at level `build`: `R12`. Set every Linux entry to level
    `build`: `R12` for the first supported entry (`CRC-013`).
13. Set `tier = "supported"` on an `aarch64-apple-ios` entry of level `build`: `R13`. Set also `level = "inspected"` and
    `linked = true`: no violation (`CRC-014`).
14. Set `version = "0.2.0"` in `Cargo.toml` and in the record, but not in the entries: `R14` for each
    entry (`CRC-015`).
15. Remove the revision from the README section: `R15` (`CRC-023`).
16. Add a section `## [0.0.0]` to `CHANGELOG.md` without the revision: `R16`; add the first 12
    characters of `rune.rev`: no violation (`CRC-024`).
17. The fixture `fixtures/compatibility.toml`, placed as `compatibility.toml` in a copy whose
    version, features, toolchain and Rune revision are those of the fixture, with the sections of
    `document`, passes (`CRC-018`).

## J3 Run the gate

1. `cargo xtask check` on a clean checkout prints `ok compatibility-record` after `ok build-settings`
   and before the line of `token-contract-complete`; it is not counted as skipped (`CRC-020`).
2. `cargo xtask fitness compatibility-record` prints exactly its line and the summary (`CRC-021`).
3. `cargo xtask fitness no-such-check` lists `compatibility-record` among the known identities and exits
   with 2 (`CRC-021`).
4. In a copy, rename `x86_64-pc-windows-msvc` to `aarch64-pc-windows-msvc` in the architecture
   catalog's `[[target]]`: `R11` names the new triple, without a change to `xtask` (`CRC-022`).
5. During the run, the function starts only `cargo` and `rustc` and writes no file (`CRC-026`).

## J4 Record platform results

1. The first commit of the record holds, for each target, the level and result that the platform build
   trial F-43 reached, with its date and machine kind (`CRC-017`).
2. A contributor runs the headless suite on Linux: the entry of that Linux target changes to level
   `headless`, `linked = true` and the day of the run, in the same pull request (`CRC-009`, `CRC-010`,
   `CRC-016`).
3. The owner runs the gallery on the Mac and reports a fault: the entry of `aarch64-apple-darwin` gets
   level `inspected`, `result = "failed"` and a `note`; its tier becomes `investigated` or a fix follows
   (`CRC-009`, `CRC-013`, `CRC-016`).
4. Every `host` and `note` names a kind of machine or fault and no name or address (`CRC-027`).

## J5 Release

1. Set the version to `0.1.0` in `Cargo.toml` and the record: the gate fails with `R14` until each
   configuration has been run again and its entry carries `0.1.0` (`CRC-015`, `CRC-009`).
2. Add `## [0.1.0]` to `CHANGELOG.md` with the Rune revision's first 12 characters (`CRC-024`).
3. Tag `v0.1.0`: `git show v0.1.0:compatibility.toml` has `version = "0.1.0"`, and
   `cargo xtask fitness compatibility-record` passes on the tagged commit (`CRC-025`).

## J6 The theme

1. While `Cargo.toml` has no `rune-theme-projectious`, the record has no table `theme`, and the function passes. Add the table: `R17`
   (`CRC-028`).
2. With the dependency, the record names package, address and commit. Remove the table, change the commit in one of the two
   files, or shorten it: `R17` (`CRC-028`).
3. `rune.packages` and `rune.git` do not mention the theme, and the function does not compare its commit with that of Rune
   (`CRC-004`, `CRC-005`).
4. At a release, `theme.tag` names the tag, and `git ls-remote` of the theme gives `theme.rev` for it (`CRC-029`).

## Verification

A requirement stands at the first journey that shows it.

| Requirements | Method | Proof |
|---|---|---|
| `CRC-001` to `CRC-008`, `CRC-011`, `CRC-012`, `CRC-023` | test | journey J1 |
| `CRC-010`, `CRC-013` to `CRC-015`, `CRC-018`, `CRC-019`, `CRC-024` | test | journey J2 |
| `CRC-020` to `CRC-022`, `CRC-026` | test | journey J3 |
| `CRC-009`, `CRC-016`, `CRC-017`, `CRC-027` | inspection | journey J4 |
| `CRC-025` | test | journey J5 |
| `CRC-028` | test | journey J6 |
| `CRC-029` | inspection | journey J6 |
