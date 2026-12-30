# quantum-circuits: requirements (feature, v1)

Normative, *EARS* style. IDs `QCI-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Places

- **QCI-010** Every step SHALL stand in the first column in which its wires, its controls and all wires between them are
  free. Steps on the same wire SHALL keep the order of the application.
- **QCI-011** No step SHALL move past a dividing line or past dots for steps that are left out.
- **QCI-012** WHERE a frame is given, it SHALL enclose the steps from its first to its last one and no other.
- **QCI-013** If a frame has no step on a wire, ends before it begins, shares a step with another one or has an identity
  that is taken, then the model SHALL refuse it with a code.

## Wires

- **QCI-020** A wire SHALL have one line where it carries qubits, two where it carries bits and none before a state is
  prepared or after its end. WHEN a wire is measured and the result goes nowhere else, it SHALL carry bits from there.
- **QCI-021** If a step has no wire, names a wire twice, acts on a wire that carries nothing, has a control that it
  cannot have or writes a result to a wire without bits, or if an identity occurs twice or is not there, then the model
  SHALL refuse the circuit with a code.
- **QCI-022** If there is more than a limit allows, then the model SHALL refuse the circuit with a code.
- **QCI-023** Every circuit within the limits SHALL be drawn whole.

## Look

- **QCI-030** Steps SHALL not lie on each other, and no text SHALL lie on another one.
- **QCI-031** The names of dividing lines SHALL stand on one line and keep apart.
- **QCI-032** A control with bits SHALL be joined by two lines, one with qubits by one. A control with 1 SHALL be a full
  dot, one with 0 an open one.
- **QCI-033** WHERE a wire lies between those of a gate or a measurement that does not act on it, the wire SHALL run
  through the box, and the name or the sign in the box SHALL not lie on it.
- **QCI-034** The box of a step SHALL keep off the wires that it does not lie between, those of its controls included.
- **QCI-035** Brackets that share a wire at the same side SHALL stand side by side, the shorter one next to the wires.

## Reading

- **QCI-040** Each wire SHALL be read out with its name, what it carries and the steps on it; each step with its name or
  kind, the wires that it acts on, its controls and its column. Wires with the same name SHALL be told apart by their
  number.
- **QCI-041** A press on a step SHALL select it, and one on a wire beside the steps the wire.
- **QCI-042** A circuit without wires SHALL be an empty drawing.
- **QCI-043** The arrow keys, Home and End SHALL reach every wire, frame and step.
- **QCI-044** The texts of the library SHALL be there in English and German.

## Quality

- **Performance efficiency (capacity):** 100 wires and 2,000 steps are drawn (`QCI-023`).
- **Interaction capability (accessibility):** no meaning is told by color alone; every part says what it is (`QCI-032`,
  `QCI-040`).

## Security and data

Names come from the application and are drawn as plain text or as formulas with the limits of F-130. They are held in
memory only. *Denial of service:* the numbers of wires, steps, frames and of wires in all steps have limits (`QCI-022`).
No secrets, authentication or cryptography.
