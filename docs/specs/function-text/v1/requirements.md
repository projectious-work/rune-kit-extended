# function-text: requirements (feature, v1)

Normative, *EARS* style. IDs `FNT-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## The notation

- **FNT-001** Each line SHALL be one function: a formula of `x`, or a name, an equals sign and a formula. Without a name the formula
  SHALL be the name. Empty lines and lines that begin with `#` SHALL draw nothing.
- **FNT-002** Two formulas of `t` with a comma between them SHALL be a curve, with `t` from 0 to 2 π. A comma inside brackets SHALL
  belong to its function.
- **FNT-003** Behind a semicolon `for` with two ends SHALL draw only from one end to the other, and `fill` with two ends SHALL fill
  the area between the function and zero. The ends SHALL be formulas without a variable.
- **FNT-004** The series SHALL stand in the order of the lines, and each name SHALL be the identity of its series.

## Mistakes

- **FNT-010** IF a text cannot be read, THEN the reader SHALL refuse it with the place and the cause. Refused are a text without a
  function, a formula that cannot be read, an empty name, a name that is there twice, a filled curve, a word behind a semicolon that
  is neither `for` nor `fill`, one of them twice, and ends that are missing, not numbers, in the wrong order or farther out than
  `farthest_end`.
- **FNT-011** IF a text has more than `text` or more than `functions`, THEN the reader SHALL refuse it.
- **FNT-012** A text that the reader takes SHALL also be taken by the chart, as long as its axes are not logarithmic.

## Aid while writing

- **FNT-020** The options SHALL fit the place of the caret: `x` or `t` and the functions in a formula, the ways to go on behind a
  finished formula, `for` and `fill` behind a semicolon, and `to` between two ends. In a note there SHALL be none.
- **FNT-021** A function SHALL be put in with its brackets and the caret between them.
- **FNT-022** The help SHALL show each form with an example. Each example SHALL be a line that the reader takes.
- **FNT-023** Each text of the options, the help and the mistakes SHALL go through the words of the application, and the library
  SHALL have all of them in English and German.

## Quality

- **Interaction capability (learnability):** each of the 6 forms of the notation has an example in the help (`FNT-022`).
- **Reliability (fault tolerance):** 0 texts stop the application (`FNT-010`, `FNT-011`).

## Security and data

- **FNT-030** An error SHALL hold the place and the cause, and no part of the text.

A text may come from others. It is held in memory only; a formula knows numbers and a fixed list of functions and reaches
nothing else. *Denial of service:* text, functions, length and depth have limits (`FNT-011`). No secrets, authentication or
cryptography.
