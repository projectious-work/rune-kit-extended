# host-commands: requirements (feature, v1)

Normative, *EARS* style. IDs `HCM-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails for
them.

## The switch

- **HCM-001** A new desk SHALL be off. While it is off, it SHALL answer no command, name no command and end each new connection.
- **HCM-002** A program SHALL see and run only commands within the reach: with `Read` those that read, with `Change` all. WHEN the reach
  changes, each connected program SHALL be told.
- **HCM-003** Only a call of the application SHALL change the reach. No message of a program SHALL.
- **HCM-004** IF a name of a command is empty, longer than 64 letters, holds another sign than letters of ASCII, digits, `_` and `-`, or
  stands twice, THEN the desk SHALL not be made.

## The protocol

- **HCM-010** The list of commands SHALL name each one with its title, its description, a schema of its values, whether it only reads and
  whether it asks, in the fields of `interfaces.toml`.
- **HCM-011** The desk SHALL speak the versions of MCP in `interfaces.toml`. It SHALL keep the name that a program gives itself without
  hidden signs and with at most 60 characters. A name that it gives later, or after its first command, SHALL NOT count.
- **HCM-012** IF a line is no valid message, THEN the desk SHALL answer with the error of JSON-RPC and go on. A note SHALL get no answer.

## Commands

- **HCM-020** The application SHALL get only values that its declaration allows. Each command SHALL get at most one answer.
- **HCM-021** IF a command is unknown, outside the reach or has a wrong value, THEN the program SHALL get the reason, its code and, for a wrong
  value, the field. The application SHALL get nothing.
- **HCM-022** IF the application cannot do a command, THEN the program SHALL get its reason. IF an answer is longer than `answer_bytes`,
  THEN the program SHALL get an error instead.

## What a person decides

- **HCM-030** A command that asks SHALL run only after the application passed on the yes of a person for the same values. No message of a
  program SHALL count as a yes.
- **HCM-031** A command that asks SHALL come before a person only when they want to read the next one, and only one at a time. After a
  decision, a command taken back or a program that left, no other SHALL take its place by itself. The application SHALL be able to name the
  program that asks.
- **HCM-032** WHEN a program takes its command back or the reach becomes smaller, a command that waits SHALL be taken back. A program SHALL
  take back only its own.
- **HCM-033** WHEN the access is turned off, each connection SHALL end and each waiting command SHALL be taken back. What runs already ends
  without an answer.
- **HCM-034** WHEN a program leaves or the person ends its connection, its waiting commands SHALL be taken back.

## Limits

- **HCM-040** The desk SHALL hold the limits in `interfaces.toml`, and answer what goes beyond them with an error.
- **HCM-041** Debug output of the desk, its outputs and the events of the door SHALL NOT hold values or messages.
- **HCM-042** Commands that changed nothing SHALL NOT push commands that change something, also with the yes of a person, out of the last
  commands.

## The door

- **HCM-050** The socket SHALL stand in a folder that only the user can enter, and only the user SHALL be able to open it. IF others can
  enter the folder, THEN the door SHALL not open.
- **HCM-051** IF another running application has the socket, or a file that is no socket has its name, THEN the door SHALL not open and
  SHALL change nothing. A socket that nobody listens on SHALL be replaced. WHEN the door is dropped, its own socket SHALL go.
- **HCM-052** The door SHALL pass on lines in their order, and end a connection after the lines before.
- **HCM-053** IF a line is longer than `message_bytes`, THEN the connection SHALL end after it was reported.
- **HCM-054** The application SHALL never wait for a program. A program that does not read SHALL lose its connection.
- **HCM-055** On a system without such sockets the door SHALL say that it is not supported.
- **HCM-056** After 32 events in a row the door SHALL let the application do its other work, and wake it for the rest. It SHALL NOT
  wake the application again before that has taken everything.
- **HCM-057** The number of a program SHALL never be used twice, also not by another door of the same application.

## The program

- **HCM-060** It SHALL list the commands and run one for a script. Its exit code SHALL be 0 for done, 1 for not done and 2 if the
  application is not there or its own words are wrong.
- **HCM-061** Without more words it SHALL be an MCP server on its standard input and output.

## The views

- **HCM-070** The settings SHALL show the switch with its three steps and what the chosen one means, each command with what it does and
  whether it is open, how many commands wait for the person with a way to read the next, the connected programs with a way to end
  each, and the last commands with their outcome.
- **HCM-071** While the access is on, `CommandSign` SHALL say so and name the connected programs. While it is off, it SHALL show nothing.
- **HCM-072** Everything SHALL work with the keyboard and have names for a screen reader, in English and German.

## Quality

- **Security (authenticity of a yes):** 0 ways for a program to run a command that asks without `approve`, tested with every kind of message.
- **Reliability (fault tolerance):** 100,000 open brackets or 262,145 bytes in one line end with an error, not with a crash.
- **Maintainability (testability):** the whole behaviour of the desk is tested without a window or a connection.

## Security and data

| Threat | Response |
|---|---|
| Another user or device connects | `HCM-050`; no network |
| A web page on the device connects | Not possible: browsers cannot open such a socket |
| A program of the user connects unseen | `HCM-001`, `HCM-071` |
| A text in the data talks an agent into a command | `HCM-002`, `HCM-030`; the application marks what cannot be undone as asking |
| A program approves its own command | `HCM-030`. The access for developers (`outside-control`) could press the button; Rune refuses it in a release build |
| Hidden or wrong values | `HCM-020`, `HCM-021`; the view for approval shows hidden signs by their code |
| A press that was meant for one command approves another | `HCM-031` |
| A flood of messages, programs or lines, also so that the person can no longer turn it off | `HCM-040`, `HCM-053`, `HCM-054`, `HCM-056` |
| A program hides what it did, or takes another name | `HCM-011`, `HCM-042` |
| Values in a log | `HCM-041` |
| Another program imitates the door | The folder belongs to the user (`HCM-050`) |

Up to 50 of the last commands stay in memory, with the name of the program and the title, without values. No secrets, authentication or
cryptography.
