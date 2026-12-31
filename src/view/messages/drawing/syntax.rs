//! The texts of `model.drawing.syntax`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    ("Rules: {count}", "Regeln: {count}"),
    ("exactly these letters", "genau diese Zeichen"),
    ("letters in words", "Zeichen in Worten"),
    ("a rule that is not here", "eine Regel, die hier fehlt"),
    // What can stand at the caret, and the help beside the text.
    ("a rule", "eine Regel"),
    ("a rule that is still missing", "eine Regel, die noch fehlt"),
    ("a new rule", "eine neue Regel"),
    ("what the rule is made of", "woraus die Regel besteht"),
    ("or", "oder"),
    ("the end of the bracket", "das Ende der Klammer"),
    ("the end of the rule", "das Ende der Regel"),
    (
        "a rule: its name, what it is made of, and the end",
        "eine Regel: ihr Name, woraus sie besteht, und das Ende",
    ),
    (
        "a rule: its name and what it is made of",
        "eine Regel: ihr Name und woraus sie besteht",
    ),
    (
        "what the rule of this name says",
        "was die Regel mit diesem Namen sagt",
    ),
    ("one after the other", "eins nach dem anderen"),
    ("one of them", "eins davon"),
    ("may be left out", "darf fehlen"),
    (
        "any number of times, also never",
        "beliebig oft, auch gar nicht",
    ),
    ("once or more", "einmal oder öfter"),
    ("belongs together", "gehört zusammen"),
    (
        "in words, where letters would be too many",
        "in Worten, wo es zu viele Zeichen wären",
    ),
    ("exactly so many times", "genau so oft"),
    ("one of these letters", "eins dieser Zeichen"),
    // Mistakes.
    (
        "Write a rule, such as: digit = \"0\" | \"1\" ;",
        "Schreiben Sie eine Regel, etwa: ziffer = \"0\" | \"1\" ;",
    ),
    (
        "This cannot stand here, or something is missing before it.",
        "Das kann hier nicht stehen, oder davor fehlt etwas.",
    ),
    ("Nothing closes this.", "Das wird nirgends geschlossen."),
    (
        "There is a rule with this name already.",
        "Eine Regel mit diesem Namen gibt es schon.",
    ),
    (
        "Too many brackets stand within each other.",
        "Zu viele Klammern stehen ineinander.",
    ),
    ("This is too long.", "Das ist zu lang."),
    ("These are too many rules.", "Das sind zu viele Regeln."),
];
