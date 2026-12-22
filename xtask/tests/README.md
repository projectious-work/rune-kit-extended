# Acceptance tests for workspace-and-checks v1

**Updated for v2:** the catalog paths, the pinned revision (read from `Cargo.toml`, `WSC-027`) and the
development dependencies of `acceptance_layout.rs`. The behaviour that v2 adds, and the defects found
when the F-02 fixes were verified, are tested in `verification_findings.rs`; `review_findings.rs`
holds the findings of the post-integration review. Both use `support/`.

These tests come from `docs/specs/workspace-and-checks/v1` (up to commit `6bbc412`, which includes the
single-feature `cfg` form and the corrected `rune-markdown` rule) and from the architecture catalog
alone. They were written without looking at any implementation. Put them in `xtask/tests/`.

**Assumed dev-dependency of `xtask`:** `toml = "0.9"`, for parsing manifests and for editing manifests
in the copies. Nothing else outside the standard library is used.

**Type-checked** with rustc 1.99.1 against a stub `xtask` binary. Clippy and rustfmt report nothing.
The tests have not been run against a real implementation.

## How the fitness tests work

Each violation test copies `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `.cargo/`,
`src/`, `scripts/`, `docs/specs/` **and `xtask/`** to `target/acceptance-tmp/<test-name>/`, skipping
any `target/` and `.git`. `xtask/` is copied as well because `cargo metadata` (used by
`no-theme-dependency`) needs every workspace member. Each test makes one change and runs
`xtask fitness --root <copy> <id>`, with the repository root as the working directory. Manifest edits
parse the file and serialize it again. `round_trip_of_manifests_keeps_build_settings_passing` checks
that this round trip alone does not fail `build-settings`. Output from stdout and stderr is read
together.

## Map: `acceptance_fitness.rs` (68 tests, 1 ignored)

| Tests | Requirements | Journey |
|---|---|---|
| `given_identities_run_only_those` | WSC-015, WSC-013 | J3.1 |
| `unknown_identity_prints_known_ones_and_exits_2`, `unknown_identity_among_known_ones_exits_2` | WSC-015, WSC-014 | J3.2 |
| `root_option_without_value_exits_2`, `unknown_option_exits_2`, `unknown_command_exits_2` | WSC-014 | – |
| `clean_checkout_passes_every_fast_function` | WSC-013, WSC-014, WSC-015 | J1.1 (fitness part) |
| `root_option_on_unchanged_copy_passes`, `root_option_reads_the_copy_not_the_checkout` | WSC-016 | J3.3 |
| `full_fitness_run_with_feature_matrix_passes` (ignored) | WSC-015, WSC-018, WSC-020 | J1.1, J3.5 |
| `model_without_rune_*` (4) | WSC-018, WSC-019 | J2.1 |
| `module_dependencies_*` (6) | WSC-018, WSC-019 | J2.2 |
| `module_layout_*` (6) | WSC-005, WSC-006, WSC-018 | J2.3 |
| `render_boundary_*` (6) | WSC-018, WSC-019 | J2.4 |
| `no_literal_color_*` (4) | WSC-018 | J2.5 |
| `no_ambient_access_*` (4) | WSC-018, WSC-019 | J2.6 |
| `no_glob_reexport_*` (3), `no_unsafe_rejects_missing_forbid` | WSC-018 | J2.7 |
| `round_trip_…`, `build_settings_rejects_*` (15) | WSC-002, WSC-004, WSC-009, WSC-010, WSC-018 | J2.8, J2.9 |
| `one_rune_revision_*` (2) | WSC-018 | J2.10 |
| `no_theme_dependency_*` (2; run cargo in the copy, no network expected) | WSC-018 | J2.11 |
| `module_dependencies_follows_catalog_depends_on`, `model_without_rune_follows_catalog_may_use`, `module_layout_follows_catalog_modules`, `build_settings_follows_catalog_build` | WSC-017 | J3.4 |

Each violation test checks exit code 1, the line `FAIL <id>`, a line `  <id>: <path>:…` (and
`:<line>: ` where a source line is known), and the summary `check: 0 passed, 1 failed, 0 skipped`.

## Map: `acceptance_layout.rs` (17 tests)

`workspace_has_crate_and_xtask_only` (WSC-001, J1.2) · `manifest_has_package_values`,
`manifest_has_dependencies`, `manifest_has_dev_dependencies`, `jiff_is_enabled_by_time_features`
(WSC-002, J1.3) · `toolchain_is_pinned` (WSC-003, J1.3) · `features_match_catalog` (WSC-004) ·
`every_module_has_documented_file` (WSC-005, static part of J1.5) ·
`module_declarations_have_cfg_attributes`, `layer_files_exist` (WSC-006) ·
`lib_rs_has_only_the_specified_items` (WSC-007, J1.4) · `manifest_has_lint_levels`,
`clippy_toml_has_settings` (WSC-008) · `manifest_has_dependency_profile` (WSC-009) ·
`cargo_config_sets_linker`, `linker_script_is_executable` (WSC-010) · `readme_shows_profile`
(WSC-011, J4.3).

## Map: `acceptance_linker.rs` (2 tests, both ignored, Linux only)

`build_without_ld_lld_on_path_links_with_lld` (WSC-010, J4.1) and `build_with_ld_lld_on_path_uses_it`
(WSC-010, J4.2). Both build `xtask` with the repository's `.cargo/config.toml` into
`target/acceptance-tmp/…` and read the ELF `.comment` section. J4.2 puts a logging `ld.lld` (which
then runs the toolchain's `rust-lld -flavor gnu`) first on the `PATH`.

## Not tested, and why

- **WSC-012, J1.1 (`check`):** too slow by instruction. **WSC-021, WSC-022, WSC-023, J5:** `budget`
  needs a cold build. `docs/performance.md` has no specified entry format to parse.
- **WSC-024, J4.4:** we could not observe "arguments unchanged" and "starts only cc, rustc and the
  linker" without tracing processes.
- **WSC-003, "equals Rune's toolchain file":** this needs Rune's sources, which are outside the
  repository.
- **J1.5 (`cargo doc`)** and **the Clippy half of J2.6:** these are `check` steps. Only their
  configuration is tested.
- **feature-matrix violations:** only one test may run it, so it has no negative test.

## Gaps in the specification (not invented here)

1. **Output stream:** stdout or stderr is not specified.
2. **Summary prefix:** `output.summary` begins with `check:`. Whether `fitness` prints that same line
   is implied by J3.1, not stated. The tests assume it does.
3. **Order of output:** the order of the ok/FAIL line, its violation lines and the order of functions
   is unspecified. Only J3.1 assumes the summary comes last.
4. **Violation messages:** apart from "names both modules" (J2.2), message text is unspecified. Line
   numbers are unspecified for manifest, lock, config and missing-file violations, and for a missing
   or wrong `cfg` (attribute line or `pub mod` line?). Those tests check only the path.
5. **Path in some violations:** for `no-theme-dependency` and for a missing module file, the path is
   not specified. Only a violation line is required.
6. **Pending ids on the command line:** whether `fitness compatibility-record` is accepted or rejected
   with exit 2 is unspecified. Skip lines are therefore only checked in the full run.
7. **Does "known identities" include the pending ones?** Unspecified. Only the 12 implemented ones are
   required.
8. **What counts as wrong arguments (WSC-014):** only `--root` without a value, an unknown option and
   an unknown command are tested. A nonexistent `--root` directory, and `xtask` without arguments, are
   unspecified.
9. **WSC-001 workspace form:** "root package is the crate" allows `members = ["xtask"]` or
   `[".", "xtask"]`. Both are accepted.
10. **WSC-002 exactness:** read as "exactly these dependencies and dev-dependencies". Lints may be in
    `[lints]` or `[workspace.lints]`.
11. **WSC-007 re-export form:** `pub use rune;` and `pub use ::rune;` are both accepted.
12. **WSC-011 README:** the heading level of "Using the crate" and whether the profile must be in a
    code block are unspecified. The test looks for the three lines anywhere in the section.
