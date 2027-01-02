# Scripts and agents can send commands that the application allows

## In short

An application can offer commands such as "Move an appointment" to scripts and AI agents on the same device. Nothing is open until a person
turns it on, a command that needs a yes always gets it from a person, and the window shows who is connected.

## What changes

| Topic | Before | After |
|---|---|---|
| Control by programs | Only for developers, with full access | A list of commands that the application chooses |
| Who decides | Whoever starts the program | The person, with the steps Off, Read, and Read and change |
| Dangerous commands | A program could press "Approve" | A program cannot approve anything |
| Agents | No way in | They connect through MCP, as with other tools |

## What it looks like

![The settings with one connected program](design/panel.png)

![The settings while the access is off](design/off.png)

![A command is checked, approved and done](diagrams/command.toml)

## Options with pros and cons

### A list of commands that the application chooses (recommended)

The application names what can be done, and the library checks each value.

- For: The application decides what can happen, and the person approves what cannot be undone.
- For: An agent knows each command and each value.
- Against: The developer has to write the list.
- Effort: middle, since the check and the approval are there

### The access for developers, open to users

Every button can be pressed by command, as in tests.

- For: There is nothing to write.
- Against: Whoever has it can do everything, also press "Approve".
- Effort: low, since Rune has it

### A network port

Programs connect as to a web server.

- For: Other devices can use it.
- Against: It needs accounts and encryption, and every web page on the device could try it.
- Effort: high, since nothing of it is there

## What you decide

| Point | What it means |
|---|---|
| Programs of the same user are let in without a password | They can read the files of this user anyway. The switch is the protection, and the window shows who is there. |
| Names of programs are not proven | A program can call itself as it likes. Therefore no right depends on the name. |
| Windows comes later | In this version the door opens on macOS and Linux only. |

## Terms and idea explained

- **MCP:** the way in which AI agents use tools. An agent that knows MCP can use the application without an extension.
- **Socket:** a door between two programs on the same device. It is a file that only the user can open.

An example: an agent is asked to move lunch to 14:00. It reads the list of commands, sends "Move an appointment" with the title and the hour,
and gets the answer "Moved". To delete the appointment, it has to wait until the person has opened the question and pressed "Approve".

## Status

| Step | State | Deviation |
|---|---|---|
| Rules, switch and package | done | None |
| Security test together with the other new parts | not started | None |
| Trial on a Mac | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Without a yes of a person, nobody gets in. | `HCM-001` |
| No program can turn the access on, widen it or approve something. | `HCM-003`, `HCM-030` |
| A press never approves a command that the person has not opened. | `HCM-031` |
| Turning it off ends everything at once. | `HCM-033` |
| Another user of the device and other devices do not get in. | `HCM-050` |

## The contract in prose

The application declares its commands, each with a title, its values, and whether it reads, changes or asks. The library speaks with the
programs, checks each value and hands over only what is valid. The application does the work and answers. A package of its own opens the
door, so that the library itself opens no connection. An application that wants none of it gets no code for it.
