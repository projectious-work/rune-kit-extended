# compatibility-record: overview (feature, v1)

Non-normative. Requirements (`CRC-NNN`) are in `requirements.md`, keys, values and rules in
`interfaces.toml`, a complete example in `fixtures/compatibility.toml` (test data, not evidence).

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
  (`workspace-and-checks@v1` lists it under `pending_fitness` for F-36). It checks the sixteen rules
  `R1` to `R16` of `fitness_rule`.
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
  together, because the web has two: WebGPU, and WebGL2 with Rune's feature `webgl` (`build` in the
  architecture catalog). The record states Rune features a host must add itself; the crate enables none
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
- **Pending function becomes active.** `WSC-020` skips the functions that `workspace-and-checks@v1`
  does not implement and names F-36 as the one that implements this function. `CRC-020` replaces the
  skip line with a run at the same position; the order of the output does not change.

## Out of scope

- Running the platform builds and headless suites: F-43 (trial) and each release.
- A command that writes the derived fields; the violation messages give the expected values.
- Rendering the record on the documentation site.
- A compatibility and stability policy, SBOM and release evidence: F-33 and F-34 (E5).

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| C1 | Is `cargo check` from Linux enough to list macOS (both architectures) and Windows as supported, as `[[target]]` allows, or must macOS be linked with `cargo build` on your Mac before a release? | `check` suffices; the entry says `linked = false` |
| C2 | Which graphics interface does each configuration draw with: Metal on macOS, Vulkan on Linux, DirectX 12 on Windows, WebGPU and WebGL2 in browsers? Rune also has a GLES path, which `compatibility_record.graphics` does not list; listing it would need a new architecture version. | F-43 states it per target; these are the defaults of the fixture |
| C3 | The concept (J9) says mobile is "listed as investigated", but no roadmap item runs a mobile trial. Should F-43 or F-36 add `cargo check` for `aarch64-apple-ios` and `aarch64-linux-android`, so that the record lists them? | Not listed until a trial is run |
| C4 | `x86_64-unknown-linux-gnu` cannot be linked in the aarch64 container without a cross C compiler. Is a `check`, a cross linker or another machine acceptable for it? | F-43 decides; until then the entry says what was run |
| C5 | Is it acceptable that the version is raised on the release branch just before the tag, so that the gate forces all platform runs then (`CRC-015`)? | yes |
| C6 | `workspace-and-checks@v1` stays frozen while this feature turns its skip into a run (`CRC-020`). Is that enough, or do you want `workspace-and-checks@v2` to state it? | no new version; this specification states it |
| C7 | How should your Mac appear in `host`? | "owner's Mac, Apple silicon", no model or serial number |
