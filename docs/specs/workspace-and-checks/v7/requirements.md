# workspace-and-checks: requirements (feature, v7)

Normative, *EARS* style. IDs `WSC-NNN` are unique in this slug and never reused. Names, paths, rules and
output formats are in `interfaces.toml`, which prevails for those values. **Catalog** means
the frozen `interfaces.toml` of `architecture_catalog`. **The crate** and **module** are used
as in `rune-kit-extended-architecture@v9`. **Source file** means a file ending in `.rs` under `src/`.

## Workspace and crate

- **WSC-001** The repository root SHALL hold a Cargo workspace whose root package is the crate and whose
  only other members are the package `xtask` and the packages of `companion_packages`, all with `publish = false`. The crate SHALL
  NOT depend on any of them, except on one that the architecture names as a dependency of a feature. A folder of `nested_workspaces` MAY hold a Cargo workspace of its own with `publish = false`;
  each such folder SHALL be listed in the root's `workspace.exclude`.
- **WSC-002** The crate's manifest SHALL have the values of `manifest`, including the target-specific
  development dependencies of `manifest.target_dev_dependencies`, and no other dependency section.
- **WSC-027** Every dependency of `Cargo.toml` from `manifest.rune_git` SHALL name the same full commit hash as
  `rev`, the pinned revision. If a `rev` is missing, shortened or different, then `one-rune-revision` SHALL
  report it. A nested workspace SHALL use the same revision. A Rune revision
  that needs another toolchain needs a new version of this specification (`WSC-003`).
- **WSC-003** `rust-toolchain.toml` SHALL pin the toolchain of `toolchain`, which equals the toolchain
  file of the pinned Rune revision.
- **WSC-004** For every feature of the catalog, the crate SHALL declare a Cargo feature of the same name
  that enables each feature in its `enables` and `rune-kit/<f>` for each `<f>` in its
  `rune_kit_features`, `rune/<f>` for each `<f>` in its `rune_features`, and `dep:<d>` for each `<d>` in its
  `dependencies`. It SHALL enable no other feature of Rune or Rune Kit. It SHALL enable `dep:jiff` or `dep:serde` exactly
  when `jiff_features` or `serde_features` lists it. The feature `default` SHALL be empty.
- **WSC-005** For every module of the catalog, the crate SHALL have the source file named by
  `module_layout`. The file SHALL begin with a module documentation comment.
- **WSC-006** Each module SHALL be compiled exactly when one feature whose `modules` lists it is
  enabled, or always when it is in `always_compiled`, with the attribute form of `module_layout`.
- **WSC-028** While a feature of the catalog is announced, as `announced` defines, the fitness functions SHALL NOT report that
  it, its modules or its dependencies are missing. When a part of it exists, `WSC-002`, `WSC-004`, `WSC-005` and `WSC-006` SHALL
  hold for the whole feature.
- **WSC-029** `one-rune-revision`, `no-unsafe`, `build-settings` and the lints of `lints` SHALL hold for each companion package, as
  `companion_packages` and the rules of `fitness` describe. `no-ambient-access` SHALL hold for each one that is no adapter.
- **WSC-007** `src/lib.rs` SHALL contain `#![forbid(unsafe_code)]`, declare the modules `model` and
  `view`, and re-export `rune` and `rune_kit` under those names. It SHALL contain no other public item.
- **WSC-008** The lint settings of `lints` SHALL be in the manifest and in `clippy.toml`.

## Build settings

- **WSC-009** The manifest SHALL contain the profile of `profile`.
- **WSC-010** `.cargo/config.toml` SHALL set, for each target in `linux_targets`, the linker
  `scripts/cc-lld.sh`. The script SHALL link with `lld`. On a target for which `rustc` itself passes the folder of its own
  `lld` to the linker, as on `x86_64-unknown-linux-gnu`, that is the one of the active Rust toolchain. On every other target the script SHALL use
  `ld.lld` from the `PATH` where one is found, and otherwise the `lld` of the toolchain.
