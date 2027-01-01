# scene-tree: requirements (feature, v1)

Normative, *EARS* style. IDs `STG-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Nodes

- **STG-001** A node SHALL stand in relation to its parent by place, turn and size. Moving the parent SHALL move all that
  is below it.
- **STG-002** Nodes SHALL be visited in one order: parents before their children, and children in an order that the host
  can change.
- **STG-003** A node SHALL be found by the names on the way to it.
- **STG-004** An identity SHALL NOT be given twice within a tree. The identity of a removed node SHALL give `unknown_id`.
- **STG-005** A hidden node SHALL hide all that is below it.

## Moving

- **STG-010** A node SHALL move below another parent and keep its relation to the new one. IF it would stand below
  itself, THEN the move SHALL be refused with `cycle`.
- **STG-011** A node that is handed over to another parent SHALL stay where it is in the world. IF that is not possible,
  THEN it SHALL be refused and nothing SHALL change.
- **STG-012** Nodes SHALL take over places in the world, such as those of bodies, also where a parent moves at the same
  time. IF one place is refused, THEN all nodes SHALL stay.
- **STG-013** Two and three dimensions SHALL have the same names.

## Views

- **STG-020** A frame SHALL hold all nodes with their places in the world at one moment and SHALL NOT change afterwards.
  Frames with the same layout SHALL have the same nodes at the same positions.
- **STG-021** Between two frames a node SHALL go straight and turn evenly without changing its size. A node that only one
  of them has SHALL stand where the later one says.
- **STG-022** A node with all that is below it SHALL be copied and put into a tree as often as wanted.

## Limits and repetition

- **STG-030** A branch from outside SHALL be checked before it is put into a tree, and the tree SHALL stay as it was if
  the branch is refused.
- **STG-031** Numbers that are not finite or larger than `MAX_NUMBER`, more than `MAX_NODES` nodes and trees deeper than
  `MAX_DEPTH` SHALL be refused with a typed error. A frame SHALL never hold a number that is not finite.
- **STG-032** A run whose model holds a tree SHALL repeat with the same fingerprint at every step.

## Quality

- **Reliability (faultlessness):** 0 steps differ in a replay (`STG-032`).
- **Performance efficiency (time behaviour):** a frame of 100,000 nodes takes less than 8 ms on the reference desktop
  (measured by the example `measure`).

## Security and data

Branches can come from untrusted files. *Tampering:* `STG-030` checks the order of the nodes and their numbers. *Denial of service:* `STG-031` bounds count, depth and numbers. No secrets, no network, no files.
