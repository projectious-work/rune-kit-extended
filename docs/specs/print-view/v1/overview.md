# print-view: overview (feature, v1)

Non-normative. Requirements (`PRT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users print tables, plans and reports; the host sends the pages (F-109).

## Scope and non-goals

1. **Model** (`model.export`): `Paper`, `PageSetup`, `PdfWriter`.
2. **View** (`view.print`): `PrintDocument`, `PrintPlan`, `PrintState`, `PrintView`.

Cargo feature `print`; `PrintPlan` needs `planning` too.

**Non-goals:** a list of printers, printing Markdown documents as they are, text in the PDF file that can be selected,
formulas in the cells of a table, footnotes, a table of contents, own heads and feet.

## Success criteria

- A report with a text, a plan and 80 rows prints on two or three pages of A4, and every row is there.
- Stopping works within one page.

## Assumptions and dependencies

- `chart-export@v1` draws a page as a picture.
- `excel-export@v1` has the `Sheet` that a table is made from; `model.plan` places the bars.

## Decisions and alternatives

- **Pages are pictures**, with 288 dots per inch unless the host says otherwise. Real text would need the fonts inside the
  file and the placement of each letter, which Rune does not give away. That is a later version.
- **The document is one of parts**, not a tree of elements: only so can the library break it into pages.
- **One page after the other.** All pages of a long table together would need gigabytes.
- **Paper has a `Kit` of its own**, the light neutral one, which the host can replace.

## Risks

| Risk | Level | Response |
|---|---|---|
| A PDF file cannot be read by a screen reader | medium | Said in the summary. The host can offer the same data as Excel or CSV |
| Long documents take time | low | The view reports progress and can be stopped; limits |

## Open points

None.

## Release and rollback

All items are additive. A release without the feature takes it back; no stored data depend on it.
