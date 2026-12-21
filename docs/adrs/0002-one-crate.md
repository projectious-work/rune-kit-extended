# 0002. One crate with a model layer that does not use Rune

- **Status:** Accepted
- **Date:** 2026-12-20
- **Deciders:** owner, in the working session of 2026-12-20

## Context

Filters, scales, calendar rules and validation are plain computation. Rune is large and changes often.
The repository briefing asks for one primary library crate "unless an accepted ADR demonstrates a
necessary internal split", and for model types that can be tested without a GPU, window or theme.

A first trial build against Rune `834d403` took 24.5 minutes, which seemed to justify a separate core
crate. A second measurement on 2026-12-20 showed that this came from the trial's settings: with the
settings of ADR-0007, a cold build took 2 minutes 26 seconds and a rebuild after a test change about
2 seconds. A model test in one crate still compiles Rune once per revision, but only once.

| Option | Boundary enforced by | Model tests need Rune compiled | Cost |
|---|---|---|---|
| **One crate, layers `model` and `view`** | a check in the fast gate | once per revision | lowest |
| One crate, Rune behind a feature | conditional compilation | no | every item needs the right `cfg` |
| Two crates | the compiler | no | two packages, one version, items across the boundary are public |
| One crate per domain | the compiler | no | at least six packages to version and document |

## Decision

Keep one package, `rune-kit-extended`. Models and algorithms live in `src/model/` and use no Rune item;
components live in `src/view/`. The story catalogue is the module `view.stories` behind the feature
`stories`, and the gallery is an example. Tokens stay in the view layer.

## Consequences

- A host and a theme name one dependency and one version.
- The compiler does not stop a model module from using Rune; the fitness function does, so it must run
  in every fast gate.
- The model layer can use neither Rune's colors nor its text measurement. Scenes carry paint roles, and
  measurement is passed in as a function.
- Because the model layer already avoids Rune, it can later move to its own crate without a rewrite.
  Revisit this record if the model is needed without Rune, for example by another toolkit or a server,
  or if builds exceed the budget of `RKA-080`.

## Governance

Fitness functions `model-without-rune` and `module-dependencies` in the fast gate; the build budget of
`RKA-080`.
