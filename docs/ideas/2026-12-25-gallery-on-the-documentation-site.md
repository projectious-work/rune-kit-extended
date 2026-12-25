---
title: Gallery on the documentation site
status: adopted
roadmap: F-61
recorded: 2026-12-25
source: The owner's decision on 2026-12-25 after an agent session read github.com/MarvKalani/k-lani-desktop, commit 7c97d60, to learn from it; no code was taken over
---

# Gallery on the documentation site

## Problem or opportunity

Whoever wants to see the library has to build the gallery or be given a ZIP file. The project that was read lets a link
open a program directly.

## Proposal

- The documentation site serves the browser build and links to it from its start page and the component pages.
- The page states the version it was built from and that nothing entered leaves the browser.
- The build of 2026-12-24 is 24.6 MB, of which WebAssembly is 22.8 MB; the page shows that it is loading.

## Open questions

- Each release adds a build to the branch `gh-pages`. Is one build kept, or one per version?
- Does the site need offline use? The project that was read loads an update completely and asks before it switches.
- Which browsers without WebGPU draw the gallery fast enough with Rune's CPU renderer?
