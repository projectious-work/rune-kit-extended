# rendering-trial: overview (feature, v1)

Non-normative. Requirements (`RTR-NNN`) are in `requirements.md`, names and values in `interfaces.toml`.

## Goal

Find out, before the plot engine is specified in detail (F-10), whether Rune draws charts and Gantt bars fast
enough on the owner's Mac. ADR-0004 chose an own engine on this condition.

## What stop 1 gets

- **A first slice of the engine** in `model.plot`, plain Rust without Rune: scales, ticks, zoom, pan, five kinds
  of layers, reduction of long lines, one hit test, and a Gantt drag that ends in a proposal.
- **`PlotSurface`** in `view.render`, which draws it and passes on pointer and wheel input. The gallery (F-44)
  shows it; the items marked `use = "host"` are all it needs.
- **The measuring program** `trial/`, its results in `docs/performance.md`, and a verdict against 16.7 ms.

F-10 may rename or extend every item; the crate is unreleased.

## Measure on the Mac

1. Recommended: restart the Mac and open only Terminal. The program records the time since the restart.
2. In the repository folder, run `scripts/build-macos.sh trial`. It checks what is needed and builds.
3. Run the command it prints, and leave the Mac alone for about 4 minutes (5 workloads × 3 runs × about 13 s).
4. Tell the agent the folder in the last line. The agent records the results and the verdict.

## Design notes

- **An own program, not the gallery.** Measuring needs the same input in every run and Rune's `frame-profile`
  feature, which the crate may not enable (`RKA-076`).
- **What is measured.** Rune cannot inject pointer events into a live window, so the scripts call the plot state
  as the pointer handlers do. Rune's own pointer dispatch is not in the figures. `frame-profile` reads clocks
  at each stage, so the figures are slightly too high, which is the safe side.
- **The container has no GPU.** Its rehearsal only shows that the program works.

## Out of scope

Grid and document workloads (F-08, F-09); calendar and time-zone ticks, keyboard use, pending items, tokens and
export (F-04, F-10 to F-13); measurements in browsers and on other computers.

## Answered decisions

| Question | Decision of the owner |
|---|---|
| Separate program or gallery mode? | Separate program (2026-12-21) |
| Reference desktop | MacBook Air 15-inch, M2, 2023, 16 GB, built-in display; the program records the details (2026-12-22) |
| Building on the Mac | One shared script, `scripts/build-macos.sh`, which also checks the prerequisites (F-44) |
| Session of about 4 minutes, restart | Accepted; the restart is recommended and recorded, not required |
| Refresh rate | The display's default |
| Source of frame times | `frame-profile` |
| Manual runs | Left out; the gallery is for trying things by hand |
| Grid and document workloads | Not measured here |
