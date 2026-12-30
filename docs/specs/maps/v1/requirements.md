# maps: requirements (feature, v1)

Normative, *EARS* style. IDs `MAP-NNN` are unique in this slug and never reused.

## Data

- **MAP-001** The library SHALL hold the countries of `data.source` with identity, English and German name, and show them without
  network or file access. `country` SHALL find an identity by the ISO 3166-1 codes of two letters, three letters and three
  digits.
- **MAP-002** A host SHALL be able to use its own regions, from code or from a GeoJSON text (*RFC 7946*). Of the text, polygons and groups
  of polygons count; other shapes SHALL be passed over.
- **MAP-003** A region SHALL be what lies inside an odd number of its rings, so that holes and islands in them are right.
- **MAP-004** If data have a repeated or unknown identity, a number that is not finite, a place that is not on the earth, a ring of fewer than
  three points or a negative value of a place or connection, the library SHALL refuse them with the errors of `errors`. No error SHALL repeat
  a text of the data other than an identity.
- **MAP-005** If data exceed `limits`, the library SHALL refuse them with `limit_exceeded` before it fills a region.
- **MAP-006** If new data are refused, the map SHALL keep the old ones.

## Map

- **MAP-010** The whole earth SHALL be shown in the Equal Earth projection, a part of it in Lambert's azimuthal equal-area projection
  around the middle of that part. Lines between two places of a border SHALL follow longitude and latitude.
- **MAP-011** Values of regions SHALL fall into at most `bounds.classes` classes. A value on a limit is in the class above. Each class
  SHALL have one color, from low to high or, for `Diverging`, from the middle to both sides.
- **MAP-012** A region without a value SHALL have a color that no class has.
- **MAP-013** The area of the circle of a place SHALL be proportional to its value, and the width of the line of a connection to its
  value, down to a smallest size that can be seen. A connection SHALL take the shortest way over the earth.
- **MAP-014** A region smaller than 5 points in the view SHALL be drawn as a dot.
- **MAP-015** A name SHALL stand on the map only where it fits: that of a region inside it, that of a place beside its circle. No name
  SHALL cover a circle, a connection or another name.
- **MAP-016** The legend SHALL give the range of each class, two sizes of circles with their values, and what lines mean.
- **MAP-017** Regions, places and connections outside of what the map can show SHALL be counted in a note and stand in the table.

## Reading and input

- **MAP-030** The map SHALL be one stop of the Tab key. Every action SHALL be possible by keyboard as `keys` says.
- **MAP-031** When the selection changes, the map SHALL bring the item into view, show its name and value, and announce both.
- **MAP-032** A press on an item SHALL select it, and a press on the selected one SHALL activate it. A press beside a small
  circle or dot, up to 12 points from its middle, SHALL count for it.
- **MAP-033** A drag SHALL move the map and report `ViewChanged` once, at its end; a drag that is cancelled SHALL leave no change.
- **MAP-034** The wheel SHALL zoom at the pointer while the map has the focus or a modifier key is held, and scroll the page
  otherwise.
- **MAP-035** The map SHALL be zoomed within `bounds.zoom` and not be moved beyond its edge.
- **MAP-036** A table with every item and its value SHALL take the place of the map (key T): regions, places, connections, each from the
  highest value to the lowest.
- **MAP-037** The map SHALL have a description with the number of items, the highest and the lowest value and what is missing.
- **MAP-038** Each completed user action SHALL be one event; the component changes no host data.
- **MAP-039** While regions and extent stay the same, new values and other names of regions SHALL keep the part shown and the selection.
- **MAP-040** Two fingers SHALL zoom the map around the place between them and move it in every direction, without needing the focus.
  A finger that rests SHALL show name and value of what is under it and select nothing.
- **MAP-041** A drag of one finger that starts upwards or downwards SHALL scroll the page and one that starts sideways SHALL move
  the map, as `TCH-020` says for charts. Where the host turns `scrolls_page` off, one finger SHALL move the map in every direction.
- **MAP-042** A frame of the world SHALL have at most 20,000 shapes in a view of 900 by 640 points, whose boxes cover the view at most 8 times. A
  border at rest SHALL be drawn at most 0.8 points from where the data have it, and at most 2 points while the map is dragged.

## Quality

- **Performance efficiency (time behaviour):** regions are cut into triangles once for each doubling of the zoom, not when the map
  moves, and what a frame costs is limited (`MAP-042`). In a release build the world is ready within 100 ms, and data within `limits` within 1 s (`MAP-005`).
- **Interaction capability (accessibility):** all items can be reached by keyboard or stand in the table; class, name and value never depend
  on color alone (`MAP-030`, `MAP-036`).
- **Compatibility:** no license condition for hosts comes from the map data (`RKE-107`).

## Security and data

GeoJSON and own regions may be hostile: size, depth, crossings and pairs of edges are bounded (`MAP-004`, `MAP-005`). Titles are shown as text
only; keys of elements use positions, not identities. Nothing is read, written, sent or logged.
