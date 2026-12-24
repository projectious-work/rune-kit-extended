---
title: Extended scope and staged delivery
status: adopted
roadmap: F-44
recorded: 2026-12-22
source: Research agent's implementation briefing v2 (2026-12-22), assessed in an agent session at the owner's request; decided by the owner on 2026-12-22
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
| 2D and 3D scenes, simulation, games | Adopt as phase E6 (F-49 to F-54, F-58), in packages of their own | The owner plans a business application with 3D and simulation. Separate packages keep them out of every other application (ADR-0008) |
| Vello and Bevy as drawing engines | Do not adopt | They draw through `wgpu`, which Rune no longer uses. Scenes draw through Rune's own compositor. Entity and physics libraries that do not draw stay possible |
| Register of 263 capabilities in five technology stacks | Do not adopt as a register; its gaps became F-55 to F-57 | See below |
| Separate headless packages | Not now | ADR-0002 already keeps the models free of Rune and names when to reconsider |

### The 101 capabilities marked as the host's job

The register marks 101 of its 263 rows as the host application's job. That is right for the part that opens
connections, stores data or holds secrets: the library does none of this (`RKE-009`, `RKE-050`). But 23 of the 101 rows
also name a part of the interface. That part belongs in the library:

| Rows about | Part for the library | Item |
|---|---|---|
| AI requests, tools, agents, sources | Streamed answers, approval of actions, trace, citations | F-55 |
| Offline use, sync, conflicts, roles, presence | Connection and session states, conflict comparison, reason for a refusal | F-56 |
| Speech, image and spectrum analysis, forecasts | Transcripts, overlays on documents and charts of the results | F-09, F-11, F-20 |
| Caches, transactions, SQLite, HTTP | Nothing visible; separate adapter packages once two applications need the same one | F-57 |

### Facts checked on 2026-12-22

- **Rune moves very fast.** Its newest revision, `24916ef`, is 734 commits ahead of our pin `834d403`, which is
  less than two days older. The owner chose to move the pin to it. The briefing's second revision,
  `e8f83c8`, is 624 commits ahead. The public items of the
  table, editable grid, token and Markdown sources changed little; Mermaid's layout changed a lot.
- **The browser build works at our pin.** Rune's `web-hello` example built in 310 s cold in the
  development container with 5 jobs: 24.5 MB, 9.2 MB with gzip. It was not opened in a browser.
- **WebGL2 is gone.** At our pin, `rune/webgl` is a deprecated switch without effect. Browsers without
  WebGPU use Rune's CPU renderer. The owner removed WebGL2 from the
  architecture; version 2 of that specification carries the change.
- **3D and grids can share one application.** A trial drew a Rune Kit table beside two lit, correctly layered
  cubes through Rune's own compositor. A separate simulation with an entity and a physics library gave the
  same result twice. A package that only uses a grid pulled in none of it. The trial ran on a software
  renderer: speed, real GPUs and browsers are untested.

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
| 7 | E6 | 2D and 3D scenes, a repeatable simulation, a small game, and a digital twin linked to a grid, charts and a Gantt plan |

E4 follows as separately chosen ideas. E5 and E6 both need only E3, so the owner can choose their order at stop 5.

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
- F-36 (compatibility record) moves from E0 to E1, because stop 1 does not need it.
- F-44 joins E0 and gains the browser build. New: F-45 and F-46 planned; E6 with F-49 to F-54 and F-58 planned; F-47, F-48
  and F-55 to F-57 as ideas.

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

## Decisions by the owner on 2026-12-22

1. Scenes, simulation and games stay on the roadmap and must not conflict with grids, charts and planning.
2. The stop points and the gallery format are accepted: browser by default, Mac build where speed matters.
3. The reference desktop is a MacBook Air, 15 inch, M2, 2023, with 16 GB of memory. The Mac script records the macOS
   version and display settings with each measurement.
4. WebGL2 leaves the architecture. Everything draws with WebGPU, with Rune's CPU renderer where it is missing.
5. Rune moves to its newest revision.
6. The E0 specifications are cut to stop 1 and approved together. Agents then work alone until stop 1.
