---
title: Commands for programs
description: "Let scripts and AI agents on the same device use your application, with a switch for the user."
weight: 19
icon: terminal
---

With the feature `commands`, your application offers commands such as "Move an appointment" to scripts and AI agents. The user turns the
access on, sees who is connected, and approves what you mark as asking. For tests during development, use
[Automation](../automation/) instead.

{{< callout type="warning" >}}
An agent reads the data of your application, and a text in it can talk the agent into a command. Mark everything that the user cannot undo
as `Asks`.
{{< /callout >}}

## Declare the commands

```rust
use rune_kit_extended::model::command::{CommandDesk, CommandEffect, RemoteCommand};
use rune_kit_extended::model::form::{ActionField, ActionFieldKind, ActionSpec};

let title = ActionField::new("title", "Title", ActionFieldKind::Text { max: 80 });
let hour = ActionField::new("hour", "Hour", ActionFieldKind::Whole { min: 0, max: 23 });
let commands = vec![RemoteCommand::new(
    ActionSpec::new("move_appointment", "Move an appointment").field(title).field(hour),
    CommandEffect::Changes,
    "The day stays the same.",
)];
let desk = CommandDesk::new("Calendar", "1.0", commands)?;
```

| Effect | For |
|---|---|
| `Reads` | Commands that change nothing |
| `Changes` | Changes that the user can undo |
| `Asks` | Everything else; the user approves it each time |

## Show the switch

`CommandPanel` has the steps Off, Read, and Read and change. It lists the commands, the connected programs and the last commands.
`CommandSign` is a line for your window, visible while the access is on. Show both; a user has to see that programs can act.

## Open the door

The library opens no connection. The package `rune-kit-extended-adapter-commands` does, on macOS and Linux:

1. Open a `Door` when the user turns the access on, and drop it when they turn it off.
2. Hand its events to the desk: `join`, `receive`, `leave`.
3. Send what comes back with `door.deliver`. It gives back what you have to do:

| Output | What to do |
|---|---|
| `Run` | Do it, then call `desk.finish` with the answer or the reason |
| `Ask` | Show the list with `ActionApproval` and the name from `desk.asking()`, which is empty if the program said none; call `desk.approve` or `desk.reject` with the decision |
| `Withdraw` | Take the list away, such as with `ApprovalState::withdraw` |

A command that asks never comes by itself: otherwise a second click could approve one that nobody has read. `desk.waiting()` says how many
wait. When the user presses "Read the next one" in the `CommandPanel`, call `desk.show_next()`. Show the list below the panel or in a
dialog, not where that button was.

The example `tasks` of the package shows all of it in one file without a window:

```sh
cargo run -p rune-kit-extended-adapter-commands --example tasks
```

## Use it from a script

```sh
rune-kit-extended-commands tasks-example list
rune-kit-extended-commands tasks-example call add_task '{"title":"Milk"}'
```

The exit code is 0 for done, 1 for not done, and 2 if the application is not running or its access is off.

## Use it from an agent

The same program is an MCP server. Here for Claude Code:

```sh
claude mcp add tasks -- rune-kit-extended-commands tasks-example
```

## What protects the user

- Nothing is open until the user turns it on, and no program can turn it on, widen it or approve something.
- Only programs of the same user on the same device get in. These programs can read the files of the user anyway; the access is no wall
  against a hostile one among them.
- A program can call itself as it likes. Give no right because of a name.
- The library keeps up to 50 of the last commands in memory: 25 that change something, and 25 others. Keep an own log if you have to prove what happened.
