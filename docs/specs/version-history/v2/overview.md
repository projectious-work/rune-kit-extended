# version-history: overview (feature, v2)

Non-normative. Requirements (`VHI-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users look at earlier versions of a record or document, compare them with the present one and restore them (F-64). Version 2
closes a gap that the final security test for v0.2.0 found: prepared texts in a version could stop the window.

## Scope and non-goals

1. **Model** (`model.form`): `Version`, and `compare_records` for two records. Pure Rust.
2. **View** (`view.patterns`, Cargo feature `patterns`): `VersionHistory` with the list, the comparison of a text or a
   record, and the question before restoring. No new module and no new Cargo feature.

**Non-goals:** storing versions, comparing two earlier versions, restoring single lines or fields, merging, comments on
lines, the comparison of rendered Markdown or of pictures.

## Success criteria

- A user names what changed in a document of the gallery and restores the version from Monday, without a hint.
- The journeys run with the keyboard alone.
- Texts of 20,000 lines scroll without building what is out of view (VJ6).

## Assumptions and dependencies

- The host keeps the versions and can give the content of each, or say why not.
- Rune Kit's `diff` computes and draws the differences of texts; it is part of the pinned Rune revision.
- The components of `navigation-and-states@v1` show loading, empty and failed.

## Decisions and alternatives

- **Rune's comparison of texts is used**, not one of our own: it is bounded, marks words, folds and draws only what is
  in view. A second one would have to be kept in step with it. Our part are the texts, the names and the state.
- **Requests carry a `RequestId`**, as the architecture asks (`RKA-020`, `RKA-021`): identities of versions alone cannot
  tell a late answer from a new one for the same version.
- **Restored versions are new versions** in the list of the host, never a removal of the later ones.
- **Restoring is offered only while the comparison shows**, so that nobody restores what they have not seen.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Is comparison by line enough for Markdown, or is it needed by word? | Both: lines are matched, and words are marked within changed lines |
| Can the comparison of values from the conflict view be used again? | No. It shows two values to choose from, without fields that are alike or gone; the version history has a table of its own |
| May the host compare two earlier versions? | Not in v1; the texts of the history speak of the present version |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host restores without keeping the present version, though the question says that it stays | medium | The rule stands in the documentation of the event and in `VHI-042`; the gallery shows it |
| A change of Rune's comparison changes ours | medium | Rune is pinned; the journeys compare what shows |
| Comparing very large texts takes a noticeable time | low | A limit, and the comparison can run away from the thread that draws |

## Open points

None. The questions of the idea are settled above.

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing, because the component is used only where a host asks for it. It is taken back by a release without
it; no stored data depend on it.
