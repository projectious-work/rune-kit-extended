# 0002. A core crate without Rune

- **Status:** Proposed
- **Date:** 2026-12-20
- **Deciders:** owner (pending)

## Context

Filters, scales, calendar rules and validation are plain computation. Rune is large and changes often.
On 2026-12-20 a first build of a small external crate against Rune `834d403` took 24.5 minutes in the
development container (8 cores, 10 GB memory, swapping). It compiled 98 crates, several of which used more
than 1 GB of memory each. Rebuilding after a change to the test file took 1.8 minutes, mostly linking.

The repository briefing asks for one primary library crate "unless an accepted ADR demonstrates a
necessary internal split", and for model types that can be tested without a GPU, window or theme. It also
rules out a separate crate for design tokens; tokens stay in the view crate.

In one crate, a model test still compiles Rune, because the crate depends on it. Making Rune optional
inside one crate would need a condition on every item that touches it.

| Option | Boundary enforced by | Tests without Rune | Cost |
|---|---|---|---|
| One crate, folders `model/` and `view/` | a script | no | lowest |
| One crate, Rune behind a feature | conditional compilation | yes, with extra flags | every item needs the right `cfg` |
| **Two crates** | the compiler | yes | two packages, one version |
| One crate per domain | the compiler | yes | at least six packages to version and document |

## Decision

`rune-kit-extended-core` holds models and algorithms and has no Rune dependency.
`rune-kit-extended` holds the views and re-exports what a host needs. Both are released together.

## Consequences

- Most tests run in seconds, which also helps agents that work in small containers.
- The core can use neither Rune's colors nor its text measurement. Scenes carry paint roles, and
  measurement is passed in as a function.
- Items that cross the boundary are public API and need care in naming.
- If the owner declines this record, the fallback is one crate with Rune behind a default feature, and the
  fitness function becomes a test run with that feature off.

## Governance

Fitness function `core-without-rune` in the fast gate.
