# host-commands: acceptance journeys (feature, v1)

## HJ1 An agent moves an appointment

1. A person turns the access on with the step "Read and change" (`HCM-070`). The window says so (`HCM-071`).
2. Their agent starts the program and lists the commands (`HCM-010`, `HCM-061`).
3. It sends "Move an appointment" with a title and an hour. The application moves it and answers (`HCM-020`).

## HJ2 An agent wants to delete something

1. The agent sends "Delete an appointment". The window says that a
   command waits. The person opens it and reads the checked values (`HCM-030`).
2. They reject it. The agent gets the reason, and nothing was deleted.

## HJ3 A script

1. A script calls a command with a wrong hour. It gets the field and the exit code 1 (`HCM-021`, `HCM-060`).

## HJ4 Enough

1. The person ends one program, or turns the access off. The connections end at once (`HCM-033`, `HCM-034`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `HCM-001`, `HCM-002`, `HCM-003`, `HCM-004` | test | `src/model/command/tests.rs` |
| `HCM-010`, `HCM-011`, `HCM-012` | test | `src/model/command/tests.rs` |
| `HCM-020`, `HCM-021`, `HCM-022` | test | `src/model/command/tests.rs` |
| `HCM-030`, `HCM-031`, `HCM-032`, `HCM-033`, `HCM-034` | test | `src/model/command/tests.rs` |
| `HCM-040`, `HCM-041`, `HCM-042` | test | `src/model/command/tests.rs` |
| `HCM-050`, `HCM-051`, `HCM-052`, `HCM-053`, `HCM-054`, `HCM-056`, `HCM-057` | test | `crates/adapter-commands/tests/door.rs` |
| `HCM-055` | inspection | `crates/adapter-commands/src/unsupported.rs` |
| `HCM-060`, `HCM-061` | test | `crates/adapter-commands/tests/door.rs` |
| `HCM-031`, `HCM-070`, `HCM-071`, `HCM-072` | test | `tests/host_commands.rs`, `tests/german_texts.rs` |
