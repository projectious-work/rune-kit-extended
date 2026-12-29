# barcodes: overview (feature, v1)

Non-normative. Requirements are in `requirements.md`; names in `interfaces.toml`.

## Goal

Applications show codes that common scanners read (F-115).

## Scope and non-goals

`qr_code`, `linear_code` and `BarcodeModules` in `model.form`; `Barcode` in `view.patterns`; `CodeTokens` in
`view.tokens`. Feature `special-inputs`; no new dependency.

**Non-goals:** reading codes, Micro QR, Data Matrix, Aztec, PDF417, Kanji mode, several joined codes, logos inside a
code, printing sizes in millimetres.

## Success criteria

- Codes of every kind are read by an independent reader without an error.

## Assumptions and dependencies

- ISO/IEC 18004 (QR), 15417 (Code 128), 16388 (Code 39) and 15420 (EAN, UPC) do not change.

## Decisions and alternatives

- **Own code instead of a dependency.** It is about 600 lines without unsafe code, and the library keeps its short
  list of dependencies. During development all 40 sizes of QR codes were compared module by module with python-qrcode
  8, and 202 codes of all kinds were read by ZXing-C++ 3; checksums of them stay as tests.
- **The model gives modules, not a picture**, so that a host can also print or export them.
- **Black on white in every theme**: `CodeTokens` can be replaced by the host.

## Risks

| Risk | Level | Response |
|---|---|---|
| A host shows a code so small that scanners fail | low | The default size is made for phones at arm's length and never goes below one point |
| A host replaces the colours with too little contrast | low | The token contract says that scanners need strong contrast |

## Open points

None.

## Release and rollback

Additive, behind the feature `special-inputs`. It is taken back by a release without the feature.
