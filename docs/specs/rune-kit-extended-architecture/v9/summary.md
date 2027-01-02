# A mailbox gets a place in the library

## In short

This is the building plan of the library. It gets a place for a mailbox: a list of messages, the open one, and one to write.
Nothing changes for an application that does not turn this on.

## What changes

| Topic | Before | After |
|---|---|---|
| Mailbox | No place in the plan | A part for the messages and one for what the user sees |
| All other parts | As planned in version 8 | The same |

## What it looks like

![Existing and new areas share the design tokens and one drawing module](diagrams/component.toml)

## What you decide

| Point | What it means |
|---|---|
| A part of its own beside the text editors | It uses the editor for the text of a message. An application that only edits texts does not get the mailbox. |

## Promises

| Promise | Kept by |
|---|---|
| Nobody gets a part that is not turned on. | `RKA-007`, `RKA-008` |
| No area uses another one in a circle. | `RKA-005` |

## The contract in prose

The library has one place for each area. Whatever computes stands apart from whatever draws, so that it can be tested in seconds. Each
area may use only what the plan names. The base holds small types that all areas share, and is always part of the library.

With this version the order of messages, days and threads stands apart from the views, where it can be tested without a window. The network
stays with the application.
