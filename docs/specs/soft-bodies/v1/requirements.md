# soft-bodies: requirements (feature, v1)

Normative, *EARS* style. IDs `SFT-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them and for all numbers, defaults and reasons of refusal. `World`, rigid
bodies and contacts are those of `physics@v2`; lengths are in metres, masses in kilograms.

## Bodies

- **SFT-001** A world SHALL take ropes, cloth, solids that give way, and hollow balls. Each SHALL fall, touch rigid
  bodies and come to rest on them as `[rest]` says. `step` SHALL name them in contacts as it names rigid bodies.
  Points and defaults SHALL be those of `[points]` and `[defaults]`.
- **SFT-002** Points that are held SHALL stay within 0.01 m of their place. After `release` they SHALL fall.
- **SFT-003** A soft body SHALL be tied to a rigid one where the host says, and SHALL carry it. `tie` SHALL give the
  number of points that it tied, 0 if none is near. `release` SHALL also end what `tie` tied.
- **SFT-004** A body with `tears_at` SHALL tear where it is stretched by more than this part of its length. Its parts
  SHALL keep its identity and go with it when it is removed. `torn` SHALL name it once after the step in which it
  tore, sorted with others, and no more after the next step. A body without `tears_at` SHALL NOT tear.
- **SFT-005** Two and three dimensions SHALL have the same names.

## Limits

- **SFT-010** IF a number is outside its range, an identity is taken, by a rigid body too, or a world would have more
  than `MAX_SOFT_POINTS` points, THEN the body SHALL be refused with the code of `[errors]` and the world SHALL stay
  as it was. The cost SHALL be known before anything is made. Tearing makes points; it SHALL be able to pass the
  limit, and then nothing more SHALL come in.

## Repeating

- **SFT-011** A run with soft bodies SHALL repeat to the bit.
- **SFT-012** A copy of a world SHALL go on like the original, to the bit.
- **SFT-013** A stored world SHALL go on like the original, to the bit, also when a body has torn and when tearing
  passed the limit. IF the list of soft bodies does not fit the rest as `[stored]` says, THEN reading SHALL fail with
  a reason.

## Example

- **SFT-020** The scene gallery SHALL show them on the page `Soft bodies`, light, dark and at a width of 390 points,
  with the controls of `[gallery]`.

## Quality

- **Reliability (faultlessness):** 0 steps differ between a run and its replay (`SFT-011`).
- **Performance efficiency (capacity):** at most 10,000 points may come into a world (`SFT-010`); tearing can make up to 24 of one.

## Security and data

Numbers come from the host. *Denial of service:* `SFT-010` bounds points before they are made. *Tampering:* `SFT-013` finds lists that do not fit; the state of the solver cannot be checked completely, so worlds are read only from own files or the own server. Nothing personal is held.
