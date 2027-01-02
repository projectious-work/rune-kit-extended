# distant-blocks: requirements (feature, v1)

Normative, *EARS* style. IDs `VXL-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them and for all numbers, rules and reasons of refusal. `Object3`, `Mesh`,
`Points` and `Tone` are those of `scene-views@v1`.

## Form

- **VXL-001** A box whose sides lie on the grid SHALL keep its exact size, and each of its sides SHALL be one
  rectangle of two triangles.
- **VXL-002** Every place on a surface, except on its very edge, SHALL lie in a filled cube, and no filled cube SHALL
  reach farther than its own size beyond the object. `[filling]` names what counts as the edge.
- **VXL-003** What cannot be seen from outside SHALL have no faces: a side of a cube SHALL be there only if a way
  through cubes that are not filled leads from it to the outside.
- **VXL-004** A cube SHALL have the tone that covers more than half of what lies in it, by the shares of `[tones]`.
  Where no tone does, it SHALL have one of those that lie in it, the same each time.
- **VXL-005** `coarser` SHALL give cubes of twice the size that cover everything and keep the tones by the rule of
  `VXL-004`.
- **VXL-006** Points SHALL fill the cubes in which they lie. An object whose opacity is below 0.5 SHALL be left out.

## Limits

- **VXL-010** IF the grid would pass `MAX_BLOCKS` or an object is too large for it, THEN the object SHALL be refused
  and the grid SHALL stay as it was. IF the box around all cubes has more cubes than `MAX_BOX`, THEN `meshes` SHALL
  fail. Similar colors SHALL be joined as `[tones]` says, so that their number stays small, and more than `MAX_TONES`
  SHALL be refused.
- **VXL-011** Triangles on top of each other SHALL count only the cubes that they fill, and SHALL need no more memory.
  An object whose triangles look at more than 16 million places, counted as `[limits]` says, SHALL be refused.

## Quality

- **Performance efficiency (resource utilization):** one mesh for each tone (`VXL-001`); at most 1,000,000 cubes (`VXL-010`).

## Security and data

Meshes can come from files of others. *Denial of service:* `VXL-010` and `VXL-011` bound cubes, memory and work for each object. Nothing is stored, and nothing personal is held.
