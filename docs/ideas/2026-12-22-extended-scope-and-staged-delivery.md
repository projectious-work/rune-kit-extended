---
title: Extended scope and staged delivery
status: open
recorded: 2026-12-22
source: Research agent's implementation briefing v2 (2026-12-22), assessed in an agent session at the owner's request
---

# Extended scope and staged delivery

## Problem or opportunity

The briefing proposes to widen the library into a toolkit for applications, 2D and 3D scenes,
simulations and games. The owner wants a roadmap on which agents can work alone for long stretches, with
stop points where the owner tries a compiled gallery.

The briefing's text is not in this repository. This file records what was judged and why.

### Assessment

| Briefing proposal | Verdict | Reason |
|---|---|---|
| Linked workbench as the first real slice: grid, chart, Markdown note | Adopt as F-45 in E1 | It proves identity, late answers and shared selection early, and it is a demo worth looking at |
| Prove that a small consumer pulls in only what it uses | Already covered | `RKA-007`, `RKA-008`, `RKA-072` |
| Excel export | Idea F-47 | Useful and separable; the library returns bytes, the host writes the file (`RKE-050`). Needs a concept change |
| PDF page view | Idea F-48 | Rune rasterizes PDF on macOS only. Other platforms need a native PDFium library, so the host should supply the provider |
| Vello, Bevy, Rapier, 2D and 3D scenes, simulation, games | Not in this scope; one limited trial, idea F-49 | Goes beyond the seven areas of `RKE-004`. It serves other users and would compete with every grid, chart and planning item |
| Register of 263 capabilities in five technology stacks | Do not adopt | It marks 101 rows as purely the host's job (network, databases, login, AI services). F-01 keeps the matrix to the concept's own capabilities |
| Separate headless packages | Not now | ADR-0002 already keeps the models free of Rune and names when to reconsider |

### Facts checked on 2026-12-22

- **Rune moves very fast.** Its main branch is 731 commits ahead of our pin `834d403`, which is less than
  two days older. The briefing's second revision, `e8f83c8`, is 624 commits ahead. The public items of the
  table, editable grid, token and Markdown sources changed little; Mermaid's layout changed a lot.
- **The browser build works at our pin.** Rune's `web-hello` example built in 310 s cold in the
  development container with 5 jobs: 24.5 MB, 9.2 MB with gzip. It was not opened in a browser.
- **WebGL2 is gone.** At our pin, `rune/webgl` is a deprecated switch without effect. Browsers without
  WebGPU use Rune's CPU renderer. The frozen architecture and the drafts of F-36 and F-43 still name
  WebGL2 and need a correction.
- **Embedding a foreign 3D engine is unproven.** Rune replaced `wgpu` with its own `rune-gpu`, so Bevy's or
  Vello's `wgpu` types do not fit directly. Rune's own compositor hook lets an application draw with custom
  shaders, so a small native 3D view looks possible; nobody has tried it here.

## Proposal

### Stop points

At each stop the owner tries the gallery. At the end of a phase the owner then decides two things in one
sitting: merge the finished phase, and freeze the specifications of the next one. Stop 4 is a review only.

| Stop | Phase | What the owner can try |
|---|---|---|
| 1 | E0 | Gallery in browser and on the Mac: a zoomable plot with lines, bars, points, candles and draggable Gantt bars; speed measured on the Mac |
| 2 | E1 | Linked workbench: editable grid, core charts, Markdown note |
| 3 | E2 | Candlesticks with volume, Gantt view, forms, property inspector |
| 4 | E3, first half | Grouping and totals, remote data, live charts, Gantt editing |
| 5 | E3, second half | Calendar and resource views, charts in documents, dashboards, complete example applications |
| 6 | E5 | Release candidate |

E4 follows as separately chosen ideas.

### Gallery format

One Rust source, two builds:

- **Browser (default for every stop).** Built in the container as static files. The owner serves the folder
  on `localhost`; the Mac needs no Rust. A page with a short bundled video shows Rune's own player.
- **Native Mac application.** Built on the Mac by a script. Needed at stop 1, because frame times count only
  there (`RKA-048`), and useful whenever speed or feel is in question.

### Changes to the order

- F-10 (plot engine) and F-11 (core charts) move from E2 to E1, because the linked workbench needs them.
- F-05 (forms) and F-07 (property inspector) move from E1 to E2.
- E5 no longer waits for E4.
- F-44 joins E0 and gains the browser build. New: F-45 and F-46 planned; F-47 to F-49 as ideas.

### How agents work between stops

1. One phase branch per phase. Feature work merges into it; `main` changes once per phase, at its last stop, after the
   owner's approval (`GIT-034`, `SDD-039`). The approval mode stays `owner`.
2. At most three sub-agents at once: Opus 5.6 for specifications, architecture and review, Sonnet 5.6 for
   specified work packages and acceptance tests, Haiku 5.5 for searches and fixtures (`BUD-005`, `BUD-015`).
   Acceptance tests are written by an agent that does not see the implementation (`SDD-034`).
3. A defect in a frozen specification stops only the affected item. Agents continue with the others and
   bring the correction to the next stop.
4. Agents stop early when nothing unblocked is left, a speed target is missed, a dependency outside the
   plan is needed, or a security question appears.
5. Rune is upgraded at most once per phase, at its start (F-46).

### Smaller E0

The five open E0 drafts are heavy for groundwork; the rendering trial alone has 73 requirements. Before
freezing they are cut to what stop 1 needs:

- F-01 covers only the Rune parts that E0 and E1 use, and grows with each phase.
- F-43 covers all features together per platform; the full matrix waits for E5.
- F-44 shows the plot from F-03 instead of empty pages, and gains the browser build.

## Open questions

1. Is the scope right: workbench library now, scenes and games only as a later trial?
2. Is the browser gallery the default, with the Mac build where speed matters?
3. Which Mac is the reference desktop: model, chip, memory, macOS version and display? Needed for stop 1.
