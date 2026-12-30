# bibliography: overview (feature, v1)

Non-normative. Requirements (`BIB-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read a text with citations, reach each work with one press and come back (F-143). The model for look and rules is
BibLaTeX with its styles `numeric`, `authoryear` and `alphabetic`; no code of it is used.

## Scope and non-goals

1. **Model** (`model.bibliography`): a reader and a writer for *BibTeX*, the citations of a text, three styles, the list.
2. **View** (`view.bibliography`): `CitedView`, a document with its list and the jumps between them, and `FaultList`.

**Non-goals:** styles of single journals, files in *CSL*, *RIS* or *EndNote*, search in catalogs of libraries, editing works.

## Success criteria

- A user of the gallery reaches the work of a citation and comes back to the same place (BJ1).
- A file with two mistakes still gives its other works (BJ4).

## Assumptions and dependencies

- `view.document` draws the text and `rune-kit` scrolls to a marked place in it.
- F-143 needs no change of the token contract.

## Decisions and alternatives

- **A reader of our own** instead of the crate `hayagriva`: without its feature `archive` that crate has no citation styles and
  no languages, and the styles in `archive` have a license that this project does not allow. What is left would be a reader of
  *BibTeX* with many further crates. A reader of our own needs no new crate, names the line of each mistake and has limits.
- **Labels are Markdown** with links of the form `#cite-…`, so that `Cited` serves other views and exports too.
- **Two notations**, that of Pandoc and that of LaTeX, because texts of both kinds are common.
- **An unknown bare `@name` stays**, because it means a person in many texts.

## Risks

| Risk | Level | Response |
|---|---|---|
| A file of a stranger exhausts time or memory | medium | Limits, and a reader that passes each sign once (`BIB-040`) |
| A title with signs of Markdown changes the document | medium | All such signs are written so that they mean nothing (`BIB-023`) |
| A user expects the style of a journal | low | The host can set each field of a style; *CSL* can follow in a later version |

## Open points

None.

## Release and rollback

Everything is additive and stands behind the feature `bibliography`, which is off by default. It is taken back by a release
without it; no stored data depend on it.
