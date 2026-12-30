# chords: overview (feature, v1)

Non-normative. Requirements (`CRD-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can read songs with their chords, see where the fingers stand, and read tablature, as song books and the LaTeX packages
`leadsheets`, `gchords` and `guitartabs` set them (roadmap F-148).

## Scope and non-goals

Chords, fingerings, songs and tablature with their readers are in `model.chords` and use no item of Rune. The views are in
`view.chords`. Both come with the feature `chords`.

**Non-goals:** staves with notes; playing sound; the length of notes in a tablature; writing a song back as ChordPro; choosing
between several fingerings of one chord; changing a song in its sheet.

## Success criteria

- A song in ChordPro without layout directives is shown without a hint and without a change to its text.
- A tablature as it stands on web pages, in lines of plain signs, is read with its bars, chords and signs.
- An application shows a song in fewer than 10 lines of code; the example of `SongView` is the measure.

## Assumptions and dependencies

- `forms-and-validation` and `action-approval` provide `revealed` in `model.form`, which shows hidden signs by their code.
- The feature `export` is optional; with it a tablature and a song go into a table or a picture.
- The rights to a song are the concern of the application. The samples of the library are in the public domain or its own.

## Decisions and alternatives

- **ChordPro and lines of plain signs** are what players share; the commands of the LaTeX packages are not. So the look comes from
  LaTeX and the notation from the players.
- **A song is shown as far as it can be read**: a wrong chord stays over its word as it is written, and a hint names it. A song
  sheet with one mistake is still useful, unlike half an algorithm.
- **Fingerings come from a small table and movable shapes**, and each is checked by its sounding notes. A chord without one has no
  picture rather than a wrong one. A fingering that the song defines goes first.
- **Moving a song leaves its tablature**, and the sheet says so: moved frets could need fingers that nobody has.
- **The notes keep the spelling of the key**: a song in A flat has D flat, not C sharp.
- **A line breaks between words only**, and each chord goes with its syllable. So a phone shows the same as a wide window.

## Risks

| Risk | Level | Response |
|---|---|---|
| A text of a stranger is made to stop the window | medium | Limits for bytes, lines, chords, notes, strings and frets; tests with hostile and random texts |
| B means two notes in English and German songs | medium | The host says which names its text uses; nothing is guessed |
| A tablature follows no standard | high | What is no line of strings stays as a remark; a sign that is not known is named with its line |

## Open points

None.

## Release and rollback

The feature `chords` is new. Taking it back removes its modules; nothing is stored.
