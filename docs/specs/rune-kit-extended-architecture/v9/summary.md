# Conversations between people get a place in the library

## In short

This is the building plan of the library. It gets a place for conversations between people: messages, channels, and questions with answers.
Nothing changes for an application that does not turn this on.

## What changes

| Topic | Before | After |
|---|---|---|
| Conversations between people | No place in the plan | A part for the messages and one for what the user sees |
| All other parts | As planned in version 8 | The same |

## What it looks like

![Existing and new areas share the design tokens and one drawing module](diagrams/component.toml)

## What you decide

| Point | What it means |
|---|---|
| A part of its own beside the conversation with an AI service | Both look alike, but people answer each other, react and read at different times. One part for both would be harder to use for either. |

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
