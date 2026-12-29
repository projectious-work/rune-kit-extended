# Documentation site

The site uses [Hugo](https://gohugo.io/) and the projectious.work brand theme
[`brand-theme-hugo-vanilla`](https://github.com/projectious-work/brand-theme-hugo-vanilla).
The theme is a Hugo module, pinned to `v0.6.0` in `go.mod`. Node packages are
locked in `package-lock.json`.

## Prerequisites

- Hugo 0.164.0 or newer; the extended edition is not needed
- Go 1.22 or newer, which Hugo uses to fetch the theme
- Node.js 20 or newer, with npm

## Commands

Run these from the repository root:

```bash
./scripts/docs.sh serve   # live preview at http://localhost:1316/rune-kit-extended/
./scripts/docs.sh build   # production build into docs-site/public/
```

The build fails on Hugo warnings and on broken references to other pages. It does
not check external links.

## Write content

- Pages are Markdown files in `content/`. The front matter `weight` sets their
  order in the sidebar.
- Link to other pages by file name, for example `[Scope](scope.md)`.
- Label planned behavior as planned.
- Change milestones in `roadmap.yaml` in the repository root. The roadmap page is
  rendered from it.

## Update the theme

Read the [theme's changelog](https://github.com/projectious-work/brand-theme-hugo-vanilla/blob/main/CHANGELOG.md)
first. Then run this in `docs-site/`, with the version you want:

```bash
hugo mod get github.com/projectious-work/brand-theme-hugo-vanilla@v0.6.0
hugo mod tidy
```

The site hosts Mermaid itself. Keep its version in `package.json` equal to the
one in the theme's `src/data/cdn.yaml`.

## Publish

GitHub Pages serves the site from the root of the `gh-pages` branch. Maintainers
publish it from an up-to-date, clean checkout of `main`:

```bash
./scripts/docs-deploy.sh --dry-run   # build everything, push nothing
./scripts/docs-deploy.sh             # publish
```

The script publishes only commits that are on `origin/main`. The first run creates
`gh-pages`. It needs push access and the GitHub CLI, `gh`, signed in. Never edit
`gh-pages` by hand.
