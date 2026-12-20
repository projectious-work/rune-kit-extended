# 0003. One pinned Rune revision, releases as Git tags

- **Status:** Proposed
- **Date:** 2026-12-20
- **Deciders:** owner (pending)

## Context

Facts checked on 2026-12-20:

- Rune is version 0.0.1. Its README says that pinning a Git revision is the supported way to use it.
- Its README describes development builds on crates.io as `rune-ui` and `rune-ui-kit`. Neither name
  exists there yet.
- crates.io does not accept a package that has a dependency available only from Git.
- Cargo treats each pair of Git URL and revision as a separate source. Two revisions in one program give
  two incompatible `Kit` types, so host, library and theme must use the same one.
- The upstream project takes issues but no pull requests.

| Option | Assessment |
|---|---|
| **Git tags of this repository, one pinned revision** | Works today; the host must match the revision |
| Publish to crates.io | Not possible until Rune is published there |
| Fork Rune and publish the fork | Against `RKE-007`; permanent maintenance |

## Decision

Pin one full commit hash in the workspace and record it, with package names, features, toolchain and tested
platforms, in `compatibility.toml`. Release as Git tags; themes depend on a tag or a commit. Re-export `rune` and `rune_kit`, so a host
can depend on this library alone and is then always on the right revision. A revision change is a breaking
change. Publish to crates.io once Rune's crates are there; the core crate could go earlier.

## Consequences

- Themes and hosts upgrade together with this library.
- A wrong revision shows up as confusing type errors. The getting-started page must explain this.
- Milestone M5 depends on an upstream step that this project does not control.

## Governance

Fitness functions `one-rune-revision` and `compatibility-record`; the consumer build of `RKA-072`. Review this record when Rune appears on crates.io.
