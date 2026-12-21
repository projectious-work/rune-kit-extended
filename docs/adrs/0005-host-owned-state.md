# 0005. The host owns state; views emit proposals

- **Status:** Accepted
- **Date:** 2026-12-20
- **Deciders:** owner, in the working session of 2026-12-21

## Context

Rune rebuilds views from the application's state. Its `Table` and `EditableGrid` already keep rows, order
and undo in the application. Planning data usually belongs to a backend with permissions and rules.

| Option | Assessment |
|---|---|
| **Host owns data and view state; events carry proposals** | Matches Rune; undo, permissions and tests stay simple |
| Views keep their own copy and synchronize | Two truths; rejected changes and late answers are hard to handle |
| Central store inside the library | Forces an application architecture on the host |

## Decision

The host stores data and the view's state type. A view emits one event per completed action. For a change,
the event is a proposal with the old and the new value. The preview ends when the proposal is emitted, so a
host that ignores it has rejected it. Requests carry increasing identities, and late answers are ignored.

## Consequences

- A host with a slow backend must show its own pending state, or the task jumps back until the answer comes.
  The views therefore draw items the host marks as pending (`RKA-085`).
- Undo is a matter of keeping the proposals.
- Each view has a state type that becomes public API.

## Governance

Headless tests for rejected and cancelled changes in every view (`RKA-052`).
