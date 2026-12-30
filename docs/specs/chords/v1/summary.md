# Users read songs, fingerings and tablature as in a song book

## In short

An application can show a song with the chords over its words, pictures of how the fingers stand, and tablature. Authors use the
notations that players already share. The user moves a song to a key that suits the voice, with one press for each half step.

## What changes

| Topic | Before | After |
|---|---|---|
| Showing a song with chords | Plain text whose chords slip away from their words | One ready component |
| Another key | Write every chord anew | One press for each half step |
| A phone | Long lines are cut or broken anywhere | Each chord stays over its syllable |
| Screen readers | Rows of signs | Chords, strings and frets in words |

## What it looks like

![A song with its chords](design/song-light.png)

![A tablature with a marked beat](design/tab-dark.png)

![The song on a phone](design/song-narrow.png)

## Options with pros and cons

### The notations of the players (recommended)

The library reads ChordPro for songs and the usual lines of plain signs for tablature.

- For: Most songs and tablature that people share are written so.
- For: The text is easy to read and to write by hand.
- Against: Texts for LaTeX packages have to be rewritten first.
- Effort: medium

### The commands of the LaTeX packages

The library reads the commands of `leadsheets`, `gchords` and `guitartabs`.

- For: A LaTeX document can be used as it is.
- Against: Each package has its own commands, and few players know them.
- Effort: large

## What you decide

| Point | What it means |
|---|---|
| No staves with notes | Engraving music is a large task of its own and was not chosen. |
| Limits | 600 lines and 32 KiB of text for one song. A longer one is refused with a message. |
| One fingering for each chord | A song can define its own. Choosing between several can follow later. |

## Status

| Step | State | Deviation |
|---|---|---|
| Readers, components and their tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A fingering of the library sounds only notes of its chord. | `CRD-011` |
| A chord never leaves its syllable. | `CRD-042` |
| What was not understood is named, and its words stay. | `CRD-032` |
| A foreign text cannot stop the window or hide a sign. | `CRD-033`, `CRD-054` |

## The contract in prose

An application that wants songs switches on the feature `chords`.

It gives the library a text and says whether its notes have English or German names. The library makes a song of it. Where it does
not understand something, it says so with the line, and shows the rest. Only an empty or a much too long text is refused.

The sheet shows the title, the key and the speed, then a picture for each chord, then the verses and choruses. Each chord stands
over the syllable where it begins. If the room ends, the line goes on below, and the chord goes with its word.

The user moves the song up or down by half steps. Chords, key and pictures follow; a tablature within the song stays, and the
sheet says so. The user can also hide the pictures.

A tablature has a line for each string and numbers for the frets. Signs show slurs, slides, bent strings and trembling notes. The
application can mark the beat that sounds.

A screen reader hears chords, strings, frets and ways of playing in words. With the export switched on, songs and tablature can be
saved as a table or as a picture.
