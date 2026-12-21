# rune-kit-extended

**Higher-level, brand-independent UI components and data visualization for [Rune](https://github.com/anomalyco/rune), the native Rust UI framework.**

![Status: planning](https://img.shields.io/badge/status-planning-E05232)
[![License: MIT](https://img.shields.io/badge/license-MIT-1d3352)](LICENSE)

> [!IMPORTANT]
> **Project status: planning.** This repository contains documentation only.
> There is no crate to install yet, and nothing is published on crates.io.
> Everything below marked as planned describes intent, not shipped behavior.

Rune Kit already provides a broad set of components: inputs, virtualized
tables, an editable grid, dock layouts, a node graph, a timeline, Markdown and
basic line and bar charts. Professional desktop tools need more on top of that:
integrated data grids, interactive charts, planning views and document viewers.

`rune-kit-extended` is a Rust library that will fill those gaps for developers
who build data-intensive desktop applications. It builds on Rune Kit and does
not fork or replace it.

## Planned scope

| Area | What it will add |
| --- | --- |
| UI patterns and forms | Form state and validation, property inspector, pagination, command palette |
| Data grid | Filter, sort, group and facet models, column management, async data providers, export |
| Charts | A shared native chart engine with scales, axes, marks and interaction |
| Planning | Gantt, roadmap, calendar and resource views |
| Documents | Document viewer, diagram view and typed chart embeds in Markdown |

The [scope page](docs-site/content/docs/scope.md) has the details and the
non-goals. The [roadmap](docs-site/content/docs/roadmap.md) shows the order of work.

## How it fits together

```mermaid
flowchart TD
    APP[Your application] --> EXT[rune-kit-extended]
    APP --> TH[A theme, e.g. rune-theme-projectious]
    TH --> EXT
    TH --> KIT[rune-kit]
    EXT --> KIT
    KIT --> RUNE[rune]
```

Arrows mean "depends on". This library never depends on a theme. It defines
typed design tokens with neutral defaults, and a theme can override them. The
projectious.work brand values live in a separate repository,
[rune-theme-projectious](https://github.com/projectious-work/rune-theme-projectious).

## Documentation

The documentation is published at
<https://projectious-work.github.io/rune-kit-extended/>. It is built with Hugo
from [`docs-site/`](docs-site/). To preview it locally:

```bash
./scripts/docs.sh serve
```

| Page | Contents |
| --- | --- |
| [Getting started](docs-site/content/docs/getting-started.md) | What you can do today |
| [Scope](docs-site/content/docs/scope.md) | Planned capabilities and non-goals |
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

Rune is a separate project with its own MIT license. This project is not
affiliated with its maintainers.
