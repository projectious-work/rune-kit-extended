# Handover: E0 discovery work, paused 2026-12-21

Paused at the owner's request (`/s-pause`). This file lives only on `fix/f-02-review-findings` and is
removed in the change that completes F-02 (`AUS-021`).

## 1. Goal and scope

Implement roadmap phase **E0 Discovery** autonomously, as far as the owner's approvals allow:

- **F-02** Workspace and local checks: implemented and merged (#6, `624f46e`), spec
  `workspace-and-checks@v1` frozen. Not yet `done`: a conformance review found gaps; fixes are on this
  branch, `fix/f-02-review-findings`.
- Draft feature specs, not frozen: F-01 `upstream-inventory@v1` (#8), F-03 `rendering-trial@v1` (#9),
  F-36 `compatibility-record@v1` (#10), F-43 `platform-build-trial@v1` (#11), F-44
  `gallery-application@v1` (#12, also adds F-44 to `roadmap.yaml`), and `workspace-and-checks@v2` (#13).
- F-44 is the owner's request of 2026-12-21: a test application (the gallery) that shows every
  component, tested on Linux, built for the Mac the way aibox builds `scripts/build-macos.sh` (`lts/v0`).

## 2. Branches and commits (all pushed to origin)

| Branch | Head | PR | State |
|---|---|---|---|
| `fix/f-02-review-findings` | this commit (fixes at `2d3feec`) | none yet | fixes done, re-verification stopped |
| `spec/f-01-upstream-inventory-v1` | `105ec03` | #8 draft | spec draft |
| `spec/f-03-rendering-trial-v1` | `4b4d6ce` | #9 draft | spec draft, owner answers applied |
| `spec/f-36-compatibility-record-v1` | `1338bbd` | #10 draft | spec draft |
| `spec/f-43-platform-build-trial-v1` | `0d10e68` | #11 draft | spec draft, owner answers applied |
| `spec/gallery-application-v1` | `a42f246` | #12 draft | spec draft (F-44), owner answers applied |
| `spec/workspace-and-checks-v2` | `fc1b8f5` | #13 draft | spec draft |
| `main` | `192e6ca` | | concept, architecture, workspace-and-checks v1 frozen and tagged; site deployed (gh-pages `8b51a18`) |

## 3. Done, with checks

- Frozen, merged and tagged with the owner's approval: `spec/rune-kit-extended/v1` (`93df9bb`),
  `spec/rune-kit-extended-architecture/v1` (`f23c52d`, ADR-0001..0007 accepted),
  `spec/workspace-and-checks/v1` (`24d1bbf`); F-02 code merged (`624f46e`). Freeze checksums verified on
  main.
- Site pages Scope, Architecture, Getting started, home and README updated from the frozen specs, merged
  (#7, `192e6ca`) and deployed; link check 0 bad; live page verified.
- F-02 first review (independent agent): no must-fix, but WSC-017, -018, -019, -023 partially satisfied
  (findings F1–F12). Fixes `a081a0c` + dev-note entry `2d3feec`: 21 new tests in
  `xtask/tests/review_findings.rs`, 20 of them shown to fail on main and pass after; `cargo xtask check`
  passes (3 skipped); `cargo test -p xtask -- --ignored` 3 passed; shellcheck clean. Reported by the fix
  agent, not yet independently re-verified.
- All six spec drafts: `check-specs` ok, every requirement cited by a journey.
- Gallery trial (scratch app, not in the repository): a Rune window renders under Xvfb with Mesa
  llvmpipe; `--snap` renders headless with Rune's `devtools` feature; everything compiles for
  `aarch64-apple-darwin`. Details in `gallery-application@v1` overview.

## 4. In progress

- Independent re-verification of the F-02 fixes (`SDD-047`) was **stopped by the pause** before it
  reported. It must be run again from the start by a fresh reviewer (not the fixer, not the first
  reviewer).
- No uncommitted changes anywhere.

## 5. Decisions

Taken by the owner on 2026-12-21: accept ADR-0004 and ADR-0005; freeze and merge PRs 2, 3, 5, 6; mark F-02
done, update site pages and redeploy, draft E0 specs; build a gallery test app; macOS builds on the Mac
as aibox does (no SDK in the container); one `workspace-and-checks@v2` for all rule changes; F-03 as a
separate trial program; F-43 defaults to `all` features per target.

Open for the owner:
- Approve merging `fix/f-02-review-findings` and marking F-02 `done`, after re-verification passes.
- Freeze order and approval of exact revisions: `workspace-and-checks@v2` (#13) first, then the feature
  specs that depend on it.
- Open questions in each draft's `overview.md`: F-01 U2, U3, U5, U6; F-03 R1 (reference Mac model, chip,
  memory, macOS, display), R3–R8; F-36 C1–C5, C7; F-43 Q2–Q6, Q8, Q10, Q11; F-44 G2–G5.
  F-36 C6 and F-01 U4 are settled by v2.

## 6. Next actions

1. Start a fresh independent reviewer on `fix/f-02-review-findings` with the brief in the session log
   (conformance matrix WSC-001..024, F1–F10 and F12 status, regressions such as false positives on
   `use std::fmt;` or `use std::collections::{HashMap, BTreeMap};`).
2. On a clean result, add the roadmap change (`F-02 status: done`, `specs: [workspace-and-checks@v1]`,
   `devNote: docs/dev-notes/F-02-workspace-and-local-checks.md`), remove this file, open the PR and ask
   the owner to approve the exact revision.
3. Ask the owner the open questions of section 5, then the freeze of #13 and the feature drafts.
4. After freezes: implement F-44 (gallery), add the display packages to `.devcontainer/Dockerfile.local`.

## 7. Risks and unverified claims

- The F-02 fix results are the fixer's own report; unverified until step 1.
- Display packages (xvfb, mesa-vulkan-drivers, libvulkan1, libxkbcommon-x11-0, libx11-xcb1, x11-apps,
  vulkan-tools) were installed with apt in the running container only; a rebuild removes them until
  `Dockerfile.local` has them.
- Stripes in an Xvfb window screenshot of the trial app are unexplained (`--snap` was clean).
- Adding `devtools`, `embedded-fonts`, `x11` to the dev-dependencies (v2) may raise the build budget;
  not measured yet.
- Worktrees, the gallery trial app, the aibox reference copy and tool installs (Hugo, Go) are in the
  session scratchpad and may be gone; everything needed is on the pushed branches.
- Disk was 94 % full (56 GB free); F-01 and F-03 add separate Rune builds.
