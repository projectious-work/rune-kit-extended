# Contributing to rune-kit-extended

Contributions are welcome. The project is in its planning phase, so the most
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
[`workspace-and-checks@v2`](docs/specs/workspace-and-checks/v2/).

- All Rune crates come from one revision, `rev` of `rune` in `Cargo.toml`. To
  upgrade Rune, change every `rev` to the same full 40-digit hash and update
  `Cargo.lock`.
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

You need Hugo Extended, Go and Node.js. See the
[documentation site README](docs-site/README.md) for versions.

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
container.

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin wasm32-unknown-unknown
softwareupdate --install-rosetta
CARGO_TARGET_DIR=target/mac cargo xtask platform
```

Run it before a release, and after a change of the pinned Rune revision or the
toolchain. It is not part of `cargo xtask check`. The results go into the table
in [`docs/dev-notes/F-43-platform-build-trial.md`](docs/dev-notes/F-43-platform-build-trial.md).

## Other checks

Run these checks as well. The first covers the company standards and
`roadmap.yaml`; the others cover shell scripts:

```bash
python3 .standards/standards.py check
shfmt -i 2 -ci -d scripts/*.sh
shellcheck scripts/*.sh
```

All checks run locally. This repository does not use GitHub Actions.

## Company standards

This repository follows the
[projectious.work standards](https://github.com/projectious-work/standards).
`standards.toml` holds the settings for this repository. The standards themselves
are copied into `.standards/`, with generated agent skills in `.agents/skills/` and
links in `.claude/skills/`. Do not edit those copies. To upgrade, run the `install`
command from a newer release of the standards repository.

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

## Repository layout

| Path | Contents |
| --- | --- |
| `src/`, `tests/` | The crate |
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
