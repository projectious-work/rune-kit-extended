# Let several people play in one simulation

## In short

Several people can take part in the same game or simulation, each on their own computer. A server decides. What a person does shows on their own screen at once, even on a bad line, and is corrected gently if the server sees it differently.

## What changes

| Topic | Before | After |
|---|---|---|
| Playing together | Not offered | One server and up to 256 players |
| Bad lines | Not offered | Late, lost and repeated messages do no harm |
| Large worlds | Not offered | Each player hears only of what is near |

## What it looks like

![Playing together](design/page-together-light.png)

## What you decide

| Point | What it means |
|---|---|
| The server decides | There has to be a server; cheating by messages is not possible. |
| The application brings the network | The library works with any connection, and opens none. |
| Every player computes the whole game | Few data are sent, but a changed program could show what is hidden. For secrets there is the feed. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |
| The same results on Apple Silicon | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Bernhard | Run one test on the Mac before v1.1.0. |
| Applications that want it | Switch on `together`, run a server, carry the messages, and check who a player is. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| In the end all see the same. | `PLT-001` |
| Own actions show at once. | `PLT-002` |
| No message from a player can crash the server or act for somebody else. | `PLT-010` |

## The contract in prose

The host writes its rules as a model whose commands say who did what. The server runs the model; each client has a copy. The host passes the messages of both on, in any order, and may lose some. The client computes a little ahead, shows that, and goes back if the server decided otherwise. Who was away too long or went astray gets the whole state.

For a world that is too large for everybody, the host tells a feed what each player may see. The feed sends changes, and a mirror on the other side holds them and gives the places between two states.
