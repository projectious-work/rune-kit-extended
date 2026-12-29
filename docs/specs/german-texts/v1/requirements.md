# german-texts: requirements (feature, v1)

Normative, *EARS* style. The IDs are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Texts

- **GER-001** Every text of `Messages`, `InputMessages` and each further type of texts of the library SHALL have a
  German one. A missing one SHALL stop the build.
- **GER-002** A German text SHALL have the same places to fill in as the English one. A text that the library splits
  at spaces, such as the names of days, SHALL have the same number of words.
- **GER-003** A text SHALL be the same in both languages only if it has no words, or only words that are the same in
  both.
- **GER-004** The texts SHALL address the user with "Sie".

## Use

- **GER-010** WHEN the host takes the kit from `german`, every component SHALL show the German texts.
- **GER-011** That kit SHALL also carry `Locale` and `DateStyle` for German: components that read them, which are form
  fields, number fields, the date fields and the file manager, write numbers as `1.234,50` and dates as `29.12.2026`,
  and weeks begin on Monday. Where the host gives a function that writes numbers or dates, as for charts, plans and
  calendars, that function SHALL decide. What the host sets afterwards SHALL count.
- **GER-012** `german_label` SHALL give a German name for each word that Rune shows itself, and none for names of the
  host.
- **GER-013** Without these calls everything SHALL stay English.

## Quality

- **Functional suitability (completeness):** 0 texts of the library without a German one (`GER-001`).
- **Interaction capability (user assistance):** 0 English texts of the library in a story with the German kit
  (`GER-010`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none are added; the texts are part of the program. **Data and
class:** public texts. **Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
