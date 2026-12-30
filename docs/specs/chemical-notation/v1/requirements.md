# chemical-notation: requirements (feature, v1)

Normative, *EARS* style. The IDs are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Formulas and reactions

- **CHN-001** `Equation::parse` SHALL read what `notation.mhchem` lists, with or without `\ce{}` around it, and `text`
  SHALL give it in one line with the raised and lowered signs of Unicode where they exist.
- **CHN-002** Each arrow of `ArrowKind` SHALL have a form of its own. What the source puts in brackets behind it SHALL
  stand above and below it, and the arrow SHALL be long enough for it.
- **CHN-003** If a text cannot be read, then the reader SHALL refuse it with a `ChemistryError` that names the kind of the
  fault and its place, and SHALL NOT repeat the text.
- **CHN-004** `sketch_within` SHALL begin a new line before an arrow or a plus sign where the formula is wider than the
  given width.

## Structures

- **CHN-010** `Structure::from_smiles` SHALL read what `notation.smiles` lists. `formula` SHALL give the molecular
  formula in Hill's order with the hydrogen that the text implies, and `None` where atoms are unknown.
- **CHN-011** The layout SHALL give single rings the form of regular polygons, chains angles of 120 degrees, and bonds one
  length, except in bridged frames. Two atoms SHALL NOT stand on the same place.
- **CHN-012** The drawing SHALL show the arrangement around each stereocenter of the text with wedges and hatched wedges.
- **CHN-013** The drawing SHALL show the sides of each double bond that the text gives.
- **CHN-014** Where the drawing does not show an arrangement that the text gives, such as at a double bond in a large ring,
  `unshown` SHALL count the place.
- **CHN-015** `Structure::from_chemfig` SHALL read what `notation.chemfig` lists and SHALL put each atom where the text
  says.

## Drawing

- **CHN-020** Carbon atoms SHALL be corners without letters unless `StructureLook` asks for them, and a carbon atom
  between two double bonds SHALL have its letter. Aromatic rings SHALL be drawn with double bonds or a circle.
- **CHN-021** Letters SHALL have the color of their element only if the look is `colored`.
- **CHN-022** All lengths SHALL grow with the size of the letters.
- **CHN-030** `Scheme` SHALL put a plus sign between two substances without an arrow between them, all axes of a line on one
  height, and the names on one line below them.

## Limits

- **CHN-040** A text or a structure beyond `limits` SHALL be refused with `TooLarge`.
- **CHN-041** No text SHALL make a reader or a drawing fail in another way than with a `ChemistryError`.

## Components

- **CHN-050** Each drawing SHALL be one picture for assistive technology, with its title and its plain text as its name.
- **CHN-051** Where the drawing has a text, a button SHALL copy it. Where carbon atoms are corners, a button SHALL write all of
  them. Each action SHALL be reported as one `ChemistryEvent`.
- **CHN-052** Where the place is too narrow, formulas and schemes SHALL go on in the next line; what is still too wide SHALL
  get smaller down to `least_share`, structures to `least_share_structure`; the rest SHALL scroll sideways, with the
  keyboard too.
- **CHN-053** If `unshown` is not zero, then `ChemistryView` SHALL say so in words below the drawing.
- **CHN-054** All texts SHALL come from `ChemistryMessages`, in English and German.
- **CHN-055** With the feature `export`, the data of a structure SHALL be its atoms and bonds, those of a formula its plain text.
- **CHN-056** The color of each element SHALL have at least `tokens.contrast` to 1 on the page and on a card.

## Quality

- **Functional suitability (correctness):** 0 of the compared molecules show another arrangement in space than an
  independent program (`CHN-012`, `CHN-013`).
- **Performance efficiency (time behavior):** a structure with 300 atoms is read and arranged in less than 0.5 s in a build
  with optimization (`CHN-040`).
- **Security (resistance):** 0 of 20,000 random texts stop the program (`CHN-041`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the host gives a text, possibly from others. *Denial of
service:* the length, the number of atoms and rings and the depth are limited before the layout begins (`CHN-040`).
*Information disclosure:* errors name a place, not the text (`CHN-003`). *Spoofing*, *tampering*, *repudiation* and
*elevation of privilege* do not apply: the text is drawn and never run.

**Data and class:** the text of the host in memory only. **Retention and deletion:** nothing is stored. **Secrets,
authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
