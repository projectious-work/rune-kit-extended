//! The texts of `model.drawing.automaton`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "States: {states}, transitions: {transitions}",
        "Zustände: {states}, Übergänge: {transitions}",
    ),
    ("start", "Startzustand"),
    ("accepting", "Endzustand"),
    ("active", "aktiv"),
    ("no transition leaves it", "kein Übergang führt weiter"),
    ("{label} leads to {name}", "{label} führt zu {name}"),
    ("{from} to {to}", "{from} zu {to}"),
    // What can stand at the caret, and the help beside the text.
    ("a state", "ein Zustand"),
    ("a new state", "ein neuer Zustand"),
    (
        "a transition from this state",
        "ein Übergang aus diesem Zustand",
    ),
    (
        "a transition to another state",
        "ein Übergang in einen anderen Zustand",
    ),
    ("the symbols", "die Zeichen"),
    ("one more symbol", "noch ein Zeichen"),
    ("the text that it shows", "der Text, den er zeigt"),
    ("a run begins here", "hier beginnt ein Lauf"),
    (
        "a word that ends here is accepted",
        "ein Wort, das hier endet, wird angenommen",
    ),
    ("its column and row", "seine Spalte und Zeile"),
    (
        "its column and row; or drag it in the drawing",
        "seine Spalte und Zeile; oder ihn in der Zeichnung ziehen",
    ),
    ("a state with this name", "ein Zustand mit diesem Namen"),
    (
        "a state that shows another text",
        "ein Zustand, der einen anderen Text zeigt",
    ),
    (
        "a transition for these symbols",
        "ein Übergang für diese Zeichen",
    ),
    ("only for the reader", "nur für den Leser"),
    // Mistakes.
    (
        "Write a state, such as: q0 start",
        "Schreiben Sie einen Zustand, etwa: q0 start",
    ),
    ("This text is too long.", "Dieser Text ist zu lang."),
    (
        "Nothing closes this quote.",
        "Dieses Anführungszeichen wird nicht geschlossen.",
    ),
    ("Too many states.", "Zu viele Zustände."),
    ("Too many transitions.", "Zu viele Übergänge."),
    (
        "There is a state with this name already.",
        "Einen Zustand mit diesem Namen gibt es schon.",
    ),
    (
        "This state has a place already.",
        "Dieser Zustand hat schon einen Ort.",
    ),
    (
        "There is no state with this name. Give it a line of its own.",
        "Einen Zustand mit diesem Namen gibt es nicht. Geben Sie ihm eine eigene Zeile.",
    ),
    ("This cannot be drawn.", "Das lässt sich nicht zeichnen."),
    (
        "Write a number from -1000 to 1000.",
        "Schreiben Sie eine Zahl von -1000 bis 1000.",
    ),
    (
        "Write a column and a row, such as: at 1, 0",
        "Schreiben Sie Spalte und Zeile, etwa: at 1, 0",
    ),
    (
        "A state can have a text in quotes, start, accepting and at.",
        "Ein Zustand kann einen Text in Anführungszeichen, start, accepting und at haben.",
    ),
    (
        "Write a transition as: q0 -> q1: a, b",
        "Schreiben Sie einen Übergang so: q0 -> q1: a, b",
    ),
    (
        "Write the symbols behind a colon, such as: a, b",
        "Schreiben Sie die Zeichen hinter einen Doppelpunkt, etwa: a, b",
    ),
];
