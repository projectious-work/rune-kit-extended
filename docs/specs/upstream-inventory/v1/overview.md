# upstream-inventory: overview (feature, v1)

Non-normative. Requirements (`UPI-NNN`) are in `requirements.md`, values in `interfaces.toml`.

## Goal

Developers can look up, for each capability of the concept, what Rune provides at the pinned revision,
with a compiled and tested program as evidence, and the owner gets a discovery report that plans E0 and
E1 (roadmap item F-01).

## What this feature delivers

- `docs/upstream-inventory.md` (the architecture's `[[doc]]`): one entry per Rune capability, with item
  paths, Cargo features, source links at the pinned revision, the class R, E, N or V, gaps, upstream
  issues and roadmap items.
- `upstream/`, the evidence package: one module per entry. Its tests compile and run the named items
  headless, and reproduce each gap (`RKA-071`).
- `docs/capability-matrix.md` (`RKA-069`, `RKE-072`): every capability of the concept and every chart
  family, with classification, status and the paths of source, example and tests. At the end of F-01 no
  component exists yet, so every row is planned or unsupported; later features fill in the paths.
- `docs/discovery-report.md`: the plan for the items of E0 and E1, the answer to the architecture's risk
  on Rune's table, drafts of upstream issues, proposed changes and questions for the owner.
- Two fitness functions: `capability-matrix-paths` (from the architecture's catalog, until now skipped)
  and `upstream-inventory` (new).

## How a developer looks something up

Matrix row (capability, status) → `Rune` column → inventory entry (items, features, source, class, gap)
→ evidence module `upstream/src/<id>.rs` (a test that compiles and runs it). The check keeps the three
in step with the pinned revision.

## Design notes

- **Evidence by compilation, not by reading Rune's sources.** An item path exists at the pinned
  revision when the evidence module names it and the package compiles with warnings denied: an unknown
  path fails the build, and an imported but unused one fails it too (`UPI-014`, `UPI-015`). The checks
  never read Rune's checkout, which lies outside the repository (`UPI-039`). Methods cannot be imported,
  so a method `Type::name` counts as named when the module names `Type` and uses `name`; that is weaker
  than a full path, and review covers the rest.
- **A package of its own, outside the workspace.** The evidence needs Rune Kit features that the crate
  does not enable, such as `chart` and `timeline`. In the crate's workspace, Cargo would unify those
  features into the crate's own test builds and hide a missing feature declaration. A separate workspace
  with its own lock file and target directory (`target/upstream`) keeps the crate's builds as they are.
  The cost is one more build of Rune with more features: about one cold Rune build (2 to 6 minutes in
  the development container, by the measurements of the architecture), then seconds.
- **One module per entry.** The identity of an entry is its module name, so the check needs no mapping,
  and all evidence is one test binary, which links Rune once.
- **Gaps are reproduced, not just described.** A missing or private item is shown by a doc test
  ```` ```compile_fail,E<code> ```` with the error code, so a typo does not pass as a gap. A behavioural
  gap is a `gap_` test that asserts today's limited behaviour; when upstream fixes it, the test fails
  and the inventory is updated.
- **Hidden items** (`RKA-012`, `UPI-005`) are not checked by the fitness function, because that would
  mean reading Rune's sources. The acceptance tests check them against the pinned revision, and review
  covers later changes.
- **Machine-readable Markdown.** The documents stay Markdown for people, with tables whose header row the
  checks recognize. Several tables with the same header are allowed, for example one per area. Values
  are code spans or links whose text is a code span, so that paths are clickable and still exact.
- **Required entries** are those the architecture already relies on: the interfaces of its rendering
  trial, the reduced-motion flag, and the Rune Kit components it names. Their item names come from the
  architecture; the inventory adds everything else it finds.
- **The report is checked once, not in every run.** It records a plan at one revision; a later Rune
  upgrade should not force it to be rewritten. Its requirements are checked by the acceptance tests of
  this feature.
- **The output format and order** follow those of `cargo xtask` today (`workspace-and-checks@v1`), so
  the new functions fit in. That specification prints a catalog function as skipped while no version
  implements it (`WSC-020`); with this feature `capability-matrix-paths` is implemented and leaves the
  skip list, and the acceptance test of `workspace-and-checks` that expects three skipped functions
  then expects two.

## Out of scope

Building any component; changing the crate's features or the architecture (the report proposes such
changes); the compatibility record (F-36), the token contract (F-04) and the platform trial (F-43);
showing the matrix on the documentation site; filing upstream issues, which is an outward action for
the owner.

## Open questions for the owner

| No. | Question | Proposal in this draft |
|---|---|---|
| U1 | `RKA-002` says the repository holds one library package and allows development packages with `publish = false`. Is the evidence package in `upstream/`, a library outside the workspace, such a development package? | yes; the alternative, a workspace member, would need `workspace-and-checks@v2` (`WSC-001` allows only `xtask`) and would leak Rune Kit features into the crate's test builds |
| U2 | Who files upstream issues (`RKA-013`), and may agents file them after approval? | the owner files them; the inventory says `not filed` and the report holds a draft per gap |
| U3 | `upstream-inventory` runs in every `cargo xtask check` and adds one Rune build to `target/upstream` (several GB of disk). Run it in every check, or only with `cargo xtask fitness upstream-inventory`? | in every check, as the architecture's gate implies |
| U4 | When this feature lands, `capability-matrix-paths` is no longer skipped, and the acceptance test of `workspace-and-checks@v1` that expects three skipped functions changes to two. Is that change, under `WSC-020`, enough, or do you want `workspace-and-checks@v2`? | enough |
| U5 | Should the inventory cover all component families of the repository briefing's gap matrix (about 30), or only what the concept's capabilities need plus the required entries? | what the concept needs, plus the required entries; further families as ideas |
| U6 | Should the documentation site show the matrix and the inventory now? | later, with the first available capability |
