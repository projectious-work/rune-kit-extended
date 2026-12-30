# circuit-drawings: requirements (feature, v1)

Normative, *EARS* style. IDs `CIR-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Logic: values

- **CIR-010** The library SHALL work out the value of every signal from the inputs, as 0, 1 or not known. A gate SHALL
  have a known output as soon as the known inputs decide it.
- **CIR-011** WHERE gates feed back into each other, they SHALL keep their values when the inputs no longer decide
  them. If the values never come to rest, then only what the inputs decide SHALL be known.
- **CIR-012** An input SHALL be able to turn a signal around, which a small circle SHALL show. The outputs of a block
  SHALL have the values that the application gives.
- **CIR-013** If an identity or a name of the outputs of a block occurs twice, a signal comes from a part or an output that is not there, or there is more
  than a limit allows, then the model SHALL refuse the diagram with a code.

## Logic: places

- **CIR-020** Every input and output SHALL be joined with its signal. No two signals SHALL share a piece of a line, and
  no wire SHALL run through a part.
- **CIR-021** Signals SHALL run from left to right except where they feed back, and the inputs SHALL keep the order of
  the application. The same diagram SHALL always get the same places.
- **CIR-022** Every diagram within the limits SHALL be arranged.
- **CIR-023** A signal that is 1 SHALL differ from the others in color and in strength, and the digits SHALL stand
  beside the inputs and outputs.

## Circuits

- **CIR-040** A dot SHALL show where three or more lines join. Two wires that only cross SHALL get none.
- **CIR-041** The model SHALL say which parts share a wire. A wire that ends on another one or passes a terminal SHALL
  be joined with it; wires that only cross SHALL not.
- **CIR-042** If an identity occurs twice, the two ends of a part are less than two steps apart, or there is more than a
  limit allows, then the model SHALL refuse the circuit with a code.
- **CIR-043** WHEN a part is turned or mirrored, its terminals SHALL move with it.
- **CIR-044** Every symbol SHALL reach its terminals in every direction and in both norms.
- **CIR-045** The name, the value and the arrows of a part SHALL lie neither on its symbol nor on each other, and its
  texts SHALL stay upright.

## Quality

- **Performance efficiency (capacity):** 400 gates and 500 parts of a circuit are drawn (`CIR-022`, `CIR-042`).
- **Interaction capability (accessibility):** every part has a name and says what it is (`CIR-030`, `CIR-046`).

- **CIR-030** Each part of a logic diagram SHALL be read out with its name or kind, its value and the parts whose
  signals it takes.
- **CIR-046** Each part of a circuit SHALL be read out with its name or kind, its value and the parts that it is
  connected to; of more than ten, the first ten and the number of the others. The texts of the library SHALL be there
  in English and German.

## Security and data

Names and values come from the application and are drawn as plain text. They are held in memory only. *Denial of
service:* the numbers of parts, inputs and points of wires have limits (`CIR-013`, `CIR-042`). No secrets,
authentication or cryptography.
