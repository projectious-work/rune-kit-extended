# notation-source: overview (feature, v1)

Non-normative. Requirements (`NTS-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users write a notation beside its drawing without knowing it by heart (F-151). The editor of `edit-beside@v1` needs three things
from each notation: what can stand at the caret, how it is written, and what is wrong in words.

## Scope and non-goals

1. **Aid for notations that the library already reads:** WaveJSON, bit fields, FASTA, Newick, BibTeX, mhchem, SMILES, chemfig, PGN,
   FEN, ChordPro, tablature, names of chords, LaTeX formulas, algorithms, Markdown with references, JSON and Mermaid.
2. **Texts for what had none:** a family, a protein with its crossings, a reaction scheme, and a chess position with marks.
3. **The gallery:** each example of the 15 pages has its text beside or below it.

**Non-goals:** colors for the words of a text; the formula input, the Markdown editor and the block editor, which are editors already.

## Success criteria

- Every example on these pages can be changed, and its first text comes back with one press.
- No text of a user stops the program or freezes the page.

## Assumptions and dependencies

- The editor, its keys and its limits come from `edit-beside@v1`. The readers come from the specification of each notation.

## Decisions and alternatives

- **Known notations stay as they are.** Where WaveJSON and bit fields lack something that the library draws, a further name is read.
  Other programs ignore such names.
- **Suggestions come from the text before the caret.** What stands behind it may be wrong while someone types.
- **Chess offers only moves that the rules allow.** The reader plays the game up to the caret.
- **English texts are the keys.** A notation says `a fraction`; the messages give the German words. An application can change each
  one. The alternative, a field for each of over 500 texts, would make every further suggestion a breaking change.
- **A mistake can leave the text drawn.** A document with a reference that leads nowhere is shown all the same.

## Risks

| Risk | Level | Response |
|---|---|---|
| A suggestion leads to a text with a mistake | medium | A test takes each suggestion at every place of a sample of each notation |
| A large text makes typing slow | low | No suggestions above the limit of `edit-beside@v1` |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Long names in suggestions are cut in all editors at once, when the function for it is on the main branch | Maintainer | Before v1.0 |

## Release and rollback

Additive. It is taken back by a release without the new functions.
