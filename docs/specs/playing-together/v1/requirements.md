# playing-together: requirements (feature, v1)

Normative, *EARS* style. IDs `PLT-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Server and clients

- **PLT-001** One server SHALL decide what happens in each step. Once all messages have arrived, each client SHALL have
  the same state as the server, over lines that delay, lose, repeat and reorder messages.
- **PLT-002** What a player does SHALL show on their own computer in the next step. IF the server decides otherwise,
  THEN the client SHALL go back, make the steps again and offer the difference once as a `Correction`.
- **PLT-003** A client SHALL run ahead as far as its line needs, and at most `MAX_LEAD` steps. IF nothing comes for
  longer, THEN it SHALL wait and say so.
- **PLT-004** Players SHALL join and leave while it runs. The model SHALL hear of both as commands.
  After a player left and joined again, messages from before SHALL count for nothing, and no command SHALL be carried
  out twice. What was not done when the player left is dropped.
- **PLT-005** IF a player was away longer than `HISTORY` steps, THEN the server SHALL send the whole state again.
- **PLT-006** IF the digest of a client differs from that of the server, THEN the client SHALL ask for the whole state
  and go on with it. The server SHALL send it to one player at most once a second. Own
  commands that the server has not carried out SHALL go on showing.
- **PLT-007** Worlds of `physics` and `soft-bodies` SHALL be usable in a model, and a player SHALL be able to join
  while they move.

## What comes from others

- **PLT-010** Nothing in a message of a player SHALL be trusted: a player SHALL act only for themselves, commands from
  the past SHALL come late, those too far ahead or too many SHALL be refused, and no message SHALL cause a panic.
- **PLT-011** A client SHALL check the numbers of a message from the server and SHALL stay as it was if it refuses one.
- **PLT-012** A message to a player SHALL hold at most `HISTORY` steps and `MAX_TURNS` commands. Who missed more SHALL get
  the whole state.

## Large worlds

- **PLT-020** A feed SHALL send each player only what the host shows them, and of it only what changed since the last
  state that the player confirmed. A mirror SHALL give the states around a moment, for gliding between them.
- **PLT-021** A feed SHALL hold at most `MAX_SHOWN` things, and a mirror SHALL refuse more.

## The same everywhere

- **PLT-030** A busy world with joints and soft bodies SHALL give the same digest on each platform that is supported.

## Example

- **PLT-040** The scene gallery SHALL show two computers and the line between them on a page, light, dark and narrow.

## Quality

- **Reliability (fault tolerance):** with 30 % of the messages lost and a delay of 4 to 12 steps all players have the state of the server in the end (`PLT-001`).
- **Performance efficiency (capacity):** at most 256 players, 64 commands in one message of a player and 256 waiting (`PLT-010`), and 8,192 in a message to a player (`PLT-012`).

## Security and data

Messages of players are untrusted. *Spoofing:* the host says from whom a message comes. *Tampering:* `PLT-010`; commands are only wishes, and the model decides what is allowed. *Denial of service:* `PLT-006`, `PLT-010` and `PLT-012` bound work and memory. *Information disclosure:* with the whole state each player knows everything; what has to stay hidden goes through the feed (`PLT-020`). *Repudiation* and *elevation of privilege:* the library knows no rights; the host does. A stored world of the physics is read only from the own server.
