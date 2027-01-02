# Documentation site

The site uses [Hugo](https://gohugo.io/) and the projectious.work brand theme
[`brand-theme-hugo-vanilla`](https://github.com/projectious-work/brand-theme-hugo-vanilla).
The theme is a Hugo module, pinned to `v0.7.0` in `go.mod`. Node packages are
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

The gallery is not part of these commands, so that a change to the text needs no Rust. Without it the
page Gallery says that it is missing. To have it in the preview, run this once, and again after a
change to the gallery:

```bash
./scripts/docs-gallery.sh           # build the gallery and put it into gallery-build/
./scripts/docs-gallery.sh --built   # take over the build in target/gallery/web
```

It needs the tools that `scripts/build-web.sh` checks for.

## Write content

- Pages are Markdown files in `content/`. The front matter `weight` sets their
  order in the sidebar.
- Link to other pages by file name, for example `[Scope](scope.md)`.
- Link to a page of the gallery with `{{< gallery-link "charts" "Charts" >}}`. The first part is
  what stands after `#` in the address of the gallery. `cargo test --all-features --test docs_gallery`
  finds links that lead nowhere.
- Label planned behavior as planned.
- Change milestones in `roadmap.yaml` in the repository root. The roadmap page is
  rendered from it. Each item there, except a phase, needs a `topic` from the list `topics`: the group in which
  the page shows it. Without one the build fails.

## Update the theme

Read the [theme's changelog](https://github.com/projectious-work/brand-theme-hugo-vanilla/blob/main/CHANGELOG.md)
first. Then run this in `docs-site/`, with the version you want:

```bash
hugo mod get github.com/projectious-work/brand-theme-hugo-vanilla@v0.7.0
hugo mod tidy
```

The site hosts Mermaid itself, in the version of `package.json`. It is newer than the one in the theme's
`src/data/cdn.yaml`, which has a known weakness. Look at the diagram on the page Architecture after each
change of the theme or of Mermaid, and run `scripts/check-licenses.sh`: Mermaid's file contains other packages.
`static/vendor/mermaid/NOTICE.txt` names the version of elkjs in it.

## Publish

GitHub Pages serves the site from the root of the `gh-pages` branch. Maintainers
publish it from an up-to-date, clean checkout of `main`:

```bash
./scripts/docs-deploy.sh --dry-run   # build everything, push nothing
./scripts/docs-deploy.sh             # publish
```

The script publishes only commits that are on `origin/main`. It builds the gallery of that commit,
with the notices of third parties, and publishes nothing if one of its files is missing. The site
keeps only this one build; earlier ones stay in the history of `gh-pages`. The first run creates
`gh-pages`. It needs push access and the GitHub CLI, `gh`, signed in. Never edit
`gh-pages` by hand.
