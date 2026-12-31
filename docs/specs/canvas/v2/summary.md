# Draw freely on a canvas

## In short

Users draw, write and arrange on a ground without edges, as on a whiteboard. The application adds the canvas with a few lines
and saves the drawing.

## What changes

| Topic | Before | After |
|---|---|---|
| Sketching an idea | Another program | In the application, with undo |
| Showing how things belong together | Fixed diagrams | Shapes and arrows that hold on, wherever the user wants them |
| A chart in its context | A screenshot | The live chart on the canvas, beside notes and arrows |

## What it looks like

![A drawing with a chart and a picture](design/canvas.png)

![A whiteboard for a team](design/whiteboard.png)

![On a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| The application brings files, pictures and people | The library saves nothing and opens no connection. |
| Own look, no font of its own | Letters look written by hand only when the application brings such a font. |
| Limits | A drawing above 20,000 elements or 64 million bytes of pictures is refused. |

## Terms and idea explained

- **Element:** a shape, a line, a text, a picture or an object on the canvas.
- **Object:** an element with an inside of its own, such as a note, a table or a chart of the application.
- **Frame:** a box with a name that holds elements together.

## Promises

| Promise | Kept by |
|---|---|
| Arrows stay on what they join. | `CNV-003` |
| Each step can be undone. | `CNV-042` |
| Everything works with the keyboard and with a finger. | `CNV-060`, `CNV-061` |
| No address is opened without the application, and it gets only usual ones. | `CNV-070`, `CNV-071` |

## The contract in prose

The application keeps the state of the canvas and shows the view. After each change it hears of it and saves the drawing. When
the user wants to add a picture, the application lets them choose a file and hands over its pixels.

A drawing is a list of elements from back to front. Lines know which elements they join, and follow them. Colors have names, so
that a drawing made in light can be read in dark.

An application can put its own views on the canvas. They move like shapes; after a double click they take input.
