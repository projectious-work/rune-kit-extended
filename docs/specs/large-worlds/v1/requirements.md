# large-worlds: requirements (feature, v1)

Normative, *EARS* style. IDs `LWD-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Loading

- **LWD-001** Near regions SHALL be wanted in full detail and farther ones in coarser grades, by the distances of the
  plan. Beyond the last distance nothing SHALL be wanted.
- **LWD-002** `look` SHALL name the nearest parts first, and at most `at_once` SHALL be on their way at one time. A part
  is on its way until the host says `ready` or `failed`, also if nobody wants it any more, and SHALL NOT be asked for
  again in that time. A missing region SHALL come before a finer form of a distant one.
- **LWD-003** A region SHALL stay until it is 15 % farther away than its distance, so that going to and fro at a border
  loads nothing twice.
- **LWD-004** The form that is there SHALL stay until the wanted one is there. What is no longer needed SHALL be given
  back to the host.
- **LWD-005** What could not be loaded SHALL be asked for again after 30 calls, and after each further failure after
  twice as many.
- **LWD-006** Several viewers SHALL share what is loaded; the nearest one SHALL decide the detail.

## Limits

- **LWD-010** IF a plan could need more than `MAX_REGIONS` regions, or a number or place is impossible, THEN it SHALL be
  refused and what is loaded SHALL stay.

## Far from zero

- **LWD-020** The origin SHALL follow a viewer by whole metres and SHALL say by how much all places move. Places near
  the viewer SHALL be exact to a millimetre anywhere up to `FARTHEST`.

## Example

- **LWD-030** The scene gallery SHALL show a world without an end on a page, light, dark and narrow.

## Quality

- **Performance efficiency (resource utilization):** at most 10,000 regions, and as many parts on their way as the host allows (`LWD-002`, `LWD-010`). The time of `look` grows with the viewers times the regions that one reaches: measured on a server core, 5 ms for one viewer with 5,700 regions and 0.9 s for 256 such viewers far from each other.
- **Reliability (faultlessness):** 0 parts are loaded twice by going to and fro at a border (`LWD-003`).

## Security and data

Plans and places come from the host. *Denial of service:* `LWD-010` bounds the regions. The content belongs to the host; it is neither read nor stored. Nothing personal is held.
