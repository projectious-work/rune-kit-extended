# 0007. Lean build settings

- **Status:** Accepted
- **Date:** 2026-12-20
- **Deciders:** owner, in the working session of 2026-12-20

## Context

Every test of a component compiles Rune. Rune publishes no prebuilt libraries and no container image;
Docker Hub has none either (checked on 2026-12-20). Compiled Rust libraries can be reused only with the
same compiler, target, features, profile and paths.

The development container mounts Cargo's downloaded sources from the host, so they survive a container
rebuild. Compiled output would go to `target/` in the workspace, which is the folder shared with the
host: slower for many small files, and on a disk that was 94 % full.

Measured on 2026-12-20 with a trial crate against Rune `834d403` (8 cores, 10 GB memory, 6 jobs):

| Settings | Cold build | Rebuild after a test change |
|---|---|---|
| Rune's default features, full debug information, GNU `ld` | 24 min 35 s | 19 to 28 s |
| Needed features, dependencies without debug information, `lld` | 2 min 26 s | 1.8 to 2.3 s |

The settings were changed together; the effect of each alone was not measured.

| Option | Saves | Upkeep |
|---|---|---|
| Prebuilt Rune | not available | none exists |
| Own container image with compiled Rune | the cold build | rebuild and store a large image for every Rune or toolchain change |
| Shared compiler cache (`sccache`) | parts of a cold build | a cache store; linking is not cached |
| **Lean settings** | most of the cold build, every rebuild | two settings files |
| Lean settings and a container volume for `target/` | possibly faster file access | a volume to manage; declined by the owner on 2026-12-20 |

## Decision

Depend on Rune and Rune Kit with default features off and only the needed features. Build dependencies
without debug information in the `dev` profile. Link Linux targets with `lld`. Keep the build folder `target/` in the
workspace, which survives container rebuilds. Hold builds to the budget in
`build_budget`.

## Consequences

- The cold build is paid once per Rune revision, not per container rebuild.
- The budget was measured on the container's own disk; it is measured again in the shared folder.
- Backtraces into dependencies show no line numbers. Our own code keeps its debug information.
- Profiles apply only in this repository; the README shows hosts the same setting.
- The container needs `lld`, which the aibox configuration must provide.
- Revisit a container image or a cache if the budget is exceeded or a second team builds often.

## Governance

Fitness function `build-settings`; the build budget of `RKA-080`, measured and recorded in
`docs/performance.md`.
