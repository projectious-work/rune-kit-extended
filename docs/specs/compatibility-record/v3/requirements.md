# compatibility-record: requirements (feature, v3)

Normative, *EARS* style. IDs `CRC-NNN` are unique in this slug and never reused. Keys, values, rules
and output formats are in `interfaces.toml`, which prevails for those values. **Architecture catalog**
means `docs/specs/rune-kit-extended-architecture/v7/interfaces.toml`; **checks catalog** means
`docs/specs/workspace-and-checks/v5/interfaces.toml`. **The record** means the file `compatibility.toml`
in the repository root. **Entry** means one `[[platform]]` table of the record. **Reached** is defined
in `levels`. **The crate**, **target** and **level** are used as in `rune-kit-extended-architecture@v7`.

## The record

- **CRC-001** The repository root SHALL contain the record as a TOML file with the keys of `record_key`
  (`RKA-061`).
- **CRC-002** The record SHALL contain no key that `record_key` or `platform_key` does not name, each
  key SHALL have the type given there, and `schema` SHALL be 1. A later version of this specification
  SHALL raise `schema` as `record.schema_rule` says.
- **CRC-003** The record's `version` SHALL equal the version of the crate in `Cargo.toml`.
- **CRC-004** `rune.git` and `rune.rev` SHALL equal the Git URL and the full revision of every
  dependency of `Cargo.toml` that has a `git` key, except `rune-theme-projectious`, in every dependency section, and every package of `Cargo.lock` that comes from
  `rune.git` SHALL come from `rune.rev`.
- **CRC-005** `rune.packages` SHALL list, sorted, the names of the crate's normal dependencies that come
  from Git, except `rune-theme-projectious`.
- **CRC-006** The record SHALL have one table under `features` for each Cargo feature of the crate
  except `default`, and no other. Its `rune_kit` SHALL list, sorted, the Rune Kit features that
  enabling the feature turns on through the crate's manifest, as `record_key` defines.
- **CRC-007** `toolchain` SHALL equal the channel of `rust-toolchain.toml`, `msrv` SHALL equal the
  crate's `rust-version`, and the two SHALL be equal (`RKA-075`).

- **CRC-028** While the crate has the dependency `rune-theme-projectious`, the record SHALL name its package, Git URL and full
  commit hash in the table `theme`, equal to those of `Cargo.toml` and `Cargo.lock`. Without the dependency, the record SHALL
  have no such table.

## Platform entries

- **CRC-008** Each entry SHALL have every key of `platform_key` except the optional `note`, with the
  values defined there: `os` from `platform_os`, `graphics`, `tier` and `level` from
  `compatibility_record` in the architecture catalog, a target that the pinned toolchain knows, and
  Rune features that the package `rune` declares.
- **CRC-009** An entry SHALL state, with `level` and `result`, the highest level that was run for its
  configuration and whether that run passed. Each level below it SHALL have passed, as `levels` defines;
  the run of each level SHALL be the one `levels` names. *(The kind of run is checked by review.)*
- **CRC-010** An entry with level `headless` or `inspected` SHALL have `linked = true`.
- **CRC-011** No two entries SHALL have the same `target`, `graphics` and `rune_features`.
- **CRC-012** Every target of `target` in the architecture catalog SHALL have at least one entry.
- **CRC-013** An entry SHALL have tier `supported` only when its target is a target of the architecture
  catalog and it reached `build`, and only while an entry with os `Linux` reached `headless`
  (`RKA-079`).
- **CRC-014** An entry whose os is in `mobile_os` SHALL have tier `supported` only when it reached `inspected`, which for these
  systems means a run on a device (`RKE-046`).
- **CRC-015** The `version` of each entry SHALL equal the record's `version`, so that a new version of
  the crate is released only with platform results obtained for it.
