//! The texts of `model.drawing.petri`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Places: {places}, transitions: {transitions}, tokens: {tokens}",
        "Stellen: {places}, Transitionen: {transitions}, Marken: {tokens}",
    ),
    ("no token", "keine Marke"),
    ("one token", "eine Marke"),
    ("{count} tokens", "{count} Marken"),
    ("room for {count}", "Platz für {count}"),
    ("can fire", "kann schalten"),
    ("cannot fire", "kann nicht schalten"),
    ("takes from {names}", "nimmt von {names}"),
    ("gives to {names}", "gibt an {names}"),
    ("needs {names} to be empty", "braucht {names} leer"),
    ("{count} from {name}", "{count} von {name}"),
    // What can stand at the caret, the help beside the text, and mistakes.
    (
        "Write a place, such as: place p1 tokens 1",
        "Schreiben Sie eine Stelle, etwa: place p1 tokens 1",
    ),
    (
        "Begin the line with place or transition, or write an arc, such as: p1 -> t1",
        "Beginnen Sie die Zeile mit place oder transition, oder schreiben Sie eine Kante, etwa: p1 -> t1",
    ),
    (
        "Write an arc as: p1 -> t1",
        "Schreiben Sie eine Kante so: p1 -> t1",
    ),
    (
        "Write a transition, such as: transition t1",
        "Schreiben Sie eine Transition, etwa: transition t1",
    ),
    ("a place that holds tokens", "eine Stelle, die Marken hält"),
    (
        "a place with one token at first",
        "eine Stelle, die mit einer Marke beginnt",
    ),
    (
        "a place that takes at most two tokens",
        "eine Stelle, die höchstens zwei Marken nimmt",
    ),
    (
        "takes tokens and gives others",
        "nimmt Marken und gibt andere",
    ),
    (
        "the transition takes a token from here",
        "die Transition nimmt hier eine Marke",
    ),
    (
        "the transition gives two tokens",
        "die Transition gibt zwei Marken",
    ),
    (
        "it fires only while this place is empty",
        "sie schaltet nur, solange diese Stelle leer ist",
    ),
    ("Too many arcs.", "Zu viele Kanten."),
    (
        "Too many places and transitions.",
        "Zu viele Stellen und Transitionen.",
    ),
    (
        "There is a place or a transition with this name already.",
        "Eine Stelle oder Transition mit diesem Namen gibt es schon.",
    ),
    (
        "There is no place or transition with this name.",
        "Eine Stelle oder Transition mit diesem Namen gibt es nicht.",
    ),
    (
        "An arc leads from a place to a transition, or from a transition to a place.",
        "Eine Kante führt von einer Stelle zu einer Transition oder von einer Transition zu einer Stelle.",
    ),
    (
        "Only an arc from a place to a transition can block.",
        "Nur eine Kante von einer Stelle zu einer Transition kann sperren.",
    ),
    ("an arc", "eine Kante"),
    ("an arc from this place", "eine Kante von dieser Stelle"),
    (
        "an arc from this transition",
        "eine Kante von dieser Transition",
    ),
    ("a place", "eine Stelle"),
    ("a transition", "eine Transition"),
    ("more than one token", "mehr als eine Marke"),
    ("a new place", "eine neue Stelle"),
    ("a new transition", "eine neue Transition"),
    ("the name that it shows", "der Name, der daran steht"),
    ("how many it has at first", "wie viele sie am Anfang hat"),
    ("how many it takes at most", "wie viele sie höchstens nimmt"),
    (
        "A place can have a text in quotes, tokens, room and at.",
        "Eine Stelle kann einen Text in Anführungszeichen, tokens, room und at haben.",
    ),
    (
        "It has more tokens than there is room for.",
        "Sie hat mehr Marken, als sie Platz bietet.",
    ),
    (
        "A transition can have a text in quotes and at.",
        "Eine Transition kann einen Text in Anführungszeichen und at haben.",
    ),
    (
        "Behind an arc stand only : with a number, and blocks.",
        "Hinter einer Kante stehen nur : mit einer Zahl und blocks.",
    ),
];
