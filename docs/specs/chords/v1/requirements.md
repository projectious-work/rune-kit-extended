# chords: requirements (feature, v1)

Normative, *EARS* style. IDs `CRD-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails
for them. **A stop** is what happens on one string: muted, open, or pressed at a fret. **A beat** is what is played at one time.

## Chords

- **CRD-001** A chord SHALL be read from its root, its quality with added, raised, lowered and left out steps, and a bass note. It SHALL
  hold the notes that this name means. What is no chord SHALL be refused.
- **CRD-002** A chord SHALL be written in one way, whichever of the usual ways it was read from. Reading what was written SHALL give the
  same chord.
- **CRD-003** The host SHALL choose between English and German names of the notes, for reading and for writing separately.
- **CRD-004** Moving a chord SHALL move root and bass by the same number of half steps and keep its quality.

## Fingerings

- **CRD-010** A fingering SHALL be made from stops or from the usual short text. A finger that presses several strings at one fret SHALL be a
  barre.
- **CRD-011** `Fingering::known` SHALL only give a fingering whose sounding notes all belong to the chord or are its bass. No note of the
  chord SHALL be missing but the fifth. Where the library knows none, it SHALL give none.
- **CRD-012** A tuning SHALL name its strings from the lowest, each with its octave.

## Tablature

- **CRD-020** The reader SHALL take lines of strings as they stand in plain text, with or without the names of the strings, in one or
  several systems, and the chords and words above them. Lines that are neither SHALL be kept as remarks, but
  for a line of hyphens alone, which only parts two pieces of text.
- **CRD-021** The signs of `tab_notation` SHALL be read as ways of playing the note that they belong to.
- **CRD-022** Colons beside bar lines SHALL mark a part that is played again.
- **CRD-023** Two digits beside each other SHALL be one fret. Notes that begin at the same place SHALL belong to one beat.
- **CRD-024** Lines with an unknown sign, with another number of strings or without a note SHALL give an error; it SHALL name the line,
  where there is one.
- **CRD-025** Bars SHALL go on in the next line where the room ends. No line SHALL be wider than its room, and no bar SHALL be left out;
  a bar that alone is wider than the room SHALL go on between two beats.
  Words over a beat that are wider than a line SHALL end early for the eye, and be said as a whole.

## Songs

- **CRD-030** A song SHALL be read from ChordPro with the directives of `song.directives`: its details, its sections, and in each line the
  chords with the words over which they stand. `transpose` SHALL move the chords that follow, and the key if no chord stands before it.
- **CRD-031** Moving a song SHALL move all its chords and its key, spelled as the new key asks. Its tablature SHALL stay, and the view
  SHALL say so.
- **CRD-032** What a song has that is not understood SHALL be named by a hint with its line, and SHALL still be shown where it has words.
- **CRD-033** What exceeds a limit of `limits` SHALL be refused. No text within the limits SHALL hold the window for longer than the
  measure under "Quality".
- **CRD-034** Every text SHALL be answered with a song, a tablature or an error.

## Display

- **CRD-040** A fingering SHALL show strings, frets, fingers, barres, open and muted strings. Where it does not begin at the first
  fret, the number of its first fret SHALL stand beside it. For the left hand the picture SHALL be mirrored, its numbers and letters
  not.
- **CRD-041** A tablature SHALL show a line for each string, interrupted where a fret stands, and the signs of the ways of playing.
  The host SHALL be able to mark one beat. The mark SHALL be a ground behind the beat, and a voice SHALL say it.
- **CRD-042** A song SHALL show title, details, fingerings, sections and credits. Each chord SHALL stand over the syllable where it begins,
  also where a line goes on below. A chorus SHALL be set in with a line at its left. Chords SHALL differ from words by weight and place,
  not by colour alone.
- **CRD-043** The user SHALL be able to move the chords by half steps up to `steps`, and to hide the fingerings, by pointer, touch and
  keyboard. The view SHALL say the new place and report it to the host.
- **CRD-044** With the feature `export`, a tablature SHALL give a table with a row for each note and a song one with a row for each line,
  in the key that is shown, and both a picture.
- **CRD-045** At a width of 360 points nothing SHALL be wider than the window, except text that is kept as it is written; that SHALL
  scroll by itself.

## Access and texts

- **CRD-051** A fingering SHALL be a picture whose name holds the chord, the barres and every string with its stop and finger.
- **CRD-052** A tablature SHALL be a list of bars. The name of a bar SHALL hold its number, its repeats, and for each beat its notes, how
  they are played and whether it is marked.
- **CRD-053** The lines of a section SHALL be a list. The name of a line SHALL hold its words, and each chord in words before those over
  which it stands.
- **CRD-054** Every word and message of the library SHALL come from `ChordMessages`, in English and German. Characters of `unseen` in
  `action-approval@v2` in the author's texts SHALL be shown by their code as `ACA-022` says.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: time behaviour | hostile texts at the limit are laid out in under 4 seconds each, in a build without optimization | `CRD-033` |
| Functional suitability: correctness | 100 % of the fingerings of the library sound only notes of their chord | `CRD-011` |
| Interaction capability: inclusivity | 100 % of fingerings, bars and lines have a name that a voice can read | `CRD-051` to `CRD-053` |

## Security and data

- **CRD-050** The debug output of a song and a tablature SHALL hold no text of them.

**External surfaces and trust boundaries (*STRIDE*):** the texts of songs, tablature, chords, fingerings and tunings are untrusted
input.

| Threat | Control |
|---|---|
| *Spoofing*: a text pretends to be a message of the application | Every text stands in the song only; messages come from the kit (`CRD-054`) |
| *Tampering*: hidden signs turn the order of the letters | `CRD-054` |
| *Repudiation* | Not the task of a view |
| *Information disclosure* | `CRD-050`; the library writes no log |
| *Denial of service*: huge or deeply nested input | `CRD-033`, `CRD-034` |
| *Elevation of privilege* | The reader runs nothing and loads no file; a directive that names a picture is passed over |

**Data and class:** songs, in memory only; class set by the host. **Retention and deletion:** with the state of the host.
**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
