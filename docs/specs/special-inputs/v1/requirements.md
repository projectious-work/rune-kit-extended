# special-inputs: requirements (feature, v1)

Normative, *EARS* style. The IDs are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Rating

- **SPI-001** A rating SHALL show 2 to 10 stars, 5 by default. Arrow keys, Home, End and a press SHALL choose a number
  of stars, and each choice SHALL be reported once.
- **SPI-002** A rating that is not required SHALL have a button that removes its stars.
- **SPI-003** `RatingValue` SHALL show a value with one decimal place in the notation of `Locale`, its stars rounded
  to whole ones, and the number of opinions. For assistive technology it SHALL be one picture with a text. A value
  that is not finite SHALL count as 0.

## Text of a fixed form

- **SPI-004** The separators of the mask SHALL be written together with the sign that follows them. A typed or pasted
  text SHALL be brought into the form, and the cursor SHALL keep its place among the letters. If the text is not
  complete once the user has left the field, the field SHALL say so.
- **SPI-020** Signs that do not fit the next place SHALL be left out. Where the mask asks for a capital, a small
  letter SHALL become one.
- **SPI-021** Fixed digits of a mask, such as a country code, SHALL NOT be taken twice when a whole number is pasted,
  and digits that are typed or set by the host SHALL NOT be taken for them.
- **SPI-022** The cursor SHALL stand behind the same letter as before.
- **SPI-023** A pattern without a place, with an open escape or with more than 64 signs SHALL be refused. Only the
  start of a very long text SHALL be read.

## One-time code

- **SPI-005** A code SHALL have 3 to 10 signs, digits unless the host allows letters, and SHALL be one text field with
  a box for each sign. The last sign SHALL report the code as completed, once; more signs SHALL NOT fit. After `clear`
  the field SHALL keep the focus.

## Signature

- **SPI-006** A drawn line SHALL be shown at once and reported when it ends. Buttons SHALL take back the last line and
  empty the pad.
- **SPI-007** A button SHALL switch between the pad and a field for the name. Signing by name SHALL be possible with
  the keyboard alone.
- **SPI-030** Points SHALL be shares of the width of the pad, thinned out where they add nothing.
- **SPI-031** A signature SHALL have at most 200 lines and 10,000 points, whether it was drawn or stored before.

## All

- **SPI-008** Without a handler, or if the host says so, an input SHALL take nothing. Every text SHALL come from
  `InputMessages`.
- **SPI-009** On touch, each part that can be pressed SHALL be at least 44 points wide and high. At 390 points each
  input SHALL stand inside the page.
- **SPI-040** The debug output of the drafts and of a signature SHALL contain neither text nor lines.

## Quality

- **Interaction capability (accessibility):** 0 of the four inputs need a pointer (`SPI-001`, `SPI-007`).
- **Security (confidentiality):** 0 codes, names or lines in debug output (`SPI-040`).
- **Security (resistance):** 0 texts or signatures exceed their limits (`SPI-023`, `SPI-031`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the user types, pastes and draws; the host gives patterns and
stored signatures. *Denial of service:* texts, patterns and signatures have limits (`SPI-023`, `SPI-031`).
*Information disclosure:* `SPI-040`. *Spoofing:* a signature is a picture and proves no identity; the host decides
what it accepts. *Tampering*, *repudiation* and *elevation of privilege* do not apply.

**Data and class:** account numbers, one-time codes and signatures are personal or secret; they stay in memory only.
**Retention and deletion:** nothing is stored; `clear` and dropping the draft remove them. **Secrets, authentication,
cryptography:** a one-time code is held as ordinary memory and not encrypted; the host checks it.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
