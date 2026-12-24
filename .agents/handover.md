# Handover: roadmap work after the freeze of E1 to E3

Paused on 2026-12-24 because the owner reboots the computer. All sub-agents and checks were stopped.

## 1. Goal and scope

Build all roadmap items autonomously until the roadmap is finished (owner's instruction of 2026-12-23). Every merge
into `main` and every freeze needs the owner's approval. Items in work: F-23, F-24, F-26, F-38, F-39 (ideas of E3);
F-25, F-27, F-31, F-40 (E4).

## 2. Branches, all pushed

| Branch | State |
|---|---|
| `main` | Rune `6e57ad7` (#49) and the 24 specifications of E1 to E3, frozen and tagged on 2026-12-24 |
| `feat/e1` at `831fb88` | Code of E1 to E3 with `main` merged. Meant for `main` |
| `feat/e3-ideas` at `5cc7e61` | `feat/e1` plus F-23, F-24, F-26, F-38, F-39 and their gallery pages |
| `feat/e4-ideas` (this file) | `feat/e3-ideas` plus F-31 critical path and F-27 treemap, sunburst, Sankey |
| `feat/e4-f25` | **Unfinished**: pivot tables, on top of `feat/e4-ideas` |
| `feat/e4-f40` | **Unfinished**: working hours and capacity analysis, on top of `feat/e4-ideas` |

Draft specifications, one branch and draft pull request each: delivery-charts@v1 (#51), kanban-board@v1 (#52),
task-network@v1 (#53), advanced-inputs@v1 (#54), diagram-view@v1 (#55), document-viewer@v2 (#56),
gallery-application@v3 (#57), critical-path@v1 (#58), hierarchy-charts@v1 (#59). Without a pull request so far:
`spec/f-25-pivot-tables-v1`, `spec/f-40-capacity-analysis-v1`.

## 3. Done, with checks

- `feat/e1`: 1,090 tests passed; 2 tests of `xtask` failed because a specification was no longer a draft, corrected in
  `831fb88`, after which that test file passed (22). Fitness 16 of 16, clippy and doc clean.
- `feat/e3-ideas` at `5cc7e61`: 436 tests of the library, gallery and new parts passed, clippy clean, five of the
  fitness functions passed. The **full check was stopped by the pause**: xtask, trial, upstream, the test build,
  core_charts, acceptance_gallery and linked_workbench had passed; fitness in full, gallery, all other tests,
  doc tests, clippy and doc were open.
- `feat/e4-ideas`: library (300), critical_path, hierarchy_charts and task_network passed together;
  tokens_and_stories was stopped by the pause. No full check yet, no gallery pages for F-27 and F-31.

## 4. In progress

- F-25 and F-40: code, tests and draft specification are written, but **never compiled or tested to the end**. The last commit
  of each branch is the state in which the work was stopped.

## 5. Decisions

- Owner, 2026-12-24: merge #49; freeze all 24 specifications with the four recommendations. Both done.
- Told to the owner after the freeze: the planning views do not use the plot engine (`RKA-034`), so that every item
  has a role and a name. No objection so far.
- Agent: new parts stay on `feat/e3-ideas` and `feat/e4-ideas`, so that `feat/e1` holds frozen specifications only.
- Open for the owner: test the demo on the Mac; then whether `feat/e1` goes into `main`; then the freeze of the
  drafts #51 to #57 (#58 and #59 with E4).
- For the bundle: `FileDrop` asks Rune for the size of a dropped file, which reads file metadata, only when the host sets
  `max_size` (`RKA-055`; recommendation: accept).

## 6. Next actions

1. Read `/workspace/tmp/agent-tools/BRIEF.md` (local, ignored by git); the scripts beside it use worktree paths of the old
   scratchpad, which has been removed: change `S` and create the worktrees again.
2. Full check of `feat/e3-ideas` (`checks-ideas.sh`), then the browser demo from it (`scripts/build-web.sh`; its
   `wasm-bindgen` is in `tmp/agent-tools/bin`), then the bundle of #51 to #57 for the owner.
3. Finish F-40 (capacity_analysis, critical_path and planning_views tests), then F-25 (pivot_tables), merge both into
   `feat/e4-ideas`, open their pull requests.
4. Gallery pages for F-25, F-27, F-31 and F-40; full check of `feat/e4-ideas`.
5. Rest of E4: F-28, F-29, F-30, F-32, F-41, F-42, F-47 (needs a change of the concept), F-48, F-55, F-57; then E5, E6.
6. At the end of the phase: move Rune to a newer revision (two commits newer on 2026-12-24, both not urgent). Look at the
   issues of this repository from time to time; none was open on 2026-12-24.

## 7. Risks and unverified claims

- Nothing was seen in a real browser or on a Mac since the gallery was rebuilt; the web demo in `tmp/mac-app` is of
  `53ccd24` and has none of the new parts.
- `critical-path` counts a working day as 24 hours until F-40 is merged; its specification then needs new text.
- The critical path has no random test for timed tasks and nested summaries. Frame times at the limits of the new charts and
  the network are not measured.
- Rune lays out a hostile Mermaid text of 256 KiB in up to 1.5 s (debug build), during which the window waits.
