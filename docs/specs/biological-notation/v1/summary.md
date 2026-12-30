# Users read sequences, membrane proteins and trees of species and families

## In short

An application can show four notations of biology that people know from papers and textbooks. The user reads them as in print,
and can also search, select, color, close and export them. The application passes a text in one of the usual file forms.

## What changes

| Topic | Before | After |
|---|---|---|
| Sequences below each other | A picture made with another program | Shaded rows with consensus, logo and a search |
| Proteins in a membrane | A drawing by hand | A chain through the membrane, and each helix from above |
| Descent of species | A tree diagram without lengths | Branches as long as the time, angular or round, to open and close |
| Families | A tree diagram without the usual signs | A pedigree with the signs of genetics |

## What it looks like

![Six globins below each other](design/alignment.png)

![The descent of the primates](design/phylogeny.png)

![Four generations of a made-up family](design/pedigree.png)

## Options with pros and cons

### Four notations in one component (recommended)

Search, selection, keys and export are the same in all four.

![Six globins below each other](design/alignment.png)

- For: A user learns them once.
- For: A further notation needs only its drawing.
- Against: An application that needs only one gets the others with it.
- Effort: medium

### Pictures made by LaTeX

The application runs LaTeX and shows its result.

- For: The packages are known and complete.
- Against: Nothing can be selected, searched or read aloud, and LaTeX has to be installed.
- Effort: low

## What you decide

| Point | What it means |
|---|---|
| Nothing is computed | The application brings a finished alignment, a finished tree and the known helices. |
| Few sequences have no logo | Proteins need at least four, because fewer say nothing by chance alone. |
| The circle takes up to 300 names | Larger trees stay angular, where only the rows in view are drawn. |
| Up to 500 persons in a family | More cannot be read in one drawing. |

## Terms and idea explained

- **Residue:** one letter of a sequence, an amino acid or a base
- **Consensus:** the letter that most sequences have at a place
- **Logo:** letters piled up at each place, the higher the more the sequences agree
- **Hydrophobic:** avoiding water; such residues hold a protein in a membrane
- **Tip:** the end of a tree of descent, mostly a species that lives today
- **Proband:** the person with whom the study of a family began

Example: at place 23 all six globins have a W. The column is dark and its W stands high in the logo, so this residue is hardly
free to change.

## Status

| Step | State | Deviation |
|---|---|---|
| Model, component and their tests | done | None |
| Four pages in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| All that a look says can also be read or heard in words. | `BIO-020`, `BIO-030` |
| Every item can be reached without a pointer. | `BIO-021` |
| A crafted file cannot stop the application. | `BIO-002`, `BIO-040` |
| No message of an error repeats health data. | `BIO-001` |

## The contract in prose

An application that wants the notations switches on the feature `biology`. It reads a text or puts the data together itself, makes
a state from it and shows the state with one component.

An alignment is broken into blocks that fit the window. What all sequences share is dark, what most share is grey. The user can
color by similarity or by the type of a residue instead. A logo above says how much each place tells.

A protein is a chain of beads that winds through the membrane. One switch shows a single helix from above, with an arrow to the
side that avoids water.

A tree of descent grows from left to right or as a circle. A press on a dot selects an ancestor, and a key closes all that
descends from it.

A pedigree has a row for each generation and the usual signs. Pedigrees and genes can tell about the health of real persons, so
the application has to make sure who sees them.
