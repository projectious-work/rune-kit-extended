# 0011. What stays stable from version 1.0

- **Status:** Accepted
- **Date:** 2027-01-01
- **Deciders:** owner; the opening of the types of v0.2.1 was decided on 2027-01-01

## Context

From v1.0.0 a breaking change needs a new major version (`RKE-049`, `CMP-010`). Between v0.2.1 and this record the library added
28 values to enums and 22 fields to structs that hosts can match or build in full. Each would have needed a major version.
`RKA-011` already makes every new Rune revision a major version, because the crate hands Rune's types on.

| Option | Later additions | Cost for hosts |
|---|---|---|
| Leave the types as they are | a major version for each new event or filter | none now, many major versions |
| **Open the types that will grow, `#[non_exhaustive]`** | minor versions | one arm for the rest in a `match` |
| Open all types | minor versions | hosts cannot build plain data such as a `Candle` in their code and tests |

Trial: the gallery of v0.2.1 compiles with the opened types after 16 changed lines.

## Decision

- Enums that will grow are `#[non_exhaustive]`: events, changes, errors, filters, kinds and settings. Enums that are complete by
  their nature stay closed, such as the days of the week, two sides, or the tree of conditions of a table, where a part that is left out gives wrong rows.
- Structs that only the library builds may be `#[non_exhaustive]`. Plain data that hosts build stays open.
- A new field in a struct with `new` or `Default`, in the design layer or in a token group (`RKA-064`) is a minor change. Hosts
  end such a value with `..`, and the documentation says so. Structs that hosts build and that may grow have such a function. This is the one place where `cargo semver-checks` is stricter than we are.
- An item is marked `#[deprecated]` in a minor version before a major version removes it.
- The promise holds for the package `rune-kit-extended`. The packages in `crates/` stay at 0.x and make none.

The rules for users are in [Stability](../../docs-site/content/docs/stability.md).

## Consequences

- A new public enum needs a decision: open or closed. Opening it later is a breaking change.
- A host no longer learns from the compiler that an event is new; the changelog has to say it.
- Frequent changes of the Rune revision give frequent major versions.

## Governance

`cargo semver-checks` against the last release, before each release; see "Change the public interface" in `CONTRIBUTING.md`.
Review this record when Rune has releases of its own.
