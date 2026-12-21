# platform-build-trial: requirements (feature, v1)

Normative, *EARS* style. IDs `PBT-NNN` are unique in this slug and never reused. Names, paths, commands,
rules and output formats are in `interfaces.toml`, which prevails for those values. **Catalog** means
`docs/specs/rune-kit-extended-architecture/v1/interfaces.toml`. **The crate** is used as in
`rune-kit-extended-architecture@v1`. **The trial** means the command `cargo xtask platform`. **Target**
means an entry of `target` in the catalog, named by its `triple`. **Feature set** means an entry of
`feature_sets`. **Cell** means one target with one feature set. **Host** means the target triple of the
machine the trial runs on. **Step** means an entry of `steps`.

## Matrix

- **PBT-001** The trial SHALL run, for each selected target in the order of `target` in the catalog,
  each selected feature set that applies to the target in the order of `feature_sets`, and for each
  cell the steps of `steps` in their order.
- **PBT-002** The trial SHALL read the targets and the feature names from the catalog (`target` and
  `feature`), not from a copy.
- **PBT-003** Each feature set SHALL pass the Cargo arguments of `feature_sets` and apply only to the
  targets listed there.
- **PBT-004** The options `--target <triple>` and `--features <set>` SHALL select targets and feature
  sets as `options` defines, with the defaults defined there. If a value is unknown or the selection
  contains no cell, then the trial SHALL print the reason and the known values and exit with 2.

## Steps

- **PBT-005** Each step SHALL run the Cargo command of `steps` with the common arguments of
  `step_arguments`, in the build folder of `build_folder`.
- **PBT-006** The trial SHALL determine the host as `host` defines. A step SHALL run only where
  `host_rules` allow it for the host and the target. Otherwise the trial SHALL report the step as
  skipped with the reason of `skip_reasons`.
- **PBT-007** If the standard library of a target is not installed, as `host.standard_library`
  detects, then every step of that target SHALL be skipped with the reason `no-std`.
- **PBT-008** Where a `cross_linker` entry applies to the host and the target and its program is found
  on the `PATH`, the steps `build`, `build-tests` and `headless` SHALL run with the environment
  variable of that entry set to the program. If the program is not found, then those steps SHALL be
  skipped with the reason `no-cross-linker`.
- **PBT-009** The trial SHALL pass its environment to Cargo unchanged, except for the variables that
  `build_folder` and `cross_linker` set.
- **PBT-010** When a step fails, the later steps of the same cell SHALL be skipped with the reason
  `after-failure`. All other cells SHALL still run.

## Output, levels and exit

- **PBT-011** The trial SHALL print one line per step, one level line per cell, one time line per
  target and a summary line, in the formats and order of `output`.
- **PBT-012** When a step fails, the trial SHALL print at most 10 detail lines for it, then the path
  of its log, as `output.detail` defines. Every run step SHALL write the complete output of its Cargo
  command to the log file of `build_folder`.
- **PBT-013** The seconds of a step SHALL be the wall-clock time from starting its Cargo command to its
  end, printed with one decimal. The seconds of a target SHALL be the sum over its steps.
- **PBT-014** The trial SHALL compute the level of each cell as `levels` defines.
- **PBT-015** The trial SHALL exit with 0 when no step failed, 1 when a step failed or a setup error
  occurred, and 2 when its arguments are wrong. A skipped step SHALL NOT fail the run.

## Plan and timing

- **PBT-016** With `--plan`, the trial SHALL print one plan line per step in the order of `PBT-001`,
  stating whether it would run or be skipped and why, and SHALL start no Cargo command and write no
  file.
- **PBT-017** The option `--host <triple>` SHALL be accepted only together with `--plan`, and SHALL
  make the plan for that host as `host.assumed` defines. Without `--plan`, it SHALL be a usage error.
- **PBT-018** With `--cold`, the trial SHALL empty the build folder of each selected target before the
  first step of that target, and mark the results of the first feature set run for it as cold.

## Record

- **PBT-019** With `--record`, after the last step, the trial SHALL write `record.path` in the format
  of `record`: each run cell SHALL replace the entry with the same `host`, `target` and `features`,
  every other entry SHALL be kept unchanged, and the entries SHALL be sorted as `record.order` defines.
  The trial SHALL then print the line `output.recorded`.
- **PBT-020** Each entry SHALL have the fields of `record.entry` with the values and sources defined
  there.
- **PBT-021** The option `--machine <label>` SHALL set the field `machine` of the run's entries. A
  label that `options` does not allow SHALL be a usage error. Without the option, the default of
  `record.entry.machine` SHALL apply.
- **PBT-022** If `--record` is given and the existing record cannot be read as `record` defines, then
  the trial SHALL report a setup error before the first step and SHALL leave the file unchanged.
- **PBT-023** The trial SHALL write the record only with `--record` and never with `--plan`. It SHALL
  write it also when a step failed.

## Gate and documentation

- **PBT-024** The trial SHALL NOT be a step of `cargo xtask check`, and `cargo xtask check` SHALL NOT
  start it.
- **PBT-025** When this feature is completed, `record.path` SHALL hold one entry for every cell of the
  full matrix (`options.features`) on the host `aarch64-unknown-linux-gnu`, written by one run with
  `--cold` and `--record`.
- **PBT-026** `CONTRIBUTING.md` SHALL have the section of `document.contributing`.

## Security and data

- **PBT-027** The trial SHALL start no process other than `cargo` and `rustc`. Cargo itself starts
  compilers, linkers and test binaries.
- **PBT-028** The trial SHALL write only under the folder `target/platform/` of the repository and,
  with `--record`, the file `record.path`. It SHALL read only files of the repository, its Git
  metadata, the directory that `host.standard_library` names, and the presence of programs on the
  `PATH`.
- **PBT-029** The record SHALL contain no absolute path, user name or host name. The field `error`
  SHALL be redacted as `record.redaction` defines.

**External surfaces and trust boundaries (*STRIDE*):** the trial reads the repository, which a
contributor controls, and runs with the contributor's rights; it is a development tool, not part of the
library. It compiles and, for `headless`, runs the crate's tests and those of its dependencies, which is
what `cargo test` already does in the fast gate; dependencies are pinned by the committed lock file
(`--locked`, `RKA-009`). Fetching dependencies for another target is Cargo's and uses the same sources;
this version adds no download of its own. Threats: *tampering* with the record by hand is visible in
review, because it is a committed file; *information disclosure* through the committed record is
prevented by `PBT-029`; a cross linker found on the `PATH` runs with the contributor's rights, as any
program on the `PATH` does.

**Data and class:** source code, build output and build results of this public repository; class
public. The machine label is chosen by the person running the trial and is public. **Retention:** build
output and logs in `target/platform/`, removed by `cargo clean` or by deleting the folder; the record is
kept in Git. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections of its own) and `SDC-018` (no
cryptography).
