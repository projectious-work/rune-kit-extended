# chords: acceptance journeys (feature, v1)

## J1 Read chords and fingerings

1. Read chords in the usual ways of writing, compare their notes, write and read them again, also with German names (`CRD-001` to
   `CRD-003`). Move them (`CRD-004`).
2. Read fingerings and find their barres (`CRD-010`). Let every fingering of the library sound and compare it with its chord
   (`CRD-011`, `CRD-012`).

## J2 Read tablature and songs

1. Read systems of strings with chords above, signs, repeats and frets of two digits (`CRD-020` to `CRD-023`), then wrong ones
   (`CRD-024`). Lay them out in many widths (`CRD-025`).
2. Read a song with details, verse, chorus, tablature and chord grid, move it, and forget some ends (`CRD-030` to `CRD-032`).
3. Exceed each limit by one, and read 4,000 random texts (`CRD-033`, `CRD-034`).

## J3 Look at them

1. Draw fingerings, a tablature and a song: light, dark with German words, and 360 points wide (`CRD-040` to `CRD-042`, `CRD-045`).
2. Move the song with its buttons, further than they go, and hide its fingerings (`CRD-043`).
3. Read the names of all elements (`CRD-051` to `CRD-054`).
4. Draw hostile texts at the limit (`CRD-033`).

## J4 Use the page of the gallery

1. On the page `chords`, move the song, choose the ukulele and German names (`CRD-003`, `CRD-043`).
2. Step through the beats of the tablature (`CRD-041`).
3. Write an own song with a directive that nobody knows: the hint names it (`CRD-032`).
4. Export song and tablature as a table and as a picture (`CRD-044`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CRD-001` to `CRD-004`, `CRD-010` to `CRD-012` | test | J1, `src/model/chords/tests.rs` |
| `CRD-020` to `CRD-025`, `CRD-030` to `CRD-034`, `CRD-050` | test | J2, `src/model/chords/tests.rs`; `CRD-033` also J3, `tests/chords.rs` |
| `CRD-040` to `CRD-045` | test | J3 and J4, `tests/chords.rs`, `tests/gallery_chords.rs`, `tests/gallery_export.rs` |
| `CRD-051` to `CRD-054` | test | J3, `tests/chords.rs`, `tests/german_texts.rs` |
| `CRD-040` to `CRD-042` | demonstration | The page `chords` of the gallery |
