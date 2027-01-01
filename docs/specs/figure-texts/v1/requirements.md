# figure-texts: requirements (feature, v1)

Normative, *EARS* style. IDs `FTX-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## All six notations

- **FTX-001** A text SHALL have one part, connection or setting on each line. Empty lines, and what follows `#` outside quotes, SHALL say
  nothing.
- **FTX-002** What `write` gives SHALL be read as the same drawing again, for each drawing that the builders of the library can make
  within the limits. What cannot be written SHALL be named in the description of `write`.
- **FTX-003** IF a text cannot be read, THEN the reader SHALL refuse it with the place and the cause in words. No text SHALL stop the
  application.
- **FTX-004** Where a part has no name of its own, its identity SHALL be shown for the parts that usually carry one; `""` SHALL show
  none.
- **FTX-005** Texts above `notation`, drawings above the limits of their kind, and formulas above `formula` SHALL be refused, and so
  SHALL a scale and places beyond `scale` and `places`.
- **FTX-006** Formulas between dollar signs in a text in quotes SHALL keep their backslashes, so that LaTeX can be pasted.

## Aid while writing

- **FTX-020** For each place of the caret the library SHALL offer the words, known identities and numbers that can stand there. A text in
  which an option was taken SHALL NOT have a mistake in the word of the option.
- **FTX-021** On a new line the library SHALL offer an identity that is not used yet.
- **FTX-022** The help SHALL show each form of the notation with an example that can be read, and its meaning.
- **FTX-023** Every option, help and mistake SHALL have a German form in `DrawingMessages`.

## The notations

- **FTX-030** A circuit SHALL be written with its parts between two points or at one point, its wires, and the norm of its symbols.
- **FTX-031** A logic diagram SHALL be written with inputs and their values, gates, blocks with named inputs and outputs, and outputs. `!`
  SHALL turn a signal around.
- **FTX-032** A Feynman diagram SHALL be written with its points and the particles between them.
- **FTX-033** A quantum circuit SHALL be written with its wires, its steps in their order, frames and brackets.
- **FTX-034** A figure SHALL be written with its points, also those that follow from others, its lines and measures, and the axes. A curve
  SHALL be written as a formula in `x`.
- **FTX-035** Sets SHALL be written with their names and with what is in one of them or in several at once.
- **FTX-036** `with_value` and `with_symbols` SHALL change only the place in the text that says the value or the norm.

## The gallery

- **FTX-040** Each drawing of the pages `circuits`, `feynman`, `quantum-circuits` and `geometry` SHALL have its text beside it, which can
  be changed and brought back.
- **FTX-041** WHEN a button of a page changes an input or the symbols, the change SHALL stand in the text as one step of undo. WHILE the
  text cannot be read, the buttons SHALL change nothing and say so.
- **FTX-042** WHILE only values of inputs and symbols change, a latch and a flip-flop SHALL keep what they remember.
- **FTX-043** At 360 points and in the dark, nothing SHALL be cut off.

## Quality

- **Interaction capability (learnability):** each form of the six notations stands in the help (`FTX-022`).
- **Reliability (fault tolerance):** 0 texts stop the application (`FTX-003`, `FTX-005`).

## Security and data

Texts may come from others. They are read by readers of the library, held in memory only and shown as plain text. A formula is
calculated, never run as code. *Denial of service:* the length of a text, the number of parts and the depth of a formula have limits
(`FTX-005`). No secrets, authentication or cryptography.
