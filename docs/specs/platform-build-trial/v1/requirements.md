# platform-build-trial: requirements (feature, v1)

Normative, *EARS* style. IDs `PBT-NNN` are unique in this slug and never reused. Numbers missing below
were used in earlier drafts and stay retired. Commands, rules and formats are in `interfaces.toml`, which
prevails for those values. **Catalog** means
`docs/specs/rune-kit-extended-architecture/v2/interfaces.toml`. **The crate** is used as in
`rune-kit-extended-architecture@v2`. **The trial** means the command `cargo xtask platform`. **Target**
means an entry of `target` in the catalog, named by its `triple`. **Host** means the target triple of the
machine the trial runs on. **Step** means an entry of `steps`.

## Run

- **PBT-001** For each target, in the order of the catalog, the trial SHALL run the steps of `steps` in
  their order, with all features of the crate together. It SHALL read the targets from the catalog, not
  from a copy.
- **PBT-005** Each step SHALL run its Cargo command as `steps` and `cargo_run` define, and SHALL pass the
  trial's environment to Cargo unchanged.
- **PBT-006** If a rule of `skip` applies to a step, then the trial SHALL skip the step with the reason
  of that rule.
- **PBT-010** If a step fails, then the trial SHALL skip the later steps of the same target and SHALL
  still run all other targets.

## Output

- **PBT-011** The trial SHALL print one result line per step and then a summary line, as `output`
  defines.
- **PBT-015** The trial SHALL exit with 0 when no step failed, with 1 when a step failed or a setup error
  occurred, and with 2 when it is given an argument. A skipped step SHALL NOT fail the run.

## Gate and documents

- **PBT-024** `cargo xtask check` SHALL NOT start the trial.
- **PBT-025** The development note SHALL hold the results as one table, written by hand, as
  `results_table` defines.
- **PBT-026** `CONTRIBUTING.md` SHALL have the section of `contributing`.

## Security and data

- **PBT-027** The trial SHALL start no process other than `cargo` and `rustc`, SHALL write only through
  Cargo to its target directory, and SHALL read only files of the repository and the directory that
  `skip` names for the standard library.

**External surfaces and trust boundaries (*STRIDE*):** the trial is a development tool, not part of the
library. It reads the repository, which a contributor controls, and runs with the contributor's rights.
It builds the crate and its dependencies and runs the crate's tests, as `cargo test` does; the committed
lock file fixes the dependencies (`--locked`), which limits tampering with the supply chain. A person
copies the results into the table and leaves out paths, user names and host names, so nothing private is
published.

**Data and class:** source code and build results of this public repository; class public. No personal
data. **Retention:** build output in the target directory, removed by `cargo clean`; the table is kept in
Git. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections of its own) and `SDC-018` (no
cryptography).
