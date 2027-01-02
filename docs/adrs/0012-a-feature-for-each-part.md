# 0012. Each part is a Cargo feature, and areas are bundles

- **Status:** Proposed
- **Date:** 2027-01-02
- **Deciders:** owner; asked for on 2027-01-02

## Context

The library grew to 34 areas. A host that showed one board compiled all forms and inputs, and one that showed a circuit compiled all
drawings, the graph editor and Mermaid. The owner wants everything to be selectable when an application is compiled.

| Option | One part alone | Hosts of today | Cost |
|---|---|---|---|
| Keep one feature per area | no | unchanged | none |
| **A feature per part, areas as bundles** | yes | unchanged | about 140 names to keep stable, more combinations to check |
| A feature per part, without areas | yes | must change their lists | the same |
| A crate per part | yes | must change paths | releases of many packages; ADR-0002 decided against it |

## Decision

Each component, kind of chart and kind of drawing gets a feature. The features of the areas stay and turn on all their parts. What the
parts of an area share belongs to a feature that ends in `-base` and that hosts do not name. `full` turns on everything.

Warnings about unused code count only with `full`, because shared code is partly unused when one of its users is missing.

## Consequences

- A host compiles only what it shows, and gets only the packages for it.
- The public interface of each area is the same as before.
- A new part needs a name, a line in its area and a line in the documentation.
- Names of parts are part of the stable interface from the release that brings them; names that end in `-base` are not.
- The check of all combinations takes longer. It compiles each feature alone and together with the features that stand across all parts,
  not every pair.

## Governance

Fitness functions `feature-matrix`, `build-settings` and `module-layout`; `RKA-007`, `RKA-008`, `RKA-103`, `RKA-104`.
