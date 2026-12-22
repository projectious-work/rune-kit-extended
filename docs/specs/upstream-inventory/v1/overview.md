# upstream-inventory: overview (feature, v1)

Non-normative. Requirements (`UPI-NNN`) are in `requirements.md`, values in `interfaces.toml`.

## Goal

Developers can look up what Rune provides at the pinned revision for phases E0 and E1, with compiled
tests as evidence, and see the status of every capability of the concept (roadmap item F-01).

## What this feature delivers

- `docs/upstream-inventory.md`: one entry per Rune part, with items, features, class and gaps, and draft
  issue texts for the gaps.
- `upstream/`: one tested module per entry. Rune changes fast; after an upgrade, a removed item stops the
  build and shows where.
- `docs/capability-matrix.md`: one row per capability requirement of the concept, checked by the fitness
  function `capability-matrix-paths`.
- A development note with the conclusions for E0 and E1.

## Design notes

- **It grows by phase.** At the start of each later phase, the entries for that phase are added. Extra
  entries need no new version of this specification.
- **Evidence is not in the fast gate.** It adds a full Rune build, so it runs at the start of a phase and
  after an upgrade.
- **Own workspace.** Otherwise Cargo would add its Rune features to the crate's test builds and hide a
  missing feature.
- **3D and video.** `effect_slot` and `video_player` are here early because later scenes and media depend
  on them. The container has no GPU, so they are expected to be class V.

## Out of scope

Building components, the compatibility record (F-36), the token contract (F-04), the platform trial
(F-43), and showing the matrix on the documentation site.

## Answered questions

| Question | Answer (2026-12-22) |
|---|---|
| Which Rune parts? | Only those that E0 and E1 use, plus the effect slot and video |
| Is `upstream/` a development package in the sense of `RKA-002`? | Yes, in a workspace of its own |
| Who files upstream issues? | Only the owner; the inventory holds the drafts |
| Does the evidence run in every check? | No; at each phase start and Rune upgrade |
| Is there a separate discovery report? | No; the development note holds the conclusions |
| Does the documentation site show the matrix? | Later, with the first available capability |
