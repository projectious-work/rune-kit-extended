# chart-export: overview (feature, v1)

Non-normative. Requirements (`CHE-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users save the data of a chart as CSV and its picture as PNG (F-70), and do the same with every other drawing of the library,
as SVG and PDF too (F-121).

## Scope and non-goals

1. **Model** (`model.export`): `Picture` with the PNG writer, `Drawing` with the SVG writer, `PdfWriter::add_drawing`.
2. **View** (`view.export`): `ExportBar`, `PictureStage`, `Exporter`, `Exportable`.
3. **View** (`view.charts`): `sheet` of every state of a chart, `ChartPicture`, `ChartView::picture`.

Cargo feature `export`; the parts of the charts need their own feature too.

**Non-goals:** the clipboard; the parts of a plan or network beyond its window, which `print-view` puts on pages; text in the
PDF that can be selected.

## Success criteria

- A picture of 960 by 540 points with two pixels each is ready within a second in a release build.
- The numbers in the CSV file are those that the host gave to the chart.

## Assumptions and dependencies

- Rune takes a picture of a subtree, `Tx::capture_subtree_with` (`RKA-084`).
- `excel-export@v1` writes sheets.

## Decisions and alternatives

- **The chart is drawn again** beyond the window instead of cutting it out of the window. The picture gets its own size, and
  the window does not flicker.
- **The first layouts are thrown away.** A chart learns its size when it is laid out and draws with it afterwards.
- **An own PNG writer** over `miniz_oxide`: Rune's writer is behind a feature that the library does not switch on, and the
  file needs the sharpness in it.

- **The finished element is copied**, not the state behind it. So one exporter serves every view, also those of a host, and
  the picture is what the user sees.
- **The drawing is read from the elements of Rune**, whose fields are public but not documented. Rune is pinned (`RKA-009`), `RKA-012` allows it,
  only `view.render` reads them, and tests compare drawing and pixels.
- **Letters are outlines.** So no font goes into a file, and the picture looks the same on every computer.

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune changes how it takes pictures | medium | Rune is pinned; tests compare the size and the pixels |
| Rune changes the fields of its elements | medium | Rune is pinned; one module reads them; it no longer builds or its tests fail |
| Drawing goes on for a few frames | low | The buttons wait and say so |

## Open points

None.

## Release and rollback

All items are additive. A release without the feature takes it back; no stored data depend on it.
