# Many commands stay in reach, however narrow the window is

## In short

An editor or a planning tool has more commands than fit into one line. The ribbon sorts them into tabs and named groups. When the window
gets narrower, the groups get smaller step by step, and no command is lost.

## What changes

| Topic | Before | After |
|---|---|---|
| Many commands | Hidden in menus | In sight, in groups with names |
| A narrower window | Commands are cut off | Groups get smaller, the important ones last |
| On a phone | Not usable | One line, and the rest in a menu |

## What it looks like

![All commands](design/ribbon.png)

![Less room](design/narrower.png)

![On a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| The application ranks its groups | The most important commands keep their full size the longest. |
| A phone gets one line instead of groups | The content keeps the room; the names of the groups do not show there. |

## Promises

| Promise | Kept by |
|---|---|
| Every command can be used in every width. | `RIB-006`, `RIB-008` |
| Everything works with the keyboard alone and with a finger alone. | `RIB-009`, `RIB-010` |

## The contract in prose

The application writes its tabs, groups and commands. A command does something, is on or off, or opens a small menu. One command of a
group can be large, for what the group is about.

If there is room, every command stands there with its text. If not, the least important group gets smaller: its small commands lose their
text but keep their sign. If that is not enough, the group becomes one button that opens all of its commands. In a very narrow window
there is one line of commands with a menu at its end.

The application hears which command was pressed and changes the document. The user can hide the commands to have more room for the
content, and shows them again by choosing a tab.
