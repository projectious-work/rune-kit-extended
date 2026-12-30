# syntax-diagrams: overview (feature, v1)

Non-normative. Requirements (`SYD-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read the rules of a language or format as diagrams, and write them as text (F-135). The pattern for the look is the
tutorial on syntax diagrams in the manual of PGF/TikZ 3.1.10; neither code nor pictures come from there.

## Scope and non-goals

1. **Rules** (`model.drawing`): `Syntax`, `SyntaxRule`, `Grammar`, the reader and the writer of EBNF. Pure Rust.
2. **Drawing** (`model.drawing`): `SyntaxDiagram`, a `Picture` for the view that all drawings share.

**Non-goals:** checking a text against the rules, making a parser from them, changing rules by dragging boxes,
regular expressions as input.

## Success criteria

- A user says of the number in the gallery which parts can be left out, without a hint.
- Rules copied from a standard or from a manual are read without changes.

## Assumptions and dependencies

- The view, the pen and the export are those of the drawings (F-129).

## Decisions and alternatives

- **One reader for all forms:** people copy rules from many places and do not know the name of the form. The signs tell
  them apart; only brackets need a rule of their own, which the documentation of `Grammar::parse` states.
- **Around above, back below:** the example in the TikZ manual draws one of its ways around below. A fixed side is
  learned once and holds everywhere.
- **T junctions with arrows** as in TikZ, not the switches of railway diagrams: they need less width.
- **Rows instead of a smaller scale** on narrow windows, because letters must stay readable.

## Risks

| Risk | Level | Response |
|---|---|---|
| A rule with very many ways becomes high | medium | The drawing can be moved and zoomed; the page of the gallery shows how to split a rule |
| A bracket is taken for a range of letters, or the other way around | low | Names of rules win; quotes make it certain |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `drawings`, which is off by default. It is taken back by a release without it;
no stored data depend on it.