- **CRC-016** When a run of a level ends for a configuration, the record SHALL be changed in the same
  pull request as the result: the entry's `level`, `result`, `linked`, `date`, `version` and `host`
  SHALL describe that run, and a failed run SHALL NOT be left out or recorded as passed.
- **CRC-017** The record that this feature first commits SHALL contain, for each target, the results of
  the platform build trial (roadmap item F-43) at the level that trial reached.

## Fitness function

- **CRC-018** The fitness function `compatibility-record` SHALL check the rules of `fitness_rule` and
  report each broken rule as one violation line in the format of `output` of the checks catalog, naming
  the file of the rule without a line.
- **CRC-019** If the record is missing or is not valid TOML, then the function SHALL report only rule
  `R1` and evaluate no other rule.
- **CRC-020** The function SHALL run, print its result and count as passed or failed at the position of
  `check.position`, in `cargo xtask check` and in `cargo xtask fitness`, instead of the skip line that
  `pending_fitness` of the checks catalog gives it. The other pending functions SHALL stay skipped.
- **CRC-021** `cargo xtask fitness compatibility-record` SHALL run only this function, and the list of
  known identities printed for an unknown identity SHALL include it.
- **CRC-022** The function SHALL read `compatibility_record` and `target` from the architecture catalog,
  and `record_key`, `platform_key`, `levels`, `platform_os` and `mobile_os` from this specification's
  catalog, not from a copy.

## Documentation and release

- **CRC-023** `README.md` SHALL have a section `## Compatibility` with the content of its `document`
  entry.
- **CRC-024** Each release section of `CHANGELOG.md` SHALL name the Rune revision of the release by its
  first 12 characters (`RKE-049`).
- **CRC-025** At each release tag `vX.Y.Z`, the record SHALL have `version = "X.Y.Z"`, and the fitness
  function SHALL pass on the tagged commit.
- **CRC-029** While the crate has the dependency `rune-theme-projectious`, at each release tag `theme.tag` SHALL name the release of the theme that `theme.rev` belongs to. *(Checked by
  review, because the check opens no connection.)*

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Compatibility: interoperability | `schema` stays 1; a reader of version 1 finds every key it knows | `CRC-002` |
| Functional suitability: correctness | 0 derived values that differ from the manifests | `CRC-003` to `CRC-007`, `CRC-028` |

## Security and data

- **CRC-026** The fitness function SHALL start no process other than `cargo` and `rustc`, SHALL write no
  file, and SHALL read only the files of `check.reads` in the repository it checks.
- **CRC-027** The record SHALL contain no secret and no personal data: `host` and `note` SHALL name a
  kind of machine, operating system, browser or fault, and no host name, user name, e-mail address,
  serial number or network address. *(Checked by review.)*

**External surfaces and trust boundaries (*STRIDE*):** the record is published with the repository and
read by theme authors, hosts and their tools; it is data, not code, and has no executable content. The
fitness function reads repository files that a contributor controls and runs with the contributor's
rights. Threats: *spoofing and tampering* — a record that claims support it does not have; controlled by
the consistency rules (`CRC-009` to `CRC-015`), by review of each change (`CRC-016`) and by the tag rule
(`CRC-025`). *Repudiation* — who recorded a result is visible in Git history. *Information disclosure* —
details of the owner's or a contributor's machine; controlled by `CRC-027`. *Denial of service* and
*elevation of privilege* do not apply: the file is small, written by maintainers, and grants nothing.
Consumers that parse the record treat it as untrusted text like any downloaded file.

**Data and class:** version numbers, revisions, feature names, target triples, dates and descriptions
of machine kinds; class public. **Retention and deletion:** the record lives in Git history for the life
of the repository; nothing personal is stored, so nothing needs deletion. **Secrets, authentication,
cryptography:** none; the Rune revision is a Git commit hash used as an identifier, not as a security
control.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections of its own; `cargo metadata` fetching
dependencies is Cargo's, as in `workspace-and-checks@v5`) and `SDC-018` (no cryptography).
