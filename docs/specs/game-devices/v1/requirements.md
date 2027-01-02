# game-devices: requirements (feature, v1)

Normative, *EARS* style. IDs `GDV-NNN` are unique in this slug and never reused. Names, what they mean and
the reasons for a refusal are in `interfaces.toml`, which prevails for them.

## Gamepads

- **GDV-001** A stick within the inner zone SHALL give nothing; from there to the outer zone its push SHALL grow evenly, with the
  same direction.
- **GDV-002** A stick used as buttons SHALL press and release at different pushes, so that it does not flicker.
- **GDV-040** `Gamepads::read` SHALL give what happened since the last call in its order and SHALL NOT wait. Without a gamepad it
  SHALL give nothing. `Gone` SHALL tell that one left,
  and `Connected` that it came back.
- **GDV-041** Buttons SHALL be named by their place.

## Hearing

- **GDV-010** A sound SHALL be as loud as it can be up to its near distance, get weaker beyond and end in silence at its far distance
  without a jump.
- **GDV-011** The side SHALL follow from the place of the sound and the turn of the head.
- **GDV-012** What comes closer SHALL sound higher and what leaves lower, within half and double the pitch.

## Sounds

- **GDV-020** WAV files with whole numbers of 8 to 32 bits and with fractions of 32 bits, mono and stereo, SHALL be read.
- **GDV-021** Broken files, files that end before their samples do, and sounds over `MAX_SAMPLES` SHALL be refused.
- **GDV-030** A sound SHALL play once or again and again, and SHALL be changeable and stoppable while it plays, without a click.
- **GDV-031** It SHALL come from the side and with the volume that hearing gives.
- **GDV-032** A muffled sound SHALL lose its high tones.
- **GDV-033** Each of the `GROUPS` SHALL have a volume and SHALL be able to wait.
- **GDV-034** `play_cues` SHALL play each sound of a simulation once. Its first step has the number 1.
- **GDV-035** At most `MAX_PLAYING` sounds SHALL play at once in all groups together; one more SHALL be refused. Odd numbers SHALL be harmless.
- **GDV-036** WHEN there are no speakers, `open` SHALL say so with `unavailable`.
- **GDV-037** `to_memory` SHALL give the samples instead of playing them, for tests and films.

## Quality

- **Portability (adaptability):** the package builds for macOS, Linux, Windows and the browser without changes of the host.
- **Reliability (fault tolerance):** 0 panics on cut and changed files (`GDV-021`).
- **Maintainability (testability):** every requirement on sounds is tested without a sound card (`GDV-037`).

## Security and data

Sound files may be untrusted. *Denial of service:* `GDV-021` and `GDV-035` bound them. *Information disclosure:* no microphone is opened, and the name of a gamepad stays in the application. Kira runs a thread of its own for the sound card. No secrets, no network, no files.
