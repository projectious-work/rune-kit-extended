# Save a chart as data or picture

## In short

Users save every chart, map, network, plan, calendar and board: its data as a CSV or Excel file, its picture as PNG, SVG or
PDF. One button in the toolbar offers the formats. An application can leave it out for each view. The application writes the file.

## What changes

| Topic | Before | After |
|---|---|---|
| Data of a chart | Shown as a table | Also saved, with the values themselves |
| Picture of a chart | A photo of the screen | A clean picture in a chosen size, without buttons and pointer |

## What it looks like

![A chart with a button for each file](design/export.png)

![The menu in the toolbar of a chart](design/menu.png)

![How a picture is made](diagrams/picture.toml)

## What you decide

| Point | What it means |
|---|---|
| The picture has the colors of the application | In a dark application it is dark, unless the application gives a light look for it. |
| All data of the shown series are saved | Also those outside the part that is zoomed to. The picture shows that part only. |
| The picture shows the view as it stands | Lists come with all rows. A plan or network that is moved out of the window is cut there; the print view puts a whole plan on pages. |
| Letters are shapes in SVG and PDF | They look the same everywhere, but nobody can select or change the text. |

## Terms and idea explained

- **PNG:** a common format of pictures without loss.
- **SVG and PDF:** pictures of lines and areas, which stay sharp at every size.
- **Sharpness:** pixels for each point of the screen. Two is right for slides.

Example: Ben zooms to March, hides one series and presses PNG. The picture shows March with the other series, 1,920 pixels
wide, though the window is small.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Files of all views of the gallery | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| The data in the file are those of the chart, not rounded texts. | `CHE-002` |
| Making a picture changes nothing in the window. | `CHE-030` |
| SVG and PDF show the same as the PNG. | `CHE-043` |
| The export can be turned off for each view. | `CHE-047` |
| Only the newest request gives a picture. | `CHE-031` |

## The contract in prose

A row of buttons offers the formats that the application names and reports which one was pressed. While a picture is made,
the buttons wait and a word says so.

The state of each chart gives its data as a sheet. Texts and workbooks are made from sheets as `excel-export@v1` says.

An exporter goes around any view. It puts a button with a menu into the toolbar of the view and gives the application the
finished file with its name.

For a picture the application names a size and a sharpness. The library copies the chart with its zoom and its shown series,
draws the copy beyond the edge of the window, and reports the finished picture. The copy has no buttons, no pointer and no
selection. A new request replaces an old one, and the application can give up.
