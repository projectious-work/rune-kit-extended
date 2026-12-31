# chemical-notation: overview (feature, v1)

Non-normative. Requirements are in `requirements.md`; names in `interfaces.toml`.

## Goal

Applications show formulas, reactions and molecules as textbooks print them, from the notations that people already
have: LaTeX and SMILES (F-133).

## Scope and non-goals

`Equation`, `Structure` and `Scheme` in `model.chemistry`; `ChemicalNotation` and `ChemistryView` in `view.chemistry`;
`ChemistryTokens` and `ChemistryMessages`. Feature `chemistry`; no new dependency.

**Non-goals:** drawing molecules by hand, three-dimensional models, search and properties of substances, checking
whether a reaction is balanced, curved arrows of electrons, polymers in brackets, Lewis pairs, mechanisms over several
rows with branches, the reading of MOL and InChI files, macros of LaTeX. A formula inside a mathematical expression
belongs to the mathematical typesetting.

## Success criteria

- The arrangement in space of 1,700 molecules agrees with an independent chemistry program, or the view says that a
  place is not shown.
- The usual examples of the manuals of mhchem and chemfig look as LaTeX sets them.

## Assumptions and dependencies

- The notations of mhchem 4, chemfig 1.6 and OpenSMILES 1.0 stay as they are.

## Decisions and alternatives

- **Own readers instead of a dependency.** The library keeps its short list of dependencies. The own code is about 5,000
  lines without unsafe code. It takes over the notations of the LaTeX packages, not their code or pictures.
- **The font of the interface instead of a mathematical one.** Formulas in a table or a sentence then have the same
  letters as the words around them, and no font has to be shipped.
- **The model gives a finished drawing** of lines, areas and words, with a function of the host that measures text. It
  needs no window, and a host can draw it elsewhere.
- **Regular polygons and angles of 120 degrees** for the layout, as in textbooks; bridged frames are settled by
  forces from several starts, and the best one is taken.
- **Colors of the elements in `ChemistryView`, one color in `ChemicalNotation`**, because the latter stands in text.
  Meaning never depends on them: the letters say it.

## Risks

| Risk | Level | Response |
|---|---|---|
| A wrong wedge shows the mirror image of a medicine | high | compared with an independent program; what cannot be shown is said (`CHN-014`, `CHN-053`) |
| Text of others is made to stop the program | medium | limits before each expensive step, and a test with random text (`CHN-040`, `CHN-041`) |
| Cages and large bridged molecules look crowded | medium | bonds may cross there; the host can give the places with chemfig |

## Open points

None.

## Release and rollback

Additive, behind the feature `chemistry`. It is taken back by a release without the feature.
