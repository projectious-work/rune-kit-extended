# compatibility-record: overview (feature, v2)

Non-normative. Requirements (`CRC-NNN`) are in `requirements.md`, keys, values and rules in
`interfaces.toml`, a complete example in `fixtures/compatibility.toml` (test data, not evidence).

## Changes from v1

The crate can offer the theme of projectious.work (`rune-kit-extended-architecture@v5`, `RKA-095`). The record names which version
of it, so that a host takes the same one and gets one theme in its build, not two. For that the
host names the commit of `theme.rev` as `rev`; with `tag`, Cargo counts it as a second package. The key is new and optional, so `schema`
stays 1. The open questions of version 1 are answered by practice since v0.1.0 and left out.

## Goal

Theme authors and hosts can read, for each version, which Rune revision, packages, features, toolchain
and platforms it supports, from one machine-readable file at the release tag; and the local gate fails
when that file no longer matches the manifests (`RKE-069`, `RKA-061`, ADR-0003).

## What this feature delivers

- `compatibility.toml` in the repository root, with the fields of `compatibility_record` in the
  architecture catalog, refined into exact keys: `schema`, `version`, `[rune]` (`git`, `rev`,
  `packages`), `[features]` with the Rune Kit features each one turns on, `toolchain`, `msrv`, and one
  `[[platform]]` entry per configuration.
- The fitness function `compatibility-record` in `xtask/src/fitness/`, which stops being skipped
  (`workspace-and-checks@v4` lists it under `pending_fitness` for F-36). It checks the seventeen rules
  `R1` to `R17` of `fitness_rule`.
- A section `## Compatibility` in the README and a rule for release sections of the changelog.
- The first platform results, taken from the platform build trial F-43.

## Design notes

- **What is derived and what is recorded.** Everything except the platform entries is derived from
  `Cargo.toml`, `Cargo.lock` and `rust-toolchain.toml`; the fitness function recomputes it and fails on
  any difference. The platform entries are observations that no check can repeat in the container, so
  the check only enforces their consistency: allowed values, cumulative levels, no supported claim
  without a passed build and a passed Linux headless run, mobile never supported, and evidence for the
  current version.
- **One entry per configuration.** A configuration is target, graphics and extra Rune features
  together, because the web has two: WebGPU, and Rune's CPU renderer without it (`RKA-091`). The record states Rune features a host must add itself; the crate enables none
  of them.
- **Levels are cumulative.** An entry states the highest level run and its result; lower levels passed.
  This keeps one entry per configuration instead of one per run. `linked` tells a reader whether
  `build` means `cargo build` or only `cargo check`, which is what `[[target]]` allows for macOS and
  Windows from Linux.
- **Evidence per version.** Each entry carries the crate version it was run with, and must equal the
  record's. Raising the version before a tag therefore fails the gate until every configuration has
  been run again (or its entry honestly lowered or marked failed). This is how `RKA-079` ("before a
  release") is enforced without CI and without reading Git from `xtask`, which `WSC-023` does not allow.
- **No line numbers.** Violations name the file without a line, as the checks catalog requires for
  TOML files.
- **Package list.** `rune.packages` lists only the Rune packages a host depends on next to the crate
  (`rune`, `rune-kit`), not the 50 packages of the Rune repository in the lock file; `one-rune-revision` already
  covers those.
- **Reading the record.** At a release tag the file is at
  `https://raw.githubusercontent.com/projectious-work/rune-kit-extended/v<X.Y.Z>/compatibility.toml`;
  a tool reads `schema` first. The crate itself exposes no constant: `WSC-007` allows no public item in
  `src/lib.rs` besides the layers and the re-exports.
- **Pending function becomes active.** `WSC-020` skips the functions that `workspace-and-checks@v4`
  does not implement and names F-36 as the one that implements this function. `CRC-020` replaces the
  skip line with a run at the same position; the order of the output does not change.

## Out of scope

- Running the platform builds and headless suites: F-43 (trial) and each release.
- A command that writes the derived fields; the violation messages give the expected values.
- Rendering the record on the documentation site.
- A compatibility and stability policy, SBOM and release evidence: F-33 and F-34 (E5).

## Scope and non-goals

In scope: the keys of the record and their check. Not in scope: a list of all dependencies with their versions, which is the
lock file, and the choice of the theme's version, which is a decision at each release.

## Success criteria

- A host reads from one file which commit of the theme fits.
- A record that names another commit than the manifest fails the gate.

## Assumptions and dependencies

`rune-kit-extended-architecture@v5` asks for the entry, and `workspace-and-checks@v4`, approved together with this version, allows
the dependency.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| A table that is there only with the dependency | always present, empty at first | an empty entry says nothing and needs a special value |
| Commit required, tag optional | tag only | a tag can be moved, and between releases there may be none |

## Risks

| Risk | Level | Response |
|---|---|---|
| The recorded tag names another commit | low | review at the release (`CRC-029`) |

## Open points

None.

## Release and rollback

Readers of the record have to do nothing. Taking the dependency back takes the table back.
