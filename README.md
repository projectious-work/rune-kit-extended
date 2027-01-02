<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs-site/static/logo/rune-kit-extended-logo-dark.svg">
    <img alt="RuneKit Extended" src="docs-site/static/logo/rune-kit-extended-logo-light.svg" width="420">
  </picture>
</h1>

**Native UI components for data-intensive applications in Rust: data grids, charts, planning, documents and diagrams, built on the [Rune](https://github.com/anomalyco/rune) UI framework.**

[![Release: v0.2.2](https://img.shields.io/badge/release-v0.2.2-1d3352)](https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.2.2)
[![Documentation](https://img.shields.io/badge/docs-website-1d3352)](https://projectious-work.github.io/rune-kit-extended/)
[![License: MIT](https://img.shields.io/badge/license-MIT-1d3352)](LICENSE)

> [!IMPORTANT]
> **Project status: early, v0.2.2.** The components of the table below are built
> and tested headless on Linux, those of v0.2.2 on macOS too, and the [gallery](docs/gallery.md)
> shows them. Their interfaces can still change. Charts and Gantt bars draw at 60 frames per second on
> the [reference desktop](docs/performance.md). Nothing is published on crates.io. The
> [capability matrix](docs/capability-matrix.md) says what is complete and what is partial.

Rune Kit already provides a broad set of components: inputs, virtualized
tables, an editable grid, dock layouts, a node graph, a timeline, Markdown and
basic line and bar charts. Professional desktop tools need more on top of that:
integrated data grids, interactive charts, planning views and document viewers.

`rune-kit-extended` is a Rust library that fills those gaps for developers
who build data-intensive desktop applications. It builds on Rune Kit and does
not fork or replace it.

It draws natively with Rune, in your application's look:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/gallery-analytics-dark.webp">
  <img alt="The Analytics page of the gallery: a table of orders beside two charts" src="docs/images/gallery-analytics.webp">
</picture>

*Analytics: a filter in the table reaches both charts.*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/gallery-planning-dark.webp">
  <img alt="The Plan page of the gallery: tasks with dates beside their bars, linked on a time axis" src="docs/images/gallery-planning.webp">
</picture>

*Plan: tasks, milestones and dependencies, changed by pointer or keyboard.*

**[Open the gallery](https://projectious-work.github.io/rune-kit-extended/gallery/)** to try every component in your browser,
without installing anything. It shows the `main` branch too.

## Scope

This table describes the `main` branch, which is ahead of v0.2.2. The
[changelog](CHANGELOG.md) lists under "Unreleased" what the next version adds.

| Area | What it adds |
| --- | --- |
| UI patterns and forms | Form state and validation, inputs from dates to signatures, property inspector, command palette, notices and tours |
| Data grid | Filter, sort, group and tree models, column management, async data providers, pivot tables, export |
| Charts | A shared native chart engine with scales, axes, marks and interaction, some forty kinds of charts and a chart builder |
| Planning | Gantt, roadmap, board, network, portfolio, resource views, and a calendar by the hour with bookings |
| Documents and editors | Document viewer with charts and plans, Markdown editor, block editor, print view |
| Graphs and maps | Mermaid diagrams, networks, trees, systems, a node editor, and maps that work offline |
| Free canvas | Shapes, arrows, notes, boards and mind maps on a ground without edges, for teams too |
| Drawings and notation | Circuits, automata and geometry as in textbooks, formulas in TeX, chemistry, biology, chess, algorithms and chords |
| Files and media | File manager, page view, image editor, carousel and comparison, JSON tree |
| Workbench | Dashboards, docking, ribbon, a frame for phones |
| Conversations | Messages between people in channels and threads, and questions with answers and votes |
| Mailbox | Messages by day and thread, a reading pane that blocks pictures from outside, and a form to write |
| Assistant and operations | A conversation with an AI service, approval of its actions, log view, catalog of services |
| Themes | 75 color themes and the look of projectious.work, each behind a feature |
| Packages of their own | Adapters for SQLite and HTTP, simulation, and 2D and 3D scenes, in [`crates/`](crates/) |

The [scope page](docs-site/content/docs/scope.md) has the details and the
non-goals. The [roadmap](docs-site/content/docs/roadmap.md) shows the order of work.

## Using the crate

To draw a first chart, follow the
[guide](docs-site/content/docs/getting-started.md).

Releases are Git tags, because Rune itself is not on crates.io. Every capability area is a Cargo feature, and none is on by default:

```toml
[dependencies]
rune-kit-extended = { git = "https://github.com/projectious-work/rune-kit-extended", tag = "v0.2.2", features = ["data-grid"] }
```

The crate re-exports the Rune revision it is built for, as `rune_kit_extended::rune`
and `rune_kit_extended::rune_kit`. Use those, so that your application and this
crate share one Rune.

Rune is large. Add this to your application's `Cargo.toml`, because Cargo applies
build profiles only from the top-level project. It builds dependencies without
debug information. In our measurements, this setting together with lean Rune
features and the `lld` linker cut a cold build from 24 to under 3 minutes:

```toml
[profile.dev.package."*"]
debug = false
codegen-units = 16
```

On Linux, linking with `lld` is also much faster than with GNU `ld`; see
[`scripts/cc-lld.sh`](scripts/cc-lld.sh).

## Compatibility

[`compatibility.toml`](compatibility.toml) states which Rune revision, features,
toolchain and platforms this version supports, and how far each platform was
tested. A theme or an application that depends on Rune directly must use the same
revision, `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`:

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a" }
rune-kit = { git = "https://github.com/anomalyco/rune", rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a" }
```

## Development

Run the fast gate before every pull request. It checks formatting, Clippy,
documentation, tests and the architecture's structure rules:

```bash
cargo xtask check            # everything
cargo xtask fitness          # only the structure rules
cargo xtask budget           # cold-build and rebuild time against the budget
cargo xtask platform         # check, build and test for each platform
cargo xtask --help           # the commands and their options
```

## How it fits together

```mermaid
flowchart TD
    APP[Your application] --> EXT[rune-kit-extended]
    EXT -. feature theme-projectious .-> TH[rune-theme-projectious]
    TH --> KIT[rune-kit]
    EXT --> KIT
    KIT --> RUNE[rune]
```

Arrows mean "depends on". This library defines typed design tokens with neutral
defaults, and a theme can override them. Only the feature `theme-projectious`
brings in a theme, that of projectious.work. Its brand values live in a separate
repository, [rune-theme-projectious](https://github.com/projectious-work/rune-theme-projectious),
which knows nothing of this library.

## Documentation

The documentation is published at
<https://projectious-work.github.io/rune-kit-extended/>. It is built with Hugo
from [`docs-site/`](docs-site/). To preview it locally:

```bash
./scripts/docs.sh serve
```

| Page | Contents |
| --- | --- |
| [Getting started](docs-site/content/docs/getting-started.md) | Draw a first chart |
| [Reference](docs-site/content/docs/reference.md) | Cargo features, compatibility and the API documentation |
| [Troubleshooting](docs-site/content/docs/troubleshooting.md) | Known errors and how to solve them |
| [Automation](docs-site/content/docs/automation.md) | Use an application by command, for tests and agents |
| [Commands for programs](docs-site/content/docs/commands.md) | Offer commands to scripts and AI agents, with a switch for the user |
| [Themes](docs-site/content/docs/themes.md) | Turn on the projectious.work theme and let people choose |
| [Scope](docs-site/content/docs/scope.md) | Capabilities, platforms and non-goals |
| [Architecture](docs-site/content/docs/architecture.md) | Dependency direction, tokens and design principles |
| [Roadmap](docs-site/content/docs/roadmap.md) | Milestones and their exit criteria |

The [documentation site README](docs-site/README.md) lists the prerequisites.

## Contributing and support

Read [CONTRIBUTING.md](CONTRIBUTING.md) before you open a pull request. Use
[GitHub issues](https://github.com/projectious-work/rune-kit-extended/issues)
for questions, bugs and feature requests. Report vulnerabilities privately, as
described in [SECURITY.md](SECURITY.md). Everyone who takes part follows the
[Code of Conduct](CODE_OF_CONDUCT.md).

Notable changes are recorded in [CHANGELOG.md](CHANGELOG.md).

## License

MIT. See [LICENSE](LICENSE).

An application that you build with this library also contains parts from others, such as fonts.
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) says what to ship with it.

Rune is a separate project with its own MIT license. This project is not
affiliated with its maintainers.
