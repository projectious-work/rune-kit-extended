# biological-notation: overview (feature, v1)

Non-normative. Requirements (`BIO-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users see sequences beside each other, proteins in a membrane, and trees of species and of families, and work with them
(roadmap F-134).

## Scope and non-goals

The data and the places of all parts are in `model.biology`, which uses no item of Rune. The view is in `view.biology`. Both
come with the feature `biology`.

| Notation | Pattern in LaTeX | Reads |
|---|---|---|
| Alignment with shading, consensus and logo | texshade | FASTA, Clustal |
| Protein in a membrane, and a helix from above | textopo | letters and a topology as TMHMM writes it |
| Tree of descent, angular or round | forest, TikZ | Newick |
| Pedigree of a family | pst-pdgr, TikZ | PED |

Only the look and the usual signs were taken as a pattern; no code and no picture of a package is in the library.

**Non-goals:** computing an alignment, a tree or the helices of a protein; editing; three-dimensional structures; plasmid maps;
reading files or databases.

## Success criteria

- An application shows a notation with one state and one builder; the gallery's `biology.rs` is the measure.
- The owner finds the residue 216 of the gallery's protein and the ancestor of two species without help.

## Assumptions and dependencies

- `narrow-layouts` provides the line of tools, `navigation-and-states` the panel for data that is not there.
- `chart-export` writes the files; the rows of each notation come from its state.

## Decisions and alternatives

- **One view for four notations**: `NotationView` over a sealed trait. Search, selection, keys, tools and messages are the same,
  so a user learns them once. Four components would each repeat them.
- **Lines for what is long, one drawing for what is not**: alignments and angular trees draw only the rows in view. A protein, a
  family and a circle are one drawing that scrolls.
- **Letters of a logo as areas**: a font cannot be stretched to a height without a picture of each letter, which a file with
  lines (SVG, PDF) would not hold. Each letter is drawn from strokes.
- **Names beside the circle, not turned**: turned names are hard to read, and lines lead to the names at both sides.
- **Shading in grey, classes in color**: agreement is an order, and grey has one. Classes have no order.
- **A search of residues skips gaps**, because a motif belongs to the sequence and not to its place in the alignment.

## Risks

| Risk | Level | Response |
|---|---|---|
| Health data of real persons in a pedigree | medium | The library cannot know them; the security section names the host's duty |
| A crafted tree is as deep as it is long | medium | No step is recursive, and a row draws a limited number of lines |
| A family whose lines cross | low | Rows are arranged by relatives; lines of different couples lie at different heights |

## Open points

None.

## Release and rollback

The feature `biology` is new. Taking it back removes its modules; nothing is stored.
