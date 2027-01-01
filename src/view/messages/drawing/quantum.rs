//! The texts of `model.drawing.quantum`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Qubits: {qubits}, bits: {bits}, steps: {steps}",
        "Qubits: {qubits}, Bits: {bits}, Schritte: {steps}",
    ),
    ("Quantum gate", "Quantengatter"),
    ("NOT gate", "NICHT-Gatter"),
    ("Phase gate", "Phasengatter"),
    ("Swap gate", "Tauschgatter"),
    ("Measurement", "Messung"),
    ("Prepared state", "Vorbereiteter Zustand"),
    ("Discarded qubit", "Verworfenes Qubit"),
    ("Dividing line", "Trennlinie"),
    ("Steps left out", "Ausgelassene Schritte"),
    ("Wires left out", "Ausgelassene Leitungen"),
    ("Wire {number}", "Leitung {number}"),
    ("{name} on wire {number}", "{name} auf Leitung {number}"),
    ("{names} and {count} more", "{names} und {count} weitere"),
    ("carries a qubit", "führt ein Qubit"),
    ("carries a classical bit", "führt ein klassisches Bit"),
    (
        "begins with a prepared state",
        "beginnt mit einem vorbereiteten Zustand",
    ),
    ("{count} wires", "{count} Leitungen"),
    ("runs through {names}", "läuft durch {names}"),
    ("ends as {state}", "endet als {state}"),
    ("acts on {names}", "wirkt auf {names}"),
    ("where {names} is 1", "wo {names} 1 ist"),
    ("where {names} is 0", "wo {names} 0 ist"),
    ("result goes to {names}", "Ergebnis geht an {names}"),
    ("column {number}", "Spalte {number}"),
    ("Frame", "Rahmen"),
    ("frames {count} steps", "umfasst {count} Schritte"),
    // What can stand at the caret, the help beside the text, and mistakes.
    (
        "a new wire or step",
        "eine neue Leitung oder ein neuer Schritt",
    ),
    (
        "Write a wire, such as: q1 qubit",
        "Schreiben Sie eine Leitung, etwa: q1 qubit",
    ),
    (
        "Write what this is, such as: qubit, gate or measure",
        "Schreiben Sie, was das ist, etwa: qubit, gate oder measure",
    ),
    (
        "There is no wire or step like this. Give it a line of its own.",
        "Eine solche Leitung oder einen solchen Schritt gibt es nicht. Geben Sie ihm eine eigene Zeile.",
    ),
    ("a wire for a qubit", "eine Leitung für ein Qubit"),
    ("the name or state before it", "der Name oder Zustand davor"),
    ("the text behind its end", "der Text hinter ihrem Ende"),
    ("stands for so many wires", "steht für so viele Leitungen"),
    (
        "begins only where a state is prepared",
        "beginnt erst, wo ein Zustand hergestellt wird",
    ),
    (
        "a wire for a classical bit",
        "eine Leitung für ein klassisches Bit",
    ),
    ("dots in place of wires", "Punkte anstelle von Leitungen"),
    (
        "a box with a name on its wires",
        "ein Kasten mit einem Namen auf seinen Leitungen",
    ),
    (
        "the wires that it acts on",
        "die Leitungen, auf die es wirkt",
    ),
    (
        "Write on and its wires, such as: on q1",
        "Schreiben Sie on und die Leitungen, etwa: on q1",
    ),
    (
        "only where these wires are 1",
        "nur wo diese Leitungen 1 sind",
    ),
    (
        "only where these wires are 0",
        "nur wo diese Leitungen 0 sind",
    ),
    ("a small text above it", "ein kleiner Text darüber"),
    (
        "what goes in and comes out beside each wire",
        "was an jeder Leitung hineingeht und herauskommt",
    ),
    (
        "a plus in a circle; with if it is the CNOT",
        "ein Plus im Kreis; mit if ist es das CNOT",
    ),
    (
        "a dot with its angle; with if it is the controlled Z",
        "ein Punkt mit seinem Winkel; mit if ist es das gesteuerte Z",
    ),
    ("the angle", "der Winkel"),
    (
        "two wires change places",
        "zwei Leitungen tauschen die Plätze",
    ),
    (
        "a measurement; its wires carry bits then",
        "eine Messung; danach tragen ihre Leitungen Bits",
    ),
    (
        "the wire with bits that gets the result",
        "die Leitung mit Bits, die das Ergebnis bekommt",
    ),
    (
        "a state that a wire has from here on",
        "ein Zustand, den eine Leitung ab hier hat",
    ),
    ("the state", "der Zustand"),
    ("a wire ends here", "hier endet eine Leitung"),
    (
        "a dashed line across all wires",
        "eine gestrichelte Linie über alle Leitungen",
    ),
    ("the name above it", "der Name darüber"),
    ("dots in place of steps", "Punkte anstelle von Schritten"),
    (
        "a frame from one step to another",
        "ein Rahmen von einem Schritt zu einem anderen",
    ),
    ("its first step", "sein erster Schritt"),
    (
        "Write from and to, such as: from h1 to m1",
        "Schreiben Sie from und to, etwa: from h1 to m1",
    ),
    ("its last step", "sein letzter Schritt"),
    ("a bracket beside wires", "eine Klammer neben Leitungen"),
    ("where the wires begin", "wo die Leitungen beginnen"),
    ("where the wires end", "wo die Leitungen enden"),
    ("the last wire", "die letzte Leitung"),
    (
        "Write to and the last wire, such as: q1 to q3",
        "Schreiben Sie to und die letzte Leitung, etwa: q1 to q3",
    ),
    ("There are too many wires.", "Es sind zu viele Leitungen."),
    ("There are too many steps.", "Es sind zu viele Schritte."),
    (
        "The steps reach over too many wires.",
        "Die Schritte reichen über zu viele Leitungen.",
    ),
    (
        "Two different wires change places.",
        "Zwei verschiedene Leitungen tauschen die Plätze.",
    ),
    (
        "This step names a wire twice.",
        "Dieser Schritt nennt eine Leitung zweimal.",
    ),
    (
        "The result goes to a wire that carries bits.",
        "Das Ergebnis geht an eine Leitung, die Bits trägt.",
    ),
    (
        "A wire carries nothing at this step. It needs a state from prepare first.",
        "Eine Leitung trägt bei diesem Schritt nichts. Sie braucht zuerst einen Zustand mit prepare.",
    ),
    (
        "There are too many frames or brackets.",
        "Es sind zu viele Rahmen oder Klammern.",
    ),
    (
        "A frame goes from a step to a later one, holds a step on a wire and shares none.",
        "Ein Rahmen geht von einem Schritt zu einem späteren, enthält einen Schritt auf einer Leitung und teilt keinen.",
    ),
    (
        "a wire for a qubit, with the state before it",
        "eine Leitung für ein Qubit, mit dem Zustand davor",
    ),
    (
        "a box with its name on a wire, or on several: on q1, q2",
        "ein Kasten mit seinem Namen auf einer Leitung oder auf mehreren: on q1, q2",
    ),
    (
        "a box that shows another name",
        "ein Kasten, der einen anderen Namen zeigt",
    ),
    (
        "the CNOT: only where q1 is 1; if-not for 0",
        "das CNOT: nur wo q1 1 ist; if-not für 0",
    ),
    (
        "the controlled Z; with an angle in quotes a phase",
        "das gesteuerte Z; mit einem Winkel in Anführungszeichen eine Phase",
    ),
    (
        "a measurement; with into c the result goes to another wire",
        "eine Messung; mit into c geht das Ergebnis an eine andere Leitung",
    ),
    ("a state from here on", "ein Zustand ab hier"),
    ("a frame around steps", "ein Rahmen um Schritte"),
    (
        "a bracket beside wires; after stands at their ends",
        "eine Klammer neben Leitungen; after steht an ihren Enden",
    ),
];
