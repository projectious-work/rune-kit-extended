# gallery-on-site: overview (feature, v1)

Informative. The requirements and the interface catalog are normative.

## Goal

Whoever wants to see the library tries it in the browser with one click from the documentation, without building it or being
given a file.

## What this feature delivers

- A page about the gallery on the documentation site, and the gallery itself beside it.
- Links from the capability areas of the documentation to the matching pages of the gallery.
- A script that puts the browser build into the site, and one that collects the license texts of everything in the build.
- Publishing that builds the gallery from the published commit and stops if a part is missing.

## Evidence

Tried on 2026-12-29 with the browser build of `5c046de`, served by a plain file server under the address of the site, in Chromium
159 without a window and without WebGPU, on 4 processors of a cloud machine that compiled at the same time.

| Checked | Result |
|---|---|
| What is loaded before the first picture | 22.9 MB, 9.0 MB with gzip |
| Requests | all to the folder of the gallery; none failed |
| Link to `#price` | opens the price chart |
| Drawing by the processor, standard test | 28 to 37 pictures a second while plots with up to 100,000 samples and a Gantt chart move, 58 with the clip |
| A missing file, no JavaScript | the texts of `app` appear |
| Crates in the build | 77, each with a license text |

Not measured: Firefox and Safari, a computer of a visitor, the time to load over the internet, and whether GitHub Pages
compresses the program.

## Scope and non-goals

In scope: the page, the links, the build for the site, the notices, and the checks before publishing. Not in scope: pages and
behavior of the gallery itself (`gallery-application`), use without a network, one gallery for each release, counting of
visitors, phones and tablets, and publishing without a person starting it.

## Success criteria

- From the start page of the site, two clicks open the gallery.
- After each publication, the page names the published commit.
- No link of the site into the gallery leads nowhere; `cargo test` shows it.

## Assumptions and dependencies

- The browser build works from any folder of a web server and keeps the open page in its address (`gallery-application`).
- GitHub Pages serves the site from the branch `gh-pages`, with files up to 100 MB.
- Who publishes has the Rust tools that `scripts/build-web.sh` checks for.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| One build, that of the last publication | one build for each release | each adds about 25 MB to the site, and there is one release so far |
| The gallery fills a page of its own | embedded in a page of the site | it needs the room of a window, keys such as Ctrl+K, and its own address |
| No use without a network | the browser keeps the gallery and asks before an update | a visitor tries it once; stale copies would be a new kind of error |
| The site also builds without the gallery | the gallery is always built | a change to a text takes a second instead of five minutes and needs no Rust |
| An own script collects the notices | the tool `cargo-about` | several parts of Rune stand only in notice files or in the head of source files, which that tool does not read |

## Risks

| Risk | Level | Response |
|---|---|---|
| Each publication with a changed gallery adds about 9 MB, compressed, to the history of `gh-pages` | medium | an unchanged gallery adds nothing; the history of that branch can be cut by a person later |
| Many visitors reach the traffic limit of GitHub Pages, 100 GB a month as a soft limit | low | about 4,000 starts uncompressed; the start page loads nothing of the gallery |
| The gallery shows more than the last release has | low | the page says so and names the commit |
| Slow on old computers without WebGPU | low | the page says that drawing is slower there |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Speed in Firefox and Safari; it changes no requirement | the owner, by trying the published gallery | after the first publication |

## Release and rollback

Nobody has to do anything; every address of the site stays. To take the gallery back, revert the change and publish the site
again: the folder `gallery/` disappears from it.
