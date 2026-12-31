# page-view: overview (feature, v1)

Non-normative. Requirements (`PGV-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read PDF (F-48) and office documents (F-112) where they work with them.

## Scope and non-goals

1. **Model** (`model.viewers`): `PageDocument` with sizes, parts, zoom and the places of matches.
2. **View** (`view.viewers`): `PageView` with the requests to the provider.

**Non-goals:** reading PDF or office formats, editing, forms, signatures, printing, choosing text with the pointer.

## Success criteria

- A user finds the price of the gutter in the offer of the gallery.
- A document of 20,000 pages opens at once.

## Assumptions and dependencies

- `RKE-106`: the host always supplies the provider.
- Rune can draw PDF on macOS only (`PdfPreview`); a host may use it there.

## Decisions and alternatives

- **Both formats share one view**, because after the conversion they are pages with a text. The sentence of the host tells
  them apart.
- **The view asks, the host answers** with a `RequestId`, so that a slow provider never blocks and a late answer never shows
  on another page.
- **A text for each page** instead of marks inside the picture: it serves screen readers, the text view and narrow windows.

## Risks

| Risk | Level | Response |
|---|---|---|
| A provider has a weakness that a PDF uses | high | The host answers for it; the documentation asks to run it in a process with few rights |
| A host gives no text | medium | The text view says so on each page |

## Open points

None.

## Release and rollback

Everything is additive and stands behind the feature `viewers`, which is off by default. It is taken back by a release
without it; no stored data depend on it.
