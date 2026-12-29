# Build a small game from finished blocks

## In short

Developers get the parts that every small game needs: keys that can be assigned to actions, pictures that move, sounds at the right moment, a display on top of the scene, and saved games. The gallery shows them as a small jumping game.

## What changes

| Topic | Before | After |
|---|---|---|
| Keys | Each application checks keys itself | Players assign keys to actions; two keys for one action start and end it once |
| Moving pictures | Not offered | Pictures from one sheet, chosen by simulated time |
| Sounds | Not offered | The game says which sound is due; the application plays it |
| Saved games | Not offered | A saved game knows its program and version, and another is refused |

## What it looks like

![The game of the example](design/page-game-light.png)

## What you decide

| Point | What it means |
|---|---|
| No sound is played by the library | The application chooses how sounds are played and pays for it only if it wants them. |
| No files are written | The application stores saved games where it wants. |
| Blocks, not an engine | There is no editor and no scene tree. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers of games | Switch on `game`, play the sounds, read keys and gamepads, and store saved games. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Whatever is held ends when a menu opens or the window loses the focus. | `GBL-002` |
| Each sound is heard once, also when several steps come at once. | `GBL-020` |
| A saved game of another program is never opened. | `GBL-030` |

## The contract in prose

Actions are types of the host. A table assigns keys and numbered buttons of a pointer or controller to them, and the player can change it. Maps can be put on top of each other, for example for a menu; the upper one takes all input.

A clip lists pictures of a sheet with their duration and is asked with simulated time, so it repeats with a replay. Sounds are entries in a list of the simulation; the host asks for those after the last step that it has heard.

The display on top is any element, given to the scene view as `hud`.
