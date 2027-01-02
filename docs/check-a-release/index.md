# Check a release

> How to check the files of a release, what it contains, how it was made and where it was tested.


A release of rune-kit-extended is a tag in Git, and what you get is source code. From v1.0.0 on,
[each release](https://github.com/projectious-work/rune-kit-extended/releases) has files beside it that describe this
source code. Older releases have one list of parts and its checksum.

## Check the files

Download all files of the release into one folder, and compare their sums there:

```bash
sha256sum --check SHA256SUMS      # Linux
shasum -a 256 -c SHA256SUMS       # macOS
```

This finds a damaged download. The files and the tag are not signed, so the sums do not prove who made them. If you need
more, make the files again, as [below](#how-it-was-built).

## What the release contains

For each package there is a software bill of materials in the CycloneDX format, `<package>-v<version>.cdx.json`. It lists
every dependency with its version, license and source, for all features and all systems together, but not what only our tests
use. Your application has fewer: only those of the features that you turn on. Parts inside a dependency, such as fonts, are in
[`THIRD_PARTY_NOTICES.md`](https://github.com/projectious-work/rune-kit-extended/blob/main/THIRD_PARTY_NOTICES.md),
which also says what you have to pass on with your application.

## How it was built

`release.json` names the commit and its tree, the version of Rust, the tools, and the revision of Rune and of the theme. With
the same tools, the same commit gives the same files. Take the version of cargo-cyclonedx that `release.json` names under `tools`:

```bash
git clone --branch v1.0.0 https://github.com/projectious-work/rune-kit-extended
cd rune-kit-extended
cargo install cargo-cyclonedx --locked --version 0.5.10
scripts/release-evidence.py bundle v1.0.0
```

The files are then in `target/release-evidence/v1.0.0`. If a sum differs, compare the versions under `tools` first.

## Where it was tested

`platforms` in `release.json` is a copy of
[`compatibility.toml`](https://github.com/projectious-work/rune-kit-extended/blob/main/compatibility.toml) at the release.
Each entry has the highest level that was reached:

| Level | What was done |
|---|---|
| `build` | The library was compiled, and linked where `linked` says so. No test ran there. |
| `headless` | All tests ran there, without a window. |
| `inspected` | A person used the gallery there. In a browser no tests run; they run on Linux and macOS. |

A system with `tier = "investigated"` is not supported yet.

## How a theme uses it

[`rune-theme-projectious`](https://github.com/projectious-work/rune-theme-projectious) is a theme with releases of its own. The
feature `theme-projectious` uses it for every component, at the commit that `release.json` names. Tests check that every group of
tokens has a value from the theme or one derived from it, that texts reach their contrast, and that every story is drawn in each
appearance. [Themes](themes.md) shows how to use it.

## What is not proven

- The command `scripts/release-evidence.py trace` shows that each requirement of the specifications names a proof. It does not
  judge how good a test is, and for some only the specification says that there is one.
- Where a level is `build`, nobody has seen the library run.
- A bill of materials names licenses; it does not replace their texts.


---
Source: https://projectious-work.github.io/rune-kit-extended/docs/check-a-release/index.md
