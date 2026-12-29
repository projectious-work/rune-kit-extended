# Turn, cut and mark an image

## In short

Users turn and cut an image, draw on it and cover what others must not see. The original stays; the application makes the new
image.

## What changes

| Topic | Before | After |
|---|---|---|
| Small changes to an image | Another program | In the application, with undo |
| Hiding a name in a screenshot | A box that another program can take away | A cover that replaces the pixels in the new image |

## What it looks like

![An image to edit](design/editor.png)

![On a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| No texts on images | Arrows and shapes have to do in this version. |
| No filters | Brightness and colors stay as they are. |
| Limits | An image above 64 million pixels or with more than 500 marks is refused. |

## Terms explained

- **Mark:** a line, an arrow, a box, an ellipse or a cover on an image.
- **Cover:** a filled box. In the new image the pixels below it are gone.

## What you or others have to do

| Who | What to do |
|---|---|
| Applications | Decode the image, make the new one from the edits and store it. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| What is covered or cut away is not in the new image. | `IME-005` |
| The original does not change. | `IME-001` |
| Everything works with the keyboard and with a finger. | `IME-031` |

## The contract in prose

The application gives the pixels of an image. The editor shows a smaller copy and keeps a list of edits: turns, a mirror, the
cut and the marks. When the user saves, the application gets the edits and applies them to the full image, also in the
background. It can keep the edits and let the user go on later.

Places are shares of the image, so that a mark stays on what it marks when the image is turned. Each edit is one step for
undo.

All tools work without a drag: Enter adds a mark in the middle, arrow keys move it, and with Shift they change its size.
