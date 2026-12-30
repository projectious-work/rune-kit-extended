# biological-notation: requirements (feature, v1)

Normative, *EARS* style. IDs `BIO-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them. **A notation** is one of alignment, membrane protein, phylogeny and pedigree. **An item** is what can be
selected in it: a residue, a node or a person.

## Data

- **BIO-001** Each reader of `readers` SHALL take text of its form and SHALL refuse other text with a `NotationError` that names
  the place. No error SHALL hold text of the input.
- **BIO-002** A value above a limit of `limits` SHALL be refused before memory or time grows with it. No step SHALL be recursive
  over the input.
- **BIO-003** An alignment SHALL refuse sequences of different length and letters that its molecule does not have. The numbers of
  residues SHALL count from the start of each sequence and leave out gaps.
- **BIO-004** The logo of a column SHALL have the height of its information in bits, less the error of a small sample, and lower
  by the share of gaps. Letters SHALL take of it by how often they occur, the most frequent on top.
- **BIO-005** The search in an alignment SHALL find a motif across gaps, whatever the case of letters; `X` in a protein and the
  letters of IUPAC in a gene SHALL stand for each residue that they name.
- **BIO-006** Crossings of a membrane SHALL be from 3 to 60 residues long and SHALL NOT overlap. The sides SHALL change with each.
- **BIO-007** A phylogeny SHALL keep names, lengths and supports of its nodes, and SHALL write them as Newick again.
- **BIO-008** A pedigree SHALL refuse a person twice, an unknown person, a child of two couples and a person who descends from
  themselves.

## Display

- **BIO-010** An alignment SHALL be cut into blocks as wide as the room, with a multiple of ten columns, or of five below twenty.
  Each block SHALL have a ruler, the names, the number of the last residue, and as chosen the logo and the consensus.
- **BIO-011** The residues SHALL be colored as `shading` says. Letters SHALL stay readable on every color, and what a color means
  SHALL also be told by the letters, by the consensus or by a legend.
- **BIO-012** While the sequences are too few for any information, the switch of the logo SHALL be off and disabled.
- **BIO-013** A membrane protein SHALL show each residue as a bead with its letter, the membrane with both sides named, and the
  ends of the chain. With the switch, it SHALL show the helix of the selected residue from above, residue by residue at 100
  degrees, with an arrow to the side that avoids water while the sides differ enough.
- **BIO-014** A phylogeny SHALL show a dot for each ancestor, the support beside it where there is room, and a bar with a length
  if the branches have lengths. A user SHALL be able to choose between lengths and splits, and between angular and round up to
  `round_tips` tips.
- **BIO-015** Closing an ancestor SHALL put a triangle, the first names and the number of tips in its place. Selecting something
  inside SHALL open it again; closing SHALL move a selection inside to the ancestor.
- **BIO-016** A pedigree SHALL use the signs of `signs`, a row and a Roman number for each generation, and a legend of the signs
  that occur. Lines of different couples SHALL NOT lie on each other, and no line SHALL pass through a person whom it does not
  join: the line between partners who do not stand side by side goes over those between them, and the line to a child in a later
  generation goes past the generations between.

## Use

- **BIO-020** A press on an item SHALL select it, a press on the selected one SHALL select none, and the keys SHALL go on from
  there. What is selected SHALL be said in words below the drawing.
- **BIO-021** The keys of `keys` SHALL reach every item and bring it into view.
- **BIO-022** Alignments and phylogenies SHALL have a search that marks what it finds and says how many. `Enter` SHALL lead to the
  next, `Shift+Enter` to the one before, and after the last to the first.
- **BIO-023** Each change by the user SHALL be reported to the host as a `NotationEvent`.
- **BIO-024** While the data is not ready, the view SHALL show the panel of `navigation-and-states` for that state instead.

## Access, size and files

- **BIO-030** The drawing SHALL be a list box with a name and a summary; each item, and each line of a sequence, SHALL be an option
  whose name says all that its look says.
- **BIO-031** Every text SHALL come from `BiologyMessages`, in English and German, or from the data.
- **BIO-032** Alignments and angular phylogenies SHALL build only the rows in view.
- **BIO-033** At 360 points nothing of the frame SHALL be cut off, and every control SHALL be as high as the target of the design
  layer.
- **BIO-034** With the feature `export`, each state SHALL be `Exportable` with the rows of `export`.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: capacity | 500 sequences of 300 columns are drawn with fewer than 80 rows built | `BIO-032` |
| Performance efficiency: capacity | a tree of 10,001 nodes, each on the last, is drawn and used | `BIO-002`, `BIO-032` |
| Interaction capability: operability | 100 % of the actions work without a pointer | `BIO-021`, `BIO-022` |

## Security and data

- **BIO-040** A name SHALL be cut after `name_letters` letters, and what is said to assistive technology SHALL be cut by the limit
  that all views share.

**External surfaces and trust boundaries (*STRIDE*):** every text of a notation is untrusted input.

| Threat | Control |
|---|---|
| *Spoofing* | Names are plain text at the place of their item |
| *Tampering* | Not the task of a view |
| *Repudiation* | Not the task of a view |
| *Information disclosure* | No error and no log holds text of the input (`BIO-001`) |
| *Denial of service*: huge or deep input | `BIO-002`, `BIO-032`, `BIO-040` |
| *Elevation of privilege* | Nothing in a notation is run |

**Data and class:** a pedigree with names is health data of persons (*GDPR* article 9), genes of a person too; class set by the
host, which SHALL show them only to those who may see them. **Retention and deletion:** data goes with the state. **Secrets,
authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
