# barcodes: requirements (feature, v1)

Normative, *EARS* style. The IDs are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Making a code

- **BAR-001** `qr_code` SHALL give a QR code of the smallest version from 1 to 40 that holds the text at the asked
  level, in the numeric, alphanumeric or byte mode (UTF-8), with the mask that ISO/IEC 18004 prefers.
- **BAR-002** A text that does not fit version 40 SHALL be refused.
- **BAR-003** `linear_code` SHALL give Code 128, Code 39, EAN-13, EAN-8 and UPC-A. A missing check digit of an article
  number SHALL be added.
- **BAR-004** An empty text, a letter that the kind does not hold (with its place), a wrong number of digits, a wrong
  check digit and a text of more than 80 signs in bars SHALL be refused.
- **BAR-005** `rects` SHALL cover each dark module once and no light one.

## Showing a code

- **BAR-010** `Barcode` SHALL show each module at its place with sharp edges.
- **BAR-011** The code SHALL be drawn in the colors of `CodeTokens`, dark on light in every theme, with the light zone
  that its kind needs around it.
- **BAR-012** The code SHALL be one picture with the name that the host gives. Its text SHALL stand below bars, and
  below a QR code if the host asks for it, broken within the width of the code.
- **BAR-013** Without a size of the host, a module SHALL be 4 points wide in a QR code and 2 in bars, and narrower in
  steps of half a point, down to 1, where the window has no room.

## Quality

- **Functional suitability (correctness):** 100 % of the compared codes are read by an independent reader (`BAR-001`,
  `BAR-003`).
- **Security (resistance):** 0 texts beyond the limits are encoded (`BAR-002`, `BAR-004`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the host gives a text, possibly from others. *Denial of
service:* the size of a code is limited by its kind (`BAR-002`, `BAR-004`). *Information disclosure:* anyone who sees
the code can read its text; the host decides what it puts there. *Spoofing:* the library does not check where a link
leads. *Tampering*, *repudiation* and *elevation of privilege* do not apply.

**Data and class:** the text of the host in memory only. **Retention and deletion:** nothing is stored. **Secrets,
authentication, cryptography:** none; a code is not encrypted.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
