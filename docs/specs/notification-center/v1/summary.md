# Users find earlier messages again

## In short

Applications tell their users things: an export is ready, a payment failed. Such messages often vanish after a few seconds. The notification
center keeps them in a list by day. A bell shows how many are new, and each message can offer one step, such as opening the finished file.

## What changes

| Topic | Before | After |
|---|---|---|
| A missed message | Gone | In the list, with its day and time |
| What is new | Not visible | A number beside the bell |
| Act on a message later | Not available | A button in the message |

## What it looks like

![Messages by day](design/center.png)

![The same messages from the bell, on a phone](design/bell-phone.png)

## What you decide

| Point | What it means |
|---|---|
| The application keeps the messages | The library shows them and says what the user wants. It stores nothing. |
| At most 200 messages show | A line at the end says when there are more. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Shown in the gallery, page Notifications | done | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Everybody | Nothing; the center is new |

## Promises

| Promise | Kept by |
|---|---|
| Everything works with the keyboard alone and with a finger alone. | `NTF-008`, `NTF-013` |
| Unread messages are marked by more than a color. | `NTF-003` |
| A screen reader is interrupted by errors only. | `NTF-012` |

## The contract in prose

The application passes its messages and the present time. The library puts them below the day on which they happened, the newest first. Each
message has a sign that shows how much it matters. Unread ones have a dot and a heavier title.

The user marks messages as read or unread, removes them, or shows only the unread ones. The application hears each of these wishes once
and does what is asked. If it does nothing, the list stays as it is.

The bell belongs into the bar of the application. It says how many messages are unread and opens the list over the page. On a phone the list
takes the width of the window.
