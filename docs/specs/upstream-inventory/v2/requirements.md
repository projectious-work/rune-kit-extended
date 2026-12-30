# upstream-inventory: requirements (feature, v2)

Normative, *EARS* style. IDs `UPI-NNN` are unique in this slug and never reused. Numbers missing below
were used in earlier drafts and stay retired. Names, paths, formats and rules are in `interfaces.toml`,
which prevails for those values. **Catalog** means
`docs/specs/rune-kit-extended-architecture/v7/interfaces.toml`; **concept catalog** means
`docs/specs/rune-kit-extended/v5/interfaces.toml`. **The crate** is used as in
`rune-kit-extended-architecture@v7`. Further terms:

- **Pinned revision**: the `rev` of the dependency `rune` in the root `Cargo.toml` (`RKA-009`).
- **Inventory**: `docs/upstream-inventory.md`; an **entry** is a row of its table.
- **Evidence package**: the Cargo package in `upstream/`; an entry's **module** is `upstream/src/<id>.rs`.
- **Gap**: something the product needs in phases E0 or E1 and Rune lacks at the pinned revision.
- **Matrix**: `docs/capability-matrix.md`; a **row** is a row of its table.

## Upstream inventory

- **UPI-001** The inventory SHALL contain the lines `inventory.revision_line`, with the pinned revision,
  and `inventory.date_line`.
- **UPI-002** The inventory SHALL list its entries in one table with the header `inventory.header` and
  the columns of `inventory.column`. Each entry SHALL have a unique identity and a class from `class`.
- **UPI-006** The inventory SHALL contain every entry of `required_entry`, with that identity and at
  least the items and features listed there.
- **UPI-005** The inventory SHALL NOT name an item that Rune hides from its documentation at the pinned
  revision (`RKA-012`).
- **UPI-008** For each gap, the entry SHALL name the roadmap items it affects, and the inventory SHALL
  hold a draft issue text as `inventory.issue_draft` defines (`RKA-013`). Agents SHALL NOT file the
  issue; the owner files it.

## Evidence package

- **UPI-010** The directory `upstream/` SHALL hold the package of `evidence_package`: a Cargo workspace
  of its own with `publish = false`. The crate SHALL NOT depend on it, and no build or test of the root
  workspace SHALL compile it.
- **UPI-011** The evidence package SHALL depend only on `rune` and `rune-kit`, at the pinned revision,
  with default features off and the features of `evidence_package.features`. Its lock file SHALL be
  committed.
- **UPI-013** Each entry SHALL have a module that uses every item of the entry in code and holds at least
  one test, as `evidence_package.test` defines.
- **UPI-018** Where an entry has a gap, its module SHALL reproduce the gap at the pinned revision, as
  `evidence_package.gap` defines (`RKA-071`).
- **UPI-041** The command `evidence_package.command` SHALL pass at the pinned revision. It SHALL be run
  at the start of each roadmap phase and after each change of the pinned revision. `cargo xtask check`
  SHALL NOT run it.

## Capability matrix

- **UPI-020** The matrix SHALL list its rows in one table with the header `matrix.header` and the columns
  of `matrix.column` (`RKA-069`, `RKE-072`).
- **UPI-022** For every area of the concept catalog, the matrix SHALL have exactly one row for each
  requirement the area lists, and no other rows.
- **UPI-026** Every path in the matrix SHALL follow `matrix.path_rule` and exist.
- **UPI-027** A row with status available or partial SHALL have at least one path in each of `Source`,
  `Example` and `Tests` (`RKE-047`).
- **UPI-035** The fitness function `capability-matrix-paths` SHALL check `UPI-020`, `UPI-022`, `UPI-026`
  and `UPI-027` as its entry in `fitness` defines, with the lines of `output`. It SHALL read the areas
  and requirements from the concept catalog, not from a copy.

## Development note

- **UPI-042** The development note `note.path` SHALL answer the questions of `note.questions`.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Maintainability: analyzability | every capability names its code, example and tests, or that it is planned | `UPI-026`, `UPI-027` |
| Reliability: faultlessness | 0 paths that do not exist | `UPI-035` |

## Security and data

- **UPI-017** Evidence tests SHALL run without a window, a GPU or a theme. They SHALL NOT open a network
  connection, start a process, or write a file.
- **UPI-039** The fitness function SHALL start no process, write no file and read only files of the
  repository it checks. It SHALL NOT follow the links in a document.

**External surfaces and trust boundaries (*STRIDE*):** the fitness function reads the repository, which a
contributor controls, and runs with the contributor's rights. The evidence package adds one build of
Rune. Its dependencies are fixed by the pinned revision and a committed lock file (`UPI-011`), which
limits tampering with the supply chain. Issue drafts contain only public information about this
repository and Rune.

**Data and class:** documentation and source code of this public repository; class public. No personal
data. **Retention:** build output in `target/upstream`, removed by `cargo clean`. **Secrets,
authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
