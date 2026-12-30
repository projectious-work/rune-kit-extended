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
];
