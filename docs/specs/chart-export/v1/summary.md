# Save a chart as data or picture

## In short

Users save the data of a chart as a CSV or Excel file and its picture as a PNG file. The picture has its own size and
sharpness, whatever the size of the window. The application writes the file.

## What changes

| Topic | Before | After |
|---|---|---|
| Data of a chart | Shown as a table | Also saved, with the values themselves |
| Picture of a chart | A photo of the screen | A clean picture in a chosen size, without buttons and pointer |

## What it looks like

![A chart with a button for each file](design/export.png)

![How a picture is made](diagrams/picture.toml)

## What you decide

| Point | What it means |
|---|---|
| The picture has the colors of the application | In a dark application it is dark, unless the application gives a light look for it. |
| All data of the shown series are saved | Also those outside the part that is zoomed to. The picture shows that part only. |
| PNG only | No SVG and no PDF of a chart. The print view makes PDF pages. |
| The other charts give their data too | Price, statistics, flow, treemap, sunburst and Sankey. |

## Terms and idea explained

- **PNG:** a common format of pictures without loss.
- **Sharpness:** pixels for each point of the screen. Two is right for slides.

Example: Ben zooms to March, hides one series and presses PNG. The picture shows March with the other series, 1,920 pixels
wide, though the window is small.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want the export | Show the buttons, add the drawing place above their window and write the file. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The data in the file are those of the chart, not rounded texts. | `CHE-002` |
| Making a picture changes nothing in the window. | `CHE-030` |
| Only the newest request gives a picture. | `CHE-031` |

## The contract in prose

A row of buttons offers the formats that the application names and reports which one was pressed. While a picture is made,
the buttons wait and a word says so.

The state of each chart gives its data as a sheet. Texts and workbooks are made from sheets as `excel-export@v1` says.

For a picture the application names a size and a sharpness. The library copies the chart with its zoom and its shown series,
draws the copy beyond the edge of the window, and reports the finished picture. The copy has no buttons, no pointer and no
selection. A new request replaces an old one, and the application can give up.
