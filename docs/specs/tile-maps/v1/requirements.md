# tile-maps: requirements (feature, v1)

Normative, *EARS* style. IDs `TLM-NNN` are unique in this slug and never reused. Names, what they mean and
the reasons for a refusal are in `interfaces.toml`, which prevails for them.

## Layers

- **TLM-001** A tile SHALL keep the number of its picture when it is mirrored or turned. Four quarter turns SHALL give the same
  tile.
- **TLM-002** Cells outside of a layer SHALL be empty and not changeable. A layer SHALL have at most `MAX_TILES` cells.
- **TLM-003** `boxes` SHALL cover every cell that fits once and no other cell.
- **TLM-004** The kinds of tiles SHALL say whether bodies, light and ways pass, and `costs` SHALL give a grid for
  `pathfinding`.

## Pictures that fit together

- **TLM-010** `edges` SHALL choose one of 16 pictures by the four sides, and `blob` one of 47 by sides and corners.

## Files of Tiled

- **TLM-020** A map with straight cells, a fixed size, layers as plain lists and tilesets inside the file SHALL be read with its
  layers, tilesets, properties for solid, opaque and cost, and objects.
- **TLM-021** Other maps, and numbers that do not fit, SHALL be refused with a reason that names what is not supported. This
  holds for cells with a tile that no set has, for layers that are moved, see-through or colored, for sets whose pictures are
  moved, and for objects that are turned, pictures, free shapes or described in another file. What does not show is not checked.
  Of an ellipse or a text the box around it SHALL be given.
- **TLM-022** Text over `MAX_BYTES` or with too many brackets SHALL be refused before it is read, and a list of cells SHALL end at
  `MAX_TILES`, so that a small file cannot fill the memory.

## Quality

- **Compatibility (interoperability):** maps in the named form are read as Tiled writes them before, in and after version 1.9 (`TLM-020`).
- **Reliability (fault tolerance):** 0 panics on cut and changed files (`TLM-021`).

## Security and data

Maps come from files, so they are untrusted. *Denial of service:* `TLM-002`, `TLM-021` and `TLM-022` bound size and parts. *Information disclosure:* names of files in a map are given to the host as text and never opened. No secrets, no network.
