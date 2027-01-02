# distant-blocks: requirements (feature, v1)

Normative, *EARS* style. IDs `VXL-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Form

- **VXL-001** A box whose sides lie on the grid SHALL keep its exact size, and its sides SHALL be few large faces.
- **VXL-002** Every place on a surface, except on its very edge, SHALL lie in a filled cube, and no filled cube SHALL
  reach farther than its own size beyond the object.
- **VXL-003** What cannot be seen from outside SHALL have no faces.
- **VXL-004** A cube SHALL have the tone that covers the most of it.
- **VXL-005** `coarser` SHALL give cubes of twice the size that cover everything and keep the tones.
- **VXL-006** Points SHALL fill cubes too. What is transparent SHALL be left out.

## Limits

- **VXL-010** IF an object would pass `MAX_BLOCKS` or is too large for the grid, THEN it SHALL be refused and the grid
  SHALL stay as it was. IF the box around all cubes is larger than `MAX_BOX`, THEN `meshes` SHALL fail. Similar fixed
  colors SHALL be joined, so that their number stays small, and more than `MAX_TONES` SHALL be refused.
- **VXL-011** Triangles on top of each other SHALL need no more memory than the cubes that they fill. An object whose
  triangles look at more than 16 million places SHALL be refused.

## Quality

- **Performance efficiency (resource utilization):** one mesh for each tone (`VXL-001`); at most 1,000,000 cubes (`VXL-010`).

## Security and data

Meshes can come from files of others. *Denial of service:* `VXL-010` and `VXL-011` bound cubes, memory and work for each object. Nothing is stored, and nothing personal is held.
