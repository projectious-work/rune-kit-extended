# game-blocks: requirements (feature, v1)

Normative, *EARS* style. IDs `GBL-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Input

- **GBL-001** Several inputs of one action SHALL start it with the first press and end it with the last release.
- **GBL-002** WHEN a map is put on top, it SHALL take all input, and all held actions SHALL end. `release_all` SHALL
  end them too.
- **GBL-003** A player SHALL be able to bind an input to another action; the action that had it SHALL be named. There
  SHALL be at most `MAX_BINDINGS` bindings.

## Pictures

- **GBL-010** A sheet SHALL give the part of each of its pictures in fractions, and none for a picture outside.
- **GBL-011** A clip SHALL give the picture for a simulated time: played once, again and again, or back and forth.
- **GBL-012** A clip without pictures, with pictures outside its sheet or without duration SHALL be refused.

## Sounds and saved games

- **GBL-020** `since` SHALL give each sound after the named step once. The same sound twice in one step SHALL be one,
  with the larger volume. The list SHALL keep at most `MAX_CUES` sounds and drop the oldest.
- **GBL-030** A saved game SHALL open only with the name and the version of its program. Another version SHALL be
  named in the error, so that the host can convert it.

## Example

- **GBL-040** `scene-gallery` SHALL show a game with these blocks: keys and buttons for pointer and touch, moving
  pictures, a display on top and a replay of the last round.

## Quality

- **Interaction capability (operability):** the example needs 0 keys that have no button (`GBL-040`).
- **Reliability (fault tolerance):** 0 actions stay held after `release_all` (`GBL-002`).

## Security and data

Saved games come from files, so they are untrusted. *Tampering:* `GBL-030` checks program and version; the host checks the state itself. *Denial of service:* `GBL-003` and `GBL-020` bound the lists. No secrets, no network, no files.
