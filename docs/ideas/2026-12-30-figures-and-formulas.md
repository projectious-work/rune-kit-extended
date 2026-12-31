---
title: Figures after TikZ, and formulas
status: adopted
roadmap: E13
recorded: 2026-12-30
source: The owner's messages on 2026-12-30, with the manual of TikZ and PGFPlots (https://tikz.dev/) as the pattern
---

# Figures after TikZ, and formulas

## Problem or opportunity

The charts have a better layout since F-124, but to the owner their lines still look too thin and the design not yet of one piece. The
figures in the manual of TikZ show better weights of lines and labels, and kinds of diagrams that the library lacks. Formulas cannot be
shown at all.

## Proposal

1. The lines, points, labels and axes of all charts get weights that fit together, after the patterns of TikZ and PGFPlots (F-128).
2. The diagrams of the manual that are useful in applications are built, with the same layout and look: state
   machines (F-129), syntax diagrams, mind maps, entities and chains, circuits, geometry and sets, and additions to charts (F-135 to F-140).
3. Formulas in the notation of TeX are rendered, after the ways of TeX, KaTeX, MathJax and Matplotlib (F-130).
4. A free canvas has the essential abilities of Excalidraw, and the basic and some further ones of Miro (F-131).
5. The notations of the most used LaTeX packages get views: chess (F-132), chemistry (F-133) and biology (F-134).
6. The owner chose eight further ones from a list on 2026-12-30: algorithms, numbered parts, bibliography, commutative diagrams and proofs,
   timing and bit fields, quantum circuits, Feynman diagrams and chords (F-141 to F-148).

Patterns are taken over, no code and no pictures. A font for formulas ships as its original file.
