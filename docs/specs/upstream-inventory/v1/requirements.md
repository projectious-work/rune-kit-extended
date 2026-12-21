# upstream-inventory: requirements (feature, v1)

Normative, *EARS* style. IDs `UPI-NNN` are unique in this slug and never reused. Names, paths, formats
and rules are in `interfaces.toml`, which prevails for those values. **Catalog** means
`docs/specs/rune-kit-extended-architecture/v1/interfaces.toml`; **concept catalog** means
`docs/specs/rune-kit-extended/v1/interfaces.toml`, the basis of the architecture. **The crate** is used
as in `rune-kit-extended-architecture@v1`. Further terms:

- **Pinned revision**: the `rev` of the dependency `rune` in the workspace manifest (`RKA-009`), as
  `pinned` defines; **pinned Git source** is that dependency's `git`.
- **Inventory**: `docs/upstream-inventory.md`; an **entry** is one of its table rows.
- **Evidence package**: the Cargo package in `upstream/`; an entry's **module** is
  `upstream/src/<id>.rs`.
- **Matrix**: `docs/capability-matrix.md`; a **row** is one of its table rows.
- **Report**: `docs/discovery-report.md`.
- **Gap**: an entry whose `Gap` column is not `—`.

## Upstream inventory

- **UPI-001** The inventory SHALL contain the line `inventory.revision_line` with the pinned revision and
  the line `inventory.date_line`.
- **UPI-002** The inventory SHALL list its entries in tables with the header `inventory.header`, with
  cells as `cell` defines and each column as `inventory.column` defines.
- **UPI-003** Each entry SHALL have an identity of the form `inventory.id_pattern`, unique in the
  inventory, and a class from `class`.
- **UPI-004** Each item path of an entry SHALL have the form `inventory.item_path`, and each feature value
  the form `inventory.feature_value`.
- **UPI-005** The inventory SHALL NOT name an item that is hidden from Rune's documentation at the pinned
  revision: an item with `#[doc(hidden)]`, an item reached through a re-export or a module with
  `#[doc(hidden)]`, or a method in an `impl` block with `#[doc(hidden)]` (`RKA-012`).
- **UPI-006** The inventory SHALL contain every entry of `required_entry` with that identity. The entry
  SHALL list every path of the required entry's `items` and, for each name in its `names`, an item path
  whose last segment is that name.
- **UPI-007** For each Rune Kit feature in `feature.rune_kit_features` of the catalog, at least one entry
  SHALL list `rune-kit/<feature>` in its `Features` column.
- **UPI-008** An entry of class N SHALL have a gap. Every gap SHALL have an `Issue` value. An entry of class
  N or V SHALL name at least one roadmap item, and every roadmap value SHALL be the id of an item of
  `roadmap.yaml` (`RKA-013`).
- **UPI-009** Each source link SHALL have the form `inventory.source_link` with the pinned revision.

## Evidence package

- **UPI-010** The directory `upstream/` SHALL hold the package `upstream-evidence` with the manifest of
  `evidence_package.manifest`: a workspace of its own, with `publish = false`. It SHALL NOT be a member of
  the repository's Cargo workspace.
- **UPI-011** The evidence package SHALL depend only on `rune` and `rune-kit`, from the pinned Git source
  at the pinned revision, with default features off, and SHALL enable exactly the features of
  `evidence_package.rune_features` and `evidence_package.rune_kit_features`.
- **UPI-012** `upstream/Cargo.lock` SHALL be committed. Every package in it whose source is the pinned
  Git source SHALL be at the pinned revision, and no package name in it SHALL begin with `rune-theme-`
  (`RKA-074`).
- **UPI-013** For each entry, the module `upstream/src/<id>.rs` SHALL exist and `upstream/src/lib.rs`
  SHALL be as `evidence_package.lib` defines. `upstream/src/` SHALL hold no other file.
- **UPI-014** `upstream/src/lib.rs` SHALL contain `#![deny(warnings)]` and `#![forbid(unsafe_code)]`, so
  that an item path imported but not used fails the build.
- **UPI-015** Each entry's module SHALL name every item path of the entry, as `evidence_package.naming`
  defines.
- **UPI-016** Each entry's module SHALL contain at least one test, as `evidence_package.test` defines, or,
  for an entry of class N, at least one gap doc test. In a module of an entry of class R, E or V, at least
  one test SHALL contain an assertion as `evidence_package.assertion` defines.
- **UPI-017** Tests of the evidence package SHALL run without a window, a GPU or a theme, and SHALL NOT
  themselves open a network connection, write a file or start a process. Its source SHALL NOT contain a
  path of `evidence_package.forbidden_paths`.
- **UPI-018** Where an entry has a gap, its module SHALL reproduce the gap at the pinned revision
  (`RKA-071`): with a gap doc test (`evidence_package.gap_doc_test`) where an item is missing or private,
  and otherwise with a gap test (`evidence_package.gap_test`).
- **UPI-019** The source of the evidence package SHALL be formatted as `evidence_package.fmt_command`
  checks.

