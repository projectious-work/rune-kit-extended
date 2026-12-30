# biological-notation: acceptance journeys (feature, v1)

## J1 Read notations

1. Read FASTA, Clustal, a topology, Newick and PED; then broken, empty and too large ones: each is refused with its place and
   without its text (`BIO-001`, `BIO-002`).
2. Count residues past gaps, take the consensus and the logo of a column, search a motif across a gap (`BIO-003` to `BIO-005`).
3. Place a protein, a wheel, a tree and a family: nothing lies on anything else (`BIO-006` to `BIO-008`, `BIO-016`).

## J2 Look at an alignment

1. Open the page `alignment`, change the colors, turn the logo and the consensus off and on (`BIO-010`, `BIO-011`).
2. Search a motif and press `Enter` until the search starts over (`BIO-022`).
3. Press a residue, press it again, walk with all keys (`BIO-020`, `BIO-021`).
4. Show three sequences: the switch of the logo is disabled (`BIO-012`).

## J3 Look at a protein, a tree and a family

1. Select a residue in a helix and turn the wheel on; walk through its residues (`BIO-013`).
2. Close and open a branch, choose splits and the circle, search a species (`BIO-014`, `BIO-015`).
3. Walk from a person to a parent and to a child (`BIO-016`, `BIO-021`).

## J4 Narrow window, texts, load and files

1. Open the four pages at 360 points, light and dark (`BIO-033`).
2. Use a German kit: names and summaries are German (`BIO-030`, `BIO-031`).
3. Show 500 sequences and a tree of 10,001 nodes; show a name of 100,000 marks (`BIO-032`, `BIO-040`).
4. Export each notation (`BIO-034`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `BIO-001` to `BIO-008` | test | J1, `src/model/biology/tests.rs` |
| `BIO-010` to `BIO-016` | test | J2 and J3, `tests/biology_views.rs`, tests beside the code in `src/view/biology` |
| `BIO-020` to `BIO-024` | test | J2 and J3, `tests/biology_views.rs` |
| `BIO-030` to `BIO-033`, `BIO-040` | test | J4, `tests/biology_views.rs`, `tests/gallery_biology.rs`, `tests/mobile_gallery.rs` |
| `BIO-034` | test | J4, `tests/gallery_export.rs` |
| `BIO-010`, `BIO-013`, `BIO-014`, `BIO-016` | demonstration | The pages of the group `notation` of the gallery |
