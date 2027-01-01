//! The texts of `model.drawing.proof`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Proof of {words}; statements: {steps}, assumptions: {assumed}",
        "Beweis von {words}; Aussagen: {steps}, Annahmen: {assumed}",
    ),
    ("assumption", "Annahme"),
    ("axiom {rule}", "Axiom {rule}"),
    ("by {rule}", "nach {rule}"),
    ("from {names}", "aus {names}"),
    // What can stand at the caret, the help beside the text, and mistakes.
    (
        "Write a statement, such as: a \"$A$\"",
        "Schreiben Sie eine Aussage, etwa: a \"$A$\"",
    ),
    (
        "Write the names of statements behind from, such as: from a, b",
        "Schreiben Sie hinter from die Namen von Aussagen, etwa: from a, b",
    ),
    (
        "A statement can have a text in quotes, from, by, double, dashed and bare.",
        "Eine Aussage kann einen Text in Anführungszeichen, from, by, double, dashed und bare haben.",
    ),
    (
        "two lines: several steps in one",
        "zwei Linien: mehrere Schritte in einem",
    ),
    ("a step that is left out", "ein ausgelassener Schritt"),
    ("no line above it", "keine Linie darüber"),
    (
        "a statement; a formula stands between $ and $",
        "eine Aussage; eine Formel steht zwischen Dollarzeichen",
    ),
    ("follows from the statement a", "folgt aus der Aussage a"),
    (
        "follows from both, from left to right",
        "folgt aus beiden, von links nach rechts",
    ),
    (
        "the name of the rule, beside the line",
        "der Name der Regel, neben der Linie",
    ),
    (
        "an axiom: a rule, and nothing before it",
        "ein Axiom: eine Regel und nichts davor",
    ),
    (
        "the line above it: double, dashed or bare",
        "die Linie darüber: double, dashed oder bare",
    ),
    ("Too many statements.", "Zu viele Aussagen."),
    (
        "There is a statement with this name already.",
        "Eine Aussage mit diesem Namen gibt es schon.",
    ),
    (
        "There is no statement with this name. Give it a line of its own.",
        "Eine Aussage mit diesem Namen gibt es nicht. Geben Sie ihr eine eigene Zeile.",
    ),
    (
        "Something follows from this statement already. Write it once more with another name.",
        "Aus dieser Aussage folgt schon etwas. Schreiben Sie sie noch einmal mit einem anderen Namen.",
    ),
    (
        "Nothing follows from this statement yet. Name it behind from; only one is the last.",
        "Aus dieser Aussage folgt noch nichts. Nennen Sie sie hinter from; nur eine ist die letzte.",
    ),
    (
        "Too many statements stand above each other.",
        "Zu viele Aussagen stehen übereinander.",
    ),
    (
        "Some statements follow from each other in a circle.",
        "Einige Aussagen folgen im Kreis auseinander.",
    ),
    ("a new statement", "eine neue Aussage"),
    ("not used yet", "noch nicht verwendet"),
    ("one more statement", "noch eine Aussage"),
    ("the name of a rule", "der Name einer Regel"),
    ("the statement in words", "die Aussage in Worten"),
    ("the statement as a formula", "die Aussage als Formel"),
    ("what it follows from", "woraus sie folgt"),
    ("the name of the rule", "der Name der Regel"),
    (
        "Write the name of the rule in quotes, such as: by \"Ax\"",
        "Schreiben Sie den Namen der Regel in Anführungszeichen, etwa: by \"Ax\"",
    ),
];
