//! The texts of `model.drawing.timing`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Signals: {signals}, length: {length}",
        "Signale: {signals}, Länge: {length}",
    ),
    ("active low", "aktiv bei niedrigem Pegel"),
    ("clock with {count} periods", "Takt mit {count} Perioden"),
    ("high", "hoch"),
    ("low", "niedrig"),
    ("not driven", "nicht getrieben"),
    ("unknown", "unbekannt"),
    ("pulled up", "nach oben gezogen"),
    ("pulled down", "nach unten gezogen"),
    ("a value", "ein Wert"),
    ("{name} from {from} to {to}", "{name} von {from} bis {to}"),
    ("and {count} more", "und {count} weitere"),
    (
        "from {from} at {a} to {to} at {b}",
        "von {from} bei {a} bis {to} bei {b}",
    ),
    (
        "{from} at {a} leads to {to} at {b}",
        "{from} bei {a} führt zu {to} bei {b}",
    ),
];