- **WSC-011** The README SHALL show hosts the profile of `profile`, because Cargo applies it only in the
  top-level project.

## Check command

- **WSC-012** The command `cargo xtask check` SHALL run the steps of `check_steps` in order. It SHALL run
  every step even after one fails.
- **WSC-013** Each step and each fitness function SHALL print one line in the format of `output`. When
  the run ends, the command SHALL print the summary line of `output`.
- **WSC-014** The command SHALL exit with 0 when every step passed, 1 when a step failed, and 2 when its
  arguments are wrong.
- **WSC-026** `cargo xtask -h`, `cargo xtask --help` and `--help` after a command SHALL print the usage of
  `output.help` to standard output and exit with 0.
- **WSC-015** The command `cargo xtask fitness` SHALL run only the fitness functions. Given identities,
  it SHALL run only those. If an identity is unknown, then it SHALL print the known ones and exit with 2.
  Known identities are those of `fitness` and of `extension_fitness`.
- **WSC-016** The option `--root <dir>` SHALL make the fitness functions read the repository at
  `<dir>` instead of the current one.
- **WSC-017** The fitness functions SHALL read modules, features, layers, `build` and `always_compiled`
  from the catalog, not from a copy. `architecture_catalog` MAY name a later frozen version of the architecture without a new
  version of this specification.
- **WSC-018** Each fitness function of `fitness` SHALL report a violation as one line in the format of
  `output`, naming the file and line where it has one.
- **WSC-019** Source scanning SHALL follow `scan`.
- **WSC-020** A function of `pending_fitness` SHALL be printed as skipped with its roadmap item until a
  frozen feature specification defines it as `extension_fitness` describes; from then on it SHALL run at
  its position. A skipped function SHALL NOT fail the run.
- **WSC-025** The fitness functions that frozen feature specifications define, as `extension_fitness`
  describes, SHALL run after the functions of `fitness` and before the pending ones, in the order given
  there, with the output of `output`. A function that is also in `pending_fitness` SHALL run only at its
  pending position. A defined function that `xtask` does not implement yet SHALL be printed as
  `skip <id>: <first roadmap item of its SPEC.toml>`.

## Build budget

- **WSC-021** The command `cargo xtask budget` SHALL measure the two times of `build_budget` in the
  catalog in the target directory `target/budget`, which it empties first, and print them in the format
  of `output`.
- **WSC-022** `docs/performance.md` SHALL record each budget measurement with the date, the machine, the
  Rune revision, both times and the budget.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Maintainability: modifiability | a new optional module needs 0 changes to this specification | `WSC-017`, `WSC-028` |
| Performance efficiency: time behavior | the build budget of the architecture catalog | `WSC-021` |
| Security: integrity | 1 source revision of Rune, 1 full commit hash of the theme | `WSC-002`, `WSC-027` |

## Security and data

- **WSC-023** The `xtask` package SHALL start no process other than `cargo` and `rustc`, SHALL write only
  under `target/`, and SHALL read only files of the repository it checks, except as `exceptions` lists.
  Source collection SHALL NOT follow symbolic links (`scan.links`).
- **WSC-024** `scripts/cc-lld.sh` SHALL pass its arguments unchanged to the C compiler driver `cc` and
  start no other program than `cc`, `rustc` and the linker.

**External surfaces and trust boundaries (*STRIDE*):** the check command reads the repository, which a
contributor controls; it is a development tool and runs with the contributor's rights. Fetching
dependencies is Cargo's; one of them is `rune-theme-projectious`, a repository of the same owner at a full commit hash,
which a host builds only with the feature `theme-projectious`.
Threats: tampering with the checks themselves is visible in review, because they are code in the
repository.

**Data and class:** source code of this public repository; class public. **Retention:** build output in
`target/`, removed by `cargo clean`. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections of its own) and `SDC-018` (no
cryptography).
