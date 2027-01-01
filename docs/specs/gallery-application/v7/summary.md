# Almost every page of the gallery can be changed

## In short

The gallery is the application for trying out the components. Until now many of its pages could only be looked at. With this version a
reader changes what a page shows: in a text or a table beside it, or by dragging.

## Key figures

| Figure | What it says |
|---|---|
| 25 | pages with their source text beside them |
| 17 | pages of charts and maps with a table of their values |
| 23 | pages on which parts move by a drag or by keys |

## What changes

| Topic | Before | After |
|---|---|---|
| Drawings and notations | Fixed samples | Their text stands beside them, with help and marked mistakes |
| Charts and maps | Fixed values | A table of the values, and values that move |
| Plans and remote data | Some views to read only | Every view takes changes |
| Start over | Close and open the gallery | A button on the page |
| Pictures from TikZ | Not there | A page with five pictures and their code |
| Copying | Only in some texts | Titles, sentences, formulas and texts |

## What it looks like

![Docking: panels in tabs, beside each other and floating](design/docking.png)

![Comparisons: bars, a donut and a slope chart](design/compare.png)

![A page on a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| Text and drag, no palettes | New parts come from the text or a button, not from a palette of shapes. |
| Nothing is stored | After a restart the gallery shows its samples again. |

## Promises

| Promise | Kept by |
|---|---|
| A valid text changes the drawing at once; with a mistake the last drawing stays. | `GAL-190` |
| A value in the table changes its chart or map. | `GAL-191` |
| Whatever a drag does, keys or buttons do too. | `GAL-192` |
| A move that is not possible changes nothing and is explained. | `GAL-193` |
| The first samples can be brought back. | `GAL-194` |
| Code of TikZ that is not read is named. | `GAL-196` |
| Titles and texts can be copied. | `GAL-197` |

## The contract in prose

The gallery runs in a browser and as an application on the Mac. It shows the components as an application uses them, with made-up data.

A page with a drawing has its text beside it, a page with charts a table. Both follow each other: whoever drags a part sees the
text change, and whoever changes the text sees the drawing change. Everything works with the keyboard too.

Everything that the gallery could do before, it can still do. Addresses of existing pages stay.
