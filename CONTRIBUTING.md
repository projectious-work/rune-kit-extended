# Contributing to rune-kit-extended

Contributions are welcome. The project is still young, so the most
useful contributions right now are feedback on the
[scope](docs-site/content/docs/scope.md), corrections to the documentation and
evidence about what Rune already provides.

## Before you start

- Open an issue before you start a larger change, a new component or a new
  dependency. Small fixes can go straight to a pull request.
- Report vulnerabilities privately. See [SECURITY.md](SECURITY.md).
- Follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Set up

The repository includes an [aibox](https://github.com/projectious-work/aibox)
configuration, `aibox.toml`, that generates the development container. You can
also work without it if you install the tools yourself.

```bash
git clone https://github.com/projectious-work/rune-kit-extended.git
cd rune-kit-extended
```

## Check your change

Run the fast gate before you open a pull request. It runs formatting, Clippy,
documentation, tests and the fitness functions (the architecture's structure
rules):

```bash
cargo xtask check                      # everything
cargo xtask fitness                    # only the fitness functions
cargo xtask fitness no-ambient-access  # only the named ones
cargo xtask --help                     # all commands
cargo test -p xtask -- --ignored       # the slow tests of the checks themselves
```

`cargo xtask` runs with `--locked`: a `Cargo.lock` that does not match the manifests stops it,
so that the checks read the lock file as committed. Update the lock file first, for example with
`cargo check`.

`rust-toolchain.toml` pins the toolchain. The rules are in
[`workspace-and-checks@v6`](docs/specs/workspace-and-checks/v6/).

- All Rune crates come from one revision, `rev` of `rune` in `Cargo.toml`. See
  [Upgrade Rune](#upgrade-rune).
- A frozen feature specification can define further fitness functions. Until
  `xtask` implements one, it is printed as `skip <id>: <roadmap item>`.
- The checks do not follow symbolic links: a linked file or folder is a
  violation.

For changes to the documentation, also build the site. A broken reference to
another page fails the build.

```bash
./scripts/docs.sh serve   # live preview
./scripts/docs.sh build   # production build
```

You need Hugo, Go and Node.js. See the
[documentation site README](docs-site/README.md) for versions.

## Sound and gamepads on Linux

`rune-kit-extended-devices` opens speakers and gamepads with its features `sound` and
`gamepad`. On Linux these need two system packages to build, also for everything that
runs with `--all-features`, such as `cargo xtask check`. macOS, Windows and the browser
need none, and the scene gallery leaves both out on Linux:

```bash
sudo apt-get install libasound2-dev libudev-dev
```

## Contract tests

What a user can see is tested twice. Whoever writes the code writes its unit and component tests.
The contract tests are written by someone else, from the frozen contract and the public interface
alone, without looking at the code or its tests (`SDD-034` to `SDD-039` in
`.standards/spec-driven-development-cycle.md`):

1. Freeze the contract. Then code and contract tests start at the same time, in two sessions.
2. The contract tests stand in `tests/contract_<package>/`, or in the same folder below
   `crates/<crate>/tests/` or `xtask/tests/`. The name of each test begins with its requirement, as
   in `flg004_a_condition_with_101_tests_is_refused`. What no test can show stands with its reason in
   `not_tested.toml` beside them.
3. A second person compares the tests with the contract before they run against the code.
4. If a test fails, the contract decides. Correct the code if it breaks the contract, and the test
   only if it asks for something else than the contract. Never weaken, skip or ignore a test. If the
   contract is wrong, it gets a new version.
5. Code and contract tests are merged together.

`cargo test -p xtask --test contract_tests` fails if a requirement of a valid contract has neither a
test nor a reason. `tests/contracts_open.toml` lists the older contracts that still lack them; it only
gets shorter.

## Platform builds

`cargo xtask platform` checks, builds and tests the crate with all its features
for each supported platform, as far as the machine can. What it cannot do is
skipped with a reason.

In the development container:

```bash
rustup target add x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc wasm32-unknown-unknown
cargo xtask platform
```

On the owner's Mac, prepare once, then run it in the repository root. The build
folder is `target/mac`, because the repository folder is shared with the
container. `x86_64-apple-darwin` is only checked from Linux, because there is no
Intel Mac to test on.

```bash
rustup target add aarch64-apple-darwin wasm32-unknown-unknown
CARGO_TARGET_DIR=target/mac cargo xtask platform
```

Run it before a release, and after a change of the pinned Rune revision or the
toolchain. It is not part of `cargo xtask check`. The results go into the table
in [`docs/dev-notes/F-43-platform-build-trial.md`](docs/dev-notes/F-43-platform-build-trial.md).

## Change the public interface

[Stability](docs-site/content/docs/stability.md) is the promise to users, and
[ADR-0011](docs/adrs/0011-stability-from-1-0.md) has the reasons.

- Mark a new public enum `#[non_exhaustive]`, unless it is complete by its nature, such as the days of the week.
- Give a struct that hosts build and that may grow a `new` or a `Default`.
- Do not remove or rename an item in a minor version. Mark it `#[deprecated]` and name what replaces it.

Compare the interface with the last release before you open a pull request that changes it:

```bash
cargo install cargo-semver-checks --locked   # once
cargo semver-checks -p rune-kit-extended --all-features --baseline-rev v0.2.2 --release-type minor
```

Only one report may stay: `constructible_struct_adds_field` for a struct with `new` or `Default`, the design
layer or a token group.

## Upgrade Rune

Rune has no releases, so the library follows one commit of its main branch.
Upgrade at most once per phase, best at its start, on a branch of its own:

1. Read what changed since the pinned revision, and compare `rust-toolchain.toml`.
   A revision that needs another toolchain needs a new version of
   `workspace-and-checks` first.
2. Put the full 40-digit hash into every `rev`: in `Cargo.toml`,
   `trial/Cargo.toml` and `upstream/Cargo.toml`. Put its first 12 digits into
   `RUNE_REV` in `trial/src/results.rs` and into the expected lines in
   `trial/src/tests/results.rs`, and the whole hash into
   `compatibility.toml` and the section Compatibility of `README.md`. Then run `cargo check` once in each of the three
   folders, without `--locked`, which updates the lock files.
3. Run `cargo test --manifest-path upstream/Cargo.toml`. It holds the evidence for
   [`docs/upstream-inventory.md`](docs/upstream-inventory.md): what fails there
   shows what Rune changed. Correct the evidence and the inventory together.
4. Run `cargo xtask check`, `cargo xtask platform` and the tests in `trial/`.
5. Build the gallery with `scripts/build-web.sh` and compare its pictures with
   those from before. If its message asks for another `wasm-bindgen`, install that
   version.
6. In the pull request, list what broke and how it was corrected. Speed figures of
   an older revision stay in `docs/performance.md` under their own revision;
   measure again before you rely on them.

## Other checks

Run these checks as well. The first covers the company standards and
`roadmap.yaml`; the others cover shell scripts:

```bash
python3 .standards/standards.py check
shfmt -i 2 -ci -d scripts/*.sh
shellcheck scripts/*.sh
```

When dependencies change, and before every release, also check the licenses. The
script needs [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) and the network:

```bash
./scripts/check-licenses.sh
```

It checks the Rust crates with `deny.toml` and the npm packages of the documentation
site. A new license outside the permissive row needs a recorded review first (`SSC-009` to
`SSC-011`). The script reads what a package declares. After a Rune upgrade, compare
Rune's `THIRD_PARTY_NOTICES.md` with [ours](THIRD_PARTY_NOTICES.md) by hand.

All checks run locally. This repository does not use GitHub Actions.

## Company standards

This repository follows the
[projectious.work standards](https://github.com/projectious-work/standards).
`standards.toml` holds the settings for this repository. The standards themselves
are copied into `.standards/`, with generated agent skills in `.agents/skills/` and
links in `.claude/skills/`. Do not edit those copies. To upgrade, run the `install`
command from a newer release of the standards repository.

## Dependencies

A new version of a dependency has to be public for seven days before it enters a
lock file, unless it fixes a known vulnerability (`SSC-031`). npm enforces this
through `docs-site/.npmrc`. The pinned Cargo cannot do so yet, so name the release
date of each new version from crates.io in the pull request. Look a new package up
in its registry before you add it (`SSC-032`).

## Design rules

- **Reuse Rune first.** Look for an existing Rune or Rune Kit component before
  you propose a new one. Compose or extend it where you can.
- **Stay brand-independent.** Brand colors, fonts and assets belong in a theme,
  such as [rune-theme-projectious](https://github.com/projectious-work/rune-theme-projectious).
- **Stay native.** No mandatory WebView, browser DOM or JavaScript runtime.
- **Claim only what works.** Label planned behavior as planned. A type or a
  gallery story alone does not make a component implemented.
- **Respect licenses.** Other libraries are references for capabilities. Do not
  copy their protected code or assets.

## Branches, commits and pull requests

1. Create a short-lived branch from `main`: `feat/`, `fix/` or `chore/`.
   Documentation changes use `chore/`.
2. Use [Conventional Commits](https://www.conventionalcommits.org/), for example
   `docs: clarify the token contract`. Reference issues with `refs #N` or
   `fixes #N`.
3. Keep the pull request focused, and say how you checked it.
4. Update the documentation in the same pull request.
5. Add user-visible changes to `Unreleased` in [CHANGELOG.md](CHANGELOG.md).

The owner approves every merge, and pull requests are squash-merged. The owner may
accept a change, ask for changes, defer it or decline it with a reason.

## Release

Maintainers release from `main`, as the
[branching standard](.standards/git-branching-and-releases.md#releases-and-tags) says:

1. Run `cargo xtask check`, `cargo xtask platform`, `scripts/release-evidence.py trace` and
   `scripts/check-licenses.sh`, which also audits the dependencies. On a system where only `platform`
   runs, run `cargo test --workspace --exclude rune-kit-extended --all-features --locked` too. For each known vulnerability, look up whether it is used in attacks;
   those come first (`SSC-036`).
   A reviewer who did not write the change tests the surfaces that
   take outside data, such as documents, pasted text and stored files (`SCT-022`,
   `SCT-024`). No finding of medium severity or higher may stay open.
2. On `release/vX.Y.Z`, change the version in `Cargo.toml`, the lock files and
   `compatibility.toml`, and turn `Unreleased` in the changelog into the release
   notes. Name the first 12 characters of the Rune revision there. The pull request
   contains the title and the text of the GitHub release with the sections of
   `DOC-061`, so that the approval covers them (`GIT-036`).
3. After the squash merge, set the tag with `python3 .standards/standards.py
   release-tag`, which checks the merged commit against the approved one (`GIT-077`).
   Push it. On the tag, run `scripts/release-evidence.py bundle vX.Y.Z`, and publish the
   GitHub release with the approved text and all files that it wrote.
4. Publish the documentation site with `scripts/docs-deploy.sh`. Then set the
   statuses in `roadmap.yaml` in a pull request of their own.

## Repository layout

| Path | Contents |
| --- | --- |
| `src/`, `tests/` | The crate |
| `examples/gallery/` | The gallery application, see [`docs/gallery.md`](docs/gallery.md) |
| `trial/` | The program that measures drawing speed |
| `upstream/` | Compiled evidence of what Rune provides |
| `xtask/` | The checks: `cargo xtask` |
| `docs/specs/` | Frozen specifications |
| `docs-site/` | Hugo documentation site |
| `scripts/` | Local maintenance commands |
| `roadmap.yaml` | Canonical roadmap |
| `standards.toml`, `.standards/` | Settings for the company standards, and their vendored copy |
| `context/` | Reference copies of the files that aibox manages |
| `aibox.toml` | Development container configuration |
| `AGENTS.md` | Instructions for AI coding agents |

Do not edit generated files: the Dockerfile, Compose file and
`devcontainer.json` that aibox writes to `.devcontainer/`, and `public/` and
`resources/` in `docs-site/`.

## License

By contributing, you agree that your contribution is licensed under the
[MIT License](LICENSE).
