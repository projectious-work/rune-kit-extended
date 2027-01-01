//! The German texts of the help for timing diagrams, registers and packets.

pub(super) const GERMAN: super::Texts = &[
    (
        "the signals, from top to bottom",
        "die Signale, von oben nach unten",
    ),
    ("arrows between marks", "Pfeile zwischen Marken"),
    ("what stands above", "was darüber steht"),
    ("what stands below", "was darunter steht"),
    ("settings of the drawing", "Einstellungen der Zeichnung"),
    ("lines through all signals", "Linien durch alle Signale"),
    ("the name of the signal", "der Name des Signals"),
    (
        "its levels, one sign for each step",
        "seine Pegel, ein Zeichen je Schritt",
    ),
    ("the words in its values", "die Worte in seinen Werten"),
    (
        "marks for arrows, one sign for each step",
        "Marken für Pfeile, ein Zeichen je Schritt",
    ),
    ("how long a step is", "wie lang ein Schritt ist"),
    (
        "moves the signal to the left",
        "schiebt das Signal nach links",
    ),
    (
        "it acts while it is low",
        "es wirkt, solange es niedrig ist",
    ),
    ("a signal", "ein Signal"),
    ("a group with a name", "eine Gruppe mit einem Namen"),
    ("an empty row", "eine leere Zeile"),
    ("goes on as before", "geht weiter wie bisher"),
    ("low", "niedrig"),
    ("high", "hoch"),
    ("a clock that begins high", "ein Takt, der hoch beginnt"),
    ("a clock that begins low", "ein Takt, der niedrig beginnt"),
    (
        "a value with a word from data",
        "ein Wert mit einem Wort aus data",
    ),
    (
        "a value in a color, up to 9",
        "ein Wert in einer Farbe, bis 9",
    ),
    ("not driven", "nicht getrieben"),
    ("a clock with arrows", "ein Takt mit Pfeilen"),
    ("high without a slope", "hoch ohne Flanke"),
    ("low without a slope", "niedrig ohne Flanke"),
    ("pulled up", "hochgezogen"),
    ("a curve with an arrow", "eine Kurve mit Pfeil"),
    ("a line with an arrow", "eine Linie mit Pfeil"),
    ("with a step in the middle", "mit einer Stufe in der Mitte"),
    ("with a step at the end", "mit einer Stufe am Ende"),
    ("with a step at the begin", "mit einer Stufe am Anfang"),
    ("a measure", "ein Maß"),
    (
        "a measure between two lines",
        "ein Maß zwischen zwei Strichen",
    ),
    ("the words", "die Worte"),
    (
        "numbers for the lines, from this one",
        "Nummern für die Linien, ab dieser",
    ),
    (
        "numbers for the steps, from this one",
        "Nummern für die Schritte, ab dieser",
    ),
    (
        "how wide a step is, up to 4",
        "wie breit ein Schritt ist, bis 4",
    ),
    ("how much time a step is", "wie viel Zeit ein Schritt ist"),
    ("the unit of that time", "die Einheit dieser Zeit"),
    ("the fields, from bit 0 on", "die Felder, ab Bit 0"),
    (
        "names beside several fields",
        "Namen neben mehreren Feldern",
    ),
    ("how many bits it has", "wie viele Bits es hat"),
    (
        "its name; without one it is reserved",
        "sein Name; ohne einen ist es reserviert",
    ),
    (
        "words below it, or its value",
        "Worte darunter, oder sein Wert",
    ),
    ("its color, from 2 to 7", "seine Farbe, von 2 bis 7"),
    ("a field", "ein Feld"),
    ("bits without a use", "Bits ohne Verwendung"),
    (
        "a field of a packet whose length varies",
        "ein Feld eines Pakets, dessen Länge wechselt",
    ),
    (
        "in how many rows it stands",
        "in wie vielen Zeilen es steht",
    ),
    (
        "how many bits all rows have",
        "wie viele Bits alle Zeilen haben",
    ),
    (
        "a packet with so many bits in a row",
        "ein Paket mit so vielen Bits in einer Zeile",
    ),
    (
        "counts the bytes before each row",
        "zählt die Bytes vor jeder Zeile",
    ),
    ("and one more", "und noch eins"),
    ("the end", "das Ende"),
    ("its value", "sein Wert"),
    ("a diagram", "ein Diagramm"),
    ("no mark here", "hier keine Marke"),
    ("a new mark", "eine neue Marke"),
    ("a mark", "eine Marke"),
    (
        "an arrow between two marks",
        "ein Pfeil zwischen zwei Marken",
    ),
    ("a line with words", "eine Linie mit Worten"),
    ("a register", "ein Register"),
    (
        "a name for the fields 1 to 2",
        "ein Name für die Felder 1 bis 2",
    ),
    (
        "a signal: its name and its levels, one sign for each step",
        "ein Signal: sein Name und seine Pegel, ein Zeichen je Schritt",
    ),
    ("low, high, goes on, low", "niedrig, hoch, weiter, niedrig"),
    (
        "clocks, without and with arrows",
        "Takte, ohne und mit Pfeilen",
    ),
    (
        "a value, whose words stand behind data",
        "ein Wert, dessen Worte hinter data stehen",
    ),
    (
        "signals that belong together",
        "Signale, die zusammengehören",
    ),
    (
        "marks at the steps of a signal",
        "Marken an den Schritten eines Signals",
    ),
    (
        "arrows and measures between marks",
        "Pfeile und Maße zwischen Marken",
    ),
    (
        "a title, and numbers for the steps",
        "ein Titel und Nummern für die Schritte",
    ),
    (
        "a field: its bits, its name and words below it",
        "ein Feld: seine Bits, sein Name und Worte darunter",
    ),
    (
        "words below it, and the value that it holds",
        "Worte darunter und der Wert, den es enthält",
    ),
    ("a color, from 2 to 7", "eine Farbe, von 2 bis 7"),
    (
        "a packet, whose bit 0 stands at the left",
        "ein Paket, dessen Bit 0 links steht",
    ),
    (
        "a name beside the fields 1 to 4",
        "ein Name neben den Feldern 1 bis 4",
    ),
    (
        "The list of signals is missing: signal: [ … ]",
        "Die Liste der Signale fehlt: signal: [ … ]",
    ),
    (
        "The list of fields is missing: reg: [ … ]",
        "Die Liste der Felder fehlt: reg: [ … ]",
    ),
    (
        "A field does not say how many bits it has.",
        "Ein Feld sagt nicht, wie viele Bits es hat.",
    ),
    (
        "A wave has to stand in quotation marks.",
        "Eine Welle muss in Anführungszeichen stehen.",
    ),
    (
        "Something is named that is not there.",
        "Etwas wird genannt, das es nicht gibt.",
    ),
    (
        "A number does not fit: a length is 0, or a value has more bits than its field.",
        "Eine Zahl passt nicht: Eine Länge ist 0, oder ein Wert hat mehr Bits als sein Feld.",
    ),
];
