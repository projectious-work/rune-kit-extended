# playing-together: requirements (feature, v1)

Normative, *EARS* style. IDs `PLT-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them and for all numbers, rules and reasons of refusal. `Model`, `Step`,
`SimClock`, `Snapshot` and `Digest` are those of `headless-simulation@v2`. A step has a number; the first is 1.

## Server and clients

- **PLT-001** One server SHALL decide what happens in each step, in the order of `[step]`. Once all messages have
  arrived, each client SHALL have the same confirmed state as the server, over lines that delay, lose, repeat and
  reorder messages.
- **PLT-002** What a player does SHALL show on their own computer in the next step. IF the server decides otherwise,
  THEN the client SHALL go back, make the steps again and offer the difference once as a `Correction`, whose two
  states belong to the same step.
- **PLT-003** A client SHALL run ahead as far as its line needs, by the rules of `[pace]`, and at most `MAX_LEAD`
  steps. IF nothing comes for longer, THEN it SHALL make no more steps and `Status` SHALL say `waiting`.
- **PLT-004** Players SHALL join and leave while it runs. The model SHALL hear of both as commands in the next step.
  After a player left and joined again, messages from before SHALL count for nothing, and no command SHALL be carried
  out twice. What was not done when the player left is dropped.
- **PLT-005** IF more than `HISTORY` steps followed the last one that a player confirmed, THEN the server SHALL send
  the whole state again.
- **PLT-006** IF the digest of a client differs from that of the server, THEN the client SHALL say `lost` in `Status`
  and in its messages, and go on with the whole state once it comes. The server SHALL send the whole state to one
  player at most once a second of its steps. Own commands that the server has not carried out SHALL go on showing.
- **PLT-007** Worlds of `physics` and `soft-bodies` SHALL be usable in a model, and a player SHALL be able to join
  while they move.

## What comes from others

- **PLT-010** Nothing in a message of a player SHALL be trusted: a player SHALL act only for themselves, and the
  server SHALL treat each message as `[from_a_player]` says. No message SHALL cause a panic. IF one is refused, THEN
  nothing of it SHALL count.
- **PLT-011** A client SHALL check a message from the server as `[from_the_server]` says and SHALL stay as it was if
  it refuses one.
- **PLT-012** A message to a player SHALL hold at most `HISTORY` steps and `MAX_TURNS` commands. Who missed more SHALL
  get the whole state.

## Large worlds

- **PLT-020** A feed SHALL send each player only what the host shows them, and of it only what changed since the last
  state that the player confirmed. A mirror SHALL give the states around a moment, for gliding between them. Both
  SHALL follow `[keeping]`.
- **PLT-021** A feed SHALL hold at most `MAX_SHOWN` things, and a mirror SHALL refuse more. What is refused SHALL
  change nothing.

## The same everywhere

- **PLT-030** A busy world with joints and soft bodies SHALL give the same digest on each platform that is supported:
  Linux on x86-64, WebAssembly, and macOS on Apple Silicon. The last is a goal until it is measured (`journeys.md`).

## Example

- **PLT-040** The scene gallery SHALL show two computers and the line between them on the page `Together`, light, dark
  and at a width of 390 points, with the controls of `[gallery]`.

## Quality

- **Reliability (fault tolerance):** with 30 % of the messages lost and a delay of 4 to 12 steps all players have the state of the server in the end (`PLT-001`).
- **Performance efficiency (capacity):** at most 256 players, 64 commands in one message of a player and 256 waiting (`PLT-010`), and 8,192 in a message to a player (`PLT-012`).

## Security and data

Messages of players are untrusted. *Spoofing:* the host says from whom a message comes. *Tampering:* `PLT-010`; commands are only wishes, and the model decides what is allowed. *Denial of service:* `PLT-006`, `PLT-010` and `PLT-012` bound work and memory. *Information disclosure:* with the whole state each player knows everything; what has to stay hidden goes through the feed (`PLT-020`). *Repudiation* and *elevation of privilege:* the library knows no rights; the host does. A stored world of the physics is read only from the own server.
