# Working together over a network

A small server and windows that change one document, notes in Markdown, a board and a canvas together. It shows
what an application has to bring for `co-editing`: the library merges the changes, and the network is yours.

## Try it

Each line in a terminal of its own, in the root of the repository:

```bash
cargo run --example together --features canvas,editors,patterns -- serve
cargo run --example together --features canvas,editors,patterns -- open "Ann Baker"
cargo run --example together --features canvas,editors,patterns -- open "Ben Ode"
```

Write in both windows. Switch **Network** off in one of them, go on in both, and switch it on again: both end with
the same. Stop the server with Ctrl-C and start it again: the windows come back by themselves and say that it
began anew, because it stores nothing. `--port <n>` uses another port than 7878, and `--dark` the dark look.

**Not for the internet.** The server has no sign-in and no encryption: whoever reaches it reads and changes
everything. So it listens to this computer only (127.0.0.1) and refuses to start on any other address. It takes at most
50 connections and 16 MB in one message; beyond that it closes the connection.
Even so, a program on this computer can fill its memory with large messages: a real server counts what each user sends.
A picture of more than about 12 MB on the canvas is therefore too large for this example: the window says so and begins anew.

## The files

| File | What it is |
|---|---|
| `server.rs` | keeps a copy of each thing, gives every message a place in one order and passes it on |
| `window.rs` | a window: takes what comes, sends what is new, tells where its user is |
| `link.rs` | the connection of a window, which comes back by itself |
| `wire.rs`, `wire/blocks.rs` | the JSON for changes, places and everything for someone who joins |
| `lines.rs` | lines over TCP, and how each side notices that the other one is gone |

`tests/together_server.rs` runs the server with several windows over TCP, also with connections that break.

## What your server has to do

1. Give each message to your own copy first (`Shared::receive`). Pass it on to all windows, the sender too, when the
   answer is `Others` or `Late`. Drop it when it is `Known`. When it is `Gap`, let the sender begin anew.
2. Keep one order for everyone. Here one thread does it; a table with a running number does too.
3. Check that `site` is the window that sent the message, and the rights of its user.
4. Keep the last messages for a window whose network was gone. It says how many it has, gets the rest, and then sends
   once more what was on its way (`Shared::again`). A message that comes twice counts once.
5. Give a window that comes back after that, or after your server lost its copy, everything anew, and say so: its
   changes that never arrived are gone.

## What to know before you write your own

- Only the canvas has texts for its changes (`write_message`, `read_message`). For the others, `wire.rs` shows a way.
- `JointBlocks::document` is made for a reader and can differ from what everyone has: it lowers levels that no item
  above gives, and adds a block to an empty document. Whoever joins with it alone drifts apart from the others.
  `wire/blocks.rs` sends the difference too.
- A place of someone may arrive before or after the text that it is for. The components take that.
- Comments, votes, planning poker and the session timer of the canvas are events of their own (`CanvasEvent`), which
  this example does not send. The pictures of the canvas go with its changes.
