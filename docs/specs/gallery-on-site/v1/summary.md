# Visitors can try the library in their browser

## In short

The documentation gets a page from which anyone can open the gallery, the program that shows every component of the library.
Until now they had to build it themselves or be given a file.

## Key figures

| Figure | What it says |
|---|---|
| 22.9 MB | is loaded before the gallery starts, or 9.0 MB if the server compresses it |
| 77 | parts by others are in the program, each with its license text beside it |
| 28 to 58 | pictures a second without the graphics processor, measured on a busy cloud machine |

## What changes

| Topic | Before | After |
|---|---|---|
| Trying the library | Build it or be given a file | Open it from the documentation |
| Documentation of a component | Text only | Text with a link to the component in the gallery |
| License texts of others | Not in the browser build | Always beside it, or the build stops |
| Publishing the site | Builds the pages | Builds the pages and the gallery; takes about five minutes longer |

## What it looks like

![The page about the gallery](design/page.png)

![The gallery in the browser](design/app.png)

## Options with pros and cons

### One gallery, always the last published state (recommended)

The site holds one gallery. The page names the exact state it was built from.

- For: small, and always up to date.
- Against: it can show something that the last release does not have yet.
- Effort: low

### One gallery for each release

Every release keeps a gallery of its own on the site.

- For: a user of an older release sees exactly that release.
- Against: the site grows by about 25 MB with each release, and links have to choose one.
- Effort: medium

## What you decide

| Point | What it means |
|---|---|
| Only the last state | Earlier galleries are not kept on the site. |
| Only with a network | The gallery is loaded from the site and is not installed for use without a network. |
| Growth | Each publication with a changed gallery adds about 9 MB to the project's storage at GitHub. |
| Going public | With the next publication of the documentation, anyone can open the gallery. |

## Promises

| Promise | Kept by |
|---|---|
| What a visitor types stays in their browser. | `GOS-007`, `GOS-013` |
| The page says from which state the gallery was built. | `GOS-005`, `GOS-009` |
| The gallery is never published without the license texts of others. | `GOS-003`, `GOS-010` |
| No link leads to a page that the gallery does not have. | `GOS-006` |

## The contract in prose

The documentation site gets a page called Gallery, in its menu and on its start page. The page has a button that opens the
gallery and says how much is loaded, from which version and commit it was built, that it can be ahead of the last release, which
browsers are supported, and that typed text does not leave the browser. A table names good pages to start with. On the page
about the scope of the library, each area links to its pages in the gallery. A test fails if such a link leads nowhere.

The gallery fills a page of its own. While it loads, it says so and names the size. If a file is missing, the program cannot
start, or JavaScript is turned off, it says that instead. It asks no other computer for anything.

Beside the gallery stand two files with the notices of others: one for every crate in the build, with fonts and data tables, and
one for the standard library of Rust. The build stops if it finds no license text for a crate.

A script builds the gallery and puts it into a folder that the site takes over. This folder is not part of the repository. A
writer who changes only a text does not need it: the site then builds without the gallery and says so.

Publishing stays one command that a person starts. It now builds the gallery of the published commit first. If a file is
missing or the page names another commit, nothing is published. The site holds one gallery; the next publication replaces it.