## Capability matrix

- **UPI-020** The matrix SHALL list its rows in tables with the header `matrix.header`, with cells as
  `cell` defines and each column as `matrix.column` defines (`RKA-069`, `RKE-072`).
- **UPI-021** Each row SHALL have an identity of the form `matrix.id_rule`, unique in the matrix.
- **UPI-022** For each requirement of each `area` of the concept catalog, at least one row of that area
  SHALL cite it. A row SHALL cite only requirements of its own area.
- **UPI-023** For each family in `feature.families` of the catalog, the matrix SHALL have the row
  `charts.<slug>`, with `<slug>` as `matrix.family_slug` derives it and with that feature in its `Feature`
  column.
- **UPI-024** The `Feature` column SHALL name a feature of the catalog, `Classification` SHALL be a value
  of `matrix.classifications` and `Status` a value of `matrix.statuses`.
- **UPI-025** Every value of the `Rune` column SHALL be the identity of an entry. A row with
  classification reuse or extend SHALL name at least one entry of class R or E (`RKE-005`).
- **UPI-026** Every path of the columns `Source`, `Example` and `Tests` SHALL follow `path_rule` and lie
  under the directory that `matrix.column` names for its column.
- **UPI-027** A row with status available or partial SHALL have at least one path in each of `Source`,
  `Example` and `Tests` and at least one target; a row with status planned or unsupported SHALL have `—`
  as `Targets` (`RKE-047`, `RKA-084`).
- **UPI-028** Where a matrix value is written as a link to a repository path, the link target SHALL
  resolve from `docs/` to that path.

## Discovery report

- **UPI-029** The report SHALL contain the lines `report.revision_line` and `report.date_line`.
- **UPI-030** For each item of `report.items`, the report SHALL have a section with the heading
  `report.item_heading`, containing the labels of `report.labels` as `report.label_rule` defines.
- **UPI-031** Every inventory id the report names after `**Builds on:**` or `**Gaps:**` SHALL be the
  identity of an entry. Every gap whose `Roadmap` column names an item of `report.items` SHALL be named
  after `**Gaps:**` in that item's section.
- **UPI-032** The section of F-08 SHALL answer, as `report.grid_answer` defines, which grid capabilities
  Rune Kit's table and editable grid meet.
- **UPI-033** The report SHALL have the sections of `report.sections`. Under `## Upstream issues`, it SHALL
  hold a draft as `report.issue_draft` defines for each entry whose `Issue` is `not filed`.
- **UPI-034** Under `## Proposed changes`, each entry SHALL be written as `report.change_entry` defines.
  The report SHALL NOT itself change a specification or `roadmap.yaml`; the owner decides on each
  proposal and each question.

## Checks

- **UPI-035** The fitness function `capability-matrix-paths` SHALL check `UPI-020` to `UPI-028`, as its
  `rule` in `fitness` defines.
- **UPI-036** The fitness function `upstream-inventory` SHALL check `UPI-001` to `UPI-004` and `UPI-006`
  to `UPI-019`, as its `rule` in `fitness` defines. If the test command fails, a test fails or is
  ignored, an entry has no passed test, or a gap has no passed reproducer, then it SHALL fail.
- **UPI-037** `cargo xtask check` and `cargo xtask fitness` SHALL run both functions in the order of
  `output.order` and print their lines in the format of `output`. `cargo xtask fitness <id>` SHALL accept
  both identities. `capability-matrix-paths` SHALL NOT be printed as skipped.
- **UPI-038** Each violation SHALL be printed as one line in the format of `output.violation`, naming the
  file and the line where it has one. Both functions SHALL read areas, requirements, features, targets
  and build features from the catalogs and the pinned revision from the workspace manifest, not from a
  copy.

## Security and data

- **UPI-039** The two fitness functions SHALL start no process other than `cargo` (which starts the
  compiler, `rustfmt` and the test binaries), SHALL write only under `target/`, and SHALL themselves
  read only files of the repository they check. The test command SHALL run with `--locked`, so that
  `upstream/Cargo.lock` is not rewritten. They SHALL NOT fetch the URLs in the documents.
- **UPI-040** The crate SHALL NOT depend on the evidence package, and no build or test of the crate's
  workspace SHALL compile it.

**External surfaces and trust boundaries (*STRIDE*):** the checks read the repository, which a
contributor controls, and run with the contributor's rights. The evidence package adds one build of Rune
and Rune Kit with more features; its dependencies come from the pinned Git source and from crates.io,
fixed by its committed lock file. Threats: tampering with the supply chain is limited by the pinned
revision and the lock file (`UPI-011`, `UPI-012`); tampering with the checks is visible in review, since
they are code in the repository; evidence tests that reach the network, files or processes are excluded
by `UPI-017`. Links in the documents point to `github.com` and are only text for the checks.

**Data and class:** documentation and source code of this public repository, about the public Rune
repository; class public. No personal data. **Retention:** build output in `target/upstream`, removed
by `cargo clean`. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections of its own) and `SDC-018` (no
cryptography).
