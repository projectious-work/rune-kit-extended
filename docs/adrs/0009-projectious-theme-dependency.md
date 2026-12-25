# 0009. This crate knows the projectious.work theme, not the reverse

- **Status:** Proposed
- **Date:** 2026-12-25
- **Deciders:** owner; the direction was decided on 2026-12-25, the record waits for approval

## Context

`rune-theme-projectious` holds the brand's values and, behind its features `extended` and `charts`, their assignment to the
token groups of this crate. For that it depends on this crate. The owner wants the theme to depend on Rune only, and wants
this crate to offer the theme as one choice among others. Cargo allows no circle, so one direction must go.

| Option | Theme free of this crate | Choice in this crate | Cost |
|---|---|---|---|
| Keep the direction | no | only in the theme's repository | none |
| **Optional dependency of this crate on the theme** | yes | yes | this crate names one brand; releases have an order |
| A third package that connects both | yes | no, a host needs one more package | a repository and releases of its own |
| Copy the values into this crate | yes | yes | two sources for one brand |

## Decision

This crate gets the feature `theme-projectious`, off by default, which adds the theme as an optional dependency and the module
`view.theme_projectious` with the assignment. The values stay in the theme. The theme drops its dependency on this crate
first.

## Consequences

- An application with plain Rune uses the theme without ever loading this crate.
- A host of this crate without the feature has no theme in its dependency tree.
- A new Rune revision goes to the theme first and then to this crate; until then this crate stays on the old one.
- The exception holds for this theme only. Other brands use the token contract from outside.
- Revisit this record if a second brand wants the same place: then a package per brand is better.

## Governance

Fitness functions `no-theme-dependency` and `one-rune-revision`; `RKA-074`, `RKA-094`, `RKA-095`.
