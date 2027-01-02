# host-commands: overview (feature, v1)

Non-normative. Requirements (`HCM-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Scripts and AI agents on the same device can use an application by commands that the application chooses (F-164), and a person stays in
charge.

## Scope and non-goals

1. **Commands:** the application declares them with the types of `action-approval`.
2. **Desk:** a model that speaks MCP, checks, asks and remembers. It opens no connection.
3. **Views:** the settings with the switch, and a line for the window while the access is on.
4. **Package:** `rune-kit-extended-adapter-commands` opens a local socket; its program connects a script or an agent with it.

**Non-goals:** access over a network; accounts and rights for single programs; commands that the library invents, such as one for each
button; a log on disk; the socket on Windows, in a browser and on phones.

## Success criteria

- An agent with MCP lists the commands and runs one without knowing the application.
- A developer adds a command in less than ten lines.

## Assumptions and dependencies

- Programs of the same user are not kept apart by the system: they can read each other's files. The access is a switch for the person, not
  a wall against a hostile program of the same user.

## Decisions and alternatives

- **The commands use `ActionSpec` and its check.** What an agent proposes inside the application and what it sends from outside obeys the
  same rules, and the same view asks the person.
- **Three steps instead of a right for each command.** A person understands them. A command that is dangerous asks each time anyway.
- **The access is not remembered.** The library starts it off each time. An application may store the wish of the person, which
  then is its decision.
- **A person opens each question.** If the next one came by itself, a press could meet a command that nobody has read. A lock for a second was rejected: a slow press would still meet the wrong one.
- **Lines of MCP instead of an own protocol.** An agent needs nothing new, and a script needs one line of JSON.
- **The program passes lines on and knows nothing.** All rules stand in the application, so that an old or changed program can do no more.

## Risks

| Risk | Level | Response |
|---|---|---|
| A text in the data talks an agent into a harmful command | high | `Changes` is for what can be undone, the rest asks; the person sees the checked values |
| A person approves without reading | medium | The list of `action-approval` shows each value; one question at a time |
| A program asks again and again until the person gives in | low | One question at a time, and the person can end its connection or turn the access off |
| A program changes so much that the last commands no longer show its first changes | low | An application that has to prove what happened keeps its own log from `DeskOutput::Run` |
| A program pretends to be another | medium | No right depends on the name, and the guide says so |

## Open points

None.

## Release and rollback

Additive, behind the feature `commands`. It is taken back by a release without it.
