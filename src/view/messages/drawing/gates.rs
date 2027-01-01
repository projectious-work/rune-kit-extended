//! The texts of `model.drawing.gates`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    ("takes {names}", "nimmt {names}"),
    ("value {value}", "Wert {value}"),
    ("value not known", "Wert nicht bekannt"),
    ("Input", "Eingang"),
    ("Output", "Ausgang"),
    ("Logic block", "Baustein"),
    ("AND gate", "UND-Gatter"),
    ("NAND gate", "NAND-Gatter"),
    ("OR gate", "ODER-Gatter"),
    ("NOR gate", "NOR-Gatter"),
    ("XOR gate", "XOR-Gatter"),
    ("XNOR gate", "XNOR-Gatter"),
    ("NOT gate", "NICHT-Gatter"),
    ("Buffer", "Puffer"),
    // What can stand at the caret, the help beside the text, and mistakes.
    (
        "Write a part, such as: a input 1",
        "Schreiben Sie ein Teil, etwa: a input 1",
    ),
    (
        "Write what this part is, such as: and",
        "Schreiben Sie, was dieses Teil ist, etwa: and",
    ),
    (
        "There is no signal with this name. Give it a line of its own.",
        "Ein Signal mit diesem Namen gibt es nicht. Geben Sie ihm eine eigene Zeile.",
    ),
    ("1 if all inputs are 1", "1, wenn alle Eingänge 1 sind"),
    ("0 if all inputs are 1", "0, wenn alle Eingänge 1 sind"),
    (
        "1 if one input is 1 or more are",
        "1, wenn mindestens ein Eingang 1 ist",
    ),
    (
        "0 if one input is 1 or more are",
        "0, wenn mindestens ein Eingang 1 ist",
    ),
    (
        "1 if an odd number of inputs is 1",
        "1, wenn eine ungerade Zahl von Eingängen 1 ist",
    ),
    (
        "0 if an odd number of inputs is 1",
        "0, wenn eine ungerade Zahl von Eingängen 1 ist",
    ),
    ("the opposite of its input", "das Gegenteil seines Eingangs"),
    ("the same as its input", "dasselbe wie sein Eingang"),
    ("a signal from outside", "ein Signal von außen"),
    (
        "a signal that leaves the circuit",
        "ein Signal, das die Schaltung verlässt",
    ),
    (
        "a box with inputs and outputs",
        "ein Kasten mit Eingängen und Ausgängen",
    ),
    (
        "There are too many inputs and outputs.",
        "Es sind zu viele Eingänge und Ausgänge.",
    ),
    (
        "This gate takes one signal.",
        "Dieses Gatter nimmt ein Signal.",
    ),
    (
        "This block has no output with this name.",
        "Dieser Block hat keinen Ausgang mit diesem Namen.",
    ),
    (
        "This block has no output.",
        "Dieser Block hat keinen Ausgang.",
    ),
    (
        "This block has two outputs with the same name.",
        "Dieser Block hat zwei Ausgänge mit demselben Namen.",
    ),
    (
        "a signal from outside that is on",
        "ein Signal von außen, das an ist",
    ),
    (
        "one that is off and shows another name",
        "eines, das aus ist und einen anderen Namen zeigt",
    ),
    (
        "a gate with its signals: and, nand, or, nor, xor, xnor, not, buffer",
        "ein Gatter mit seinen Signalen: and, nand, or, nor, xor, xnor, not, buffer",
    ),
    (
        "a signal turned around at the input",
        "ein Signal, das am Eingang umgekehrt wird",
    ),
    (
        "a box with named inputs and outputs, and the values of these",
        "ein Kasten mit benannten Eingängen und Ausgängen, diese mit ihren Werten",
    ),
    (
        "another output of a block than the first one",
        "ein anderer Ausgang eines Blocks als der erste",
    ),
    (
        "a part in column 2 and row 4; or drag it in the drawing",
        "ein Teil in Spalte 2 und Zeile 4; oder ziehen Sie es in der Zeichnung",
    ),
    (
        "The column and the row are numbers up to 400.",
        "Spalte und Zeile sind Zahlen bis 400.",
    ),
    (
        "The column is a whole number from 0 to 60.",
        "Die Spalte ist eine ganze Zahl von 0 bis 60.",
    ),
];
