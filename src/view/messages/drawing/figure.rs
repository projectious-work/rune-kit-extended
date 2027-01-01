//! The texts of `model.drawing.figure`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Points: {points}, lines and measures: {marks}",
        "Punkte: {points}, Linien und Maße: {marks}",
    ),
    ("curve", "Kurve"),
    // What can stand at the caret, the help beside the text, and mistakes.
    (
        "Write a point, such as: A at 0, 0",
        "Schreiben Sie einen Punkt, etwa: A at 0, 0",
    ),
    (
        "Write where this point is, such as: at 1, 2",
        "Schreiben Sie, wo dieser Punkt liegt, etwa: at 1, 2",
    ),
    ("a point at a place", "ein Punkt an einer Stelle"),
    (
        "Write numbers: how far to the right and how far upwards.",
        "Schreiben Sie Zahlen: wie weit nach rechts und wie weit nach oben.",
    ),
    ("with a dot", "mit einem Punktzeichen"),
    (
        "a point on a line; 0.5 is the middle",
        "ein Punkt auf einer Linie; 0.5 ist die Mitte",
    ),
    (
        "Write a comma and the next point.",
        "Schreiben Sie ein Komma und den nächsten Punkt.",
    ),
    ("Write a number.", "Schreiben Sie eine Zahl."),
    (
        "a point turned about another one, in degrees",
        "ein Punkt, der um einen anderen gedreht ist, in Grad",
    ),
    ("the point that stays", "der Punkt, der bleibt"),
    (
        "Write about and the point that stays, such as: A about B 60",
        "Schreiben Sie about und den Punkt, der bleibt, etwa: A about B 60",
    ),
    (
        "where a line is nearest to a point",
        "wo eine Linie einem Punkt am nächsten ist",
    ),
    ("the line", "die Linie"),
    (
        "Write on and two points of the line, such as: C on A, B",
        "Schreiben Sie on und zwei Punkte der Linie, etwa: C on A, B",
    ),
    ("where two lines cross", "wo sich zwei Linien schneiden"),
    ("the other two points", "die anderen beiden Punkte"),
    (
        "Write and with two more points, such as: A, B and C, D",
        "Schreiben Sie and mit zwei weiteren Punkten, etwa: A, B and C, D",
    ),
    (
        "where a line leaves a circle: center and a point on it, and the line",
        "wo eine Linie einen Kreis verlässt: Mittelpunkt und ein Punkt darauf, dann die Linie",
    ),
    (
        "where two circles cross: each by center and a point on it",
        "wo sich zwei Kreise schneiden: je Mittelpunkt und ein Punkt darauf",
    ),
    (
        "a line between two points",
        "eine Linie zwischen zwei Punkten",
    ),
    (
        "quieter, for a line that only helps",
        "zurückhaltend, für eine Hilfslinie",
    ),
    ("with dashes", "gestrichelt"),
    (
        "the text stands at the other side",
        "der Text steht auf der anderen Seite",
    ),
    (
        "a line through two points and beyond",
        "eine Linie durch zwei Punkte und darüber hinaus",
    ),
    ("an arrow", "ein Pfeil"),
    (
        "a closed line through points",
        "eine geschlossene Linie durch Punkte",
    ),
    ("filled lightly", "leicht gefüllt"),
    (
        "a circle: center and a point on it",
        "ein Kreis: Mittelpunkt und ein Punkt darauf",
    ),
    (
        "a part of a circle: center, start, direction of the end",
        "ein Kreisbogen: Mittelpunkt, Anfang, Richtung des Endes",
    ),
    (
        "an angle at the second of three points",
        "ein Winkel am zweiten von drei Punkten",
    ),
    (
        "strokes for lines of the same length",
        "Striche für gleich lange Linien",
    ),
    ("how many strokes", "wie viele Striche"),
    (
        "Write how many strokes, from 1 to 4.",
        "Schreiben Sie, wie viele Striche, von 1 bis 4.",
    ),
    (
        "the length between two points",
        "die Länge zwischen zwei Punkten",
    ),
    ("a brace with a text", "eine Klammer mit einem Text"),
    (
        "the curve of a formula, such as: x^2 - 1 from -2 to 2",
        "die Kurve einer Formel, etwa: x^2 - 1 from -2 to 2",
    ),
    (
        "Write from and two numbers, such as: from -2 to 2",
        "Schreiben Sie from und zwei Zahlen, etwa: from -2 to 2",
    ),
    ("where it ends", "wo sie endet"),
    (
        "Write to and a larger number, such as: -3 to 5",
        "Schreiben Sie to und eine größere Zahl, etwa: -3 to 5",
    ),
    ("a line through places", "eine Linie durch Stellen"),
    (
        "axes: from and to, first to the right, then upwards",
        "Achsen: von und bis, zuerst nach rechts, dann nach oben",
    ),
    ("the axis that goes upwards", "die Achse nach oben"),
    (
        "Write a comma and the other axis, such as: -3 to 3, -2 to 2",
        "Schreiben Sie ein Komma und die andere Achse, etwa: -3 to 3, -2 to 2",
    ),
    ("squares behind the figure", "Kästchen hinter der Figur"),
    ("the names at the arrows", "die Namen an den Pfeilen"),
    ("the name at the other arrow", "der Name am anderen Pfeil"),
    (
        "Write two names, such as: names x, y",
        "Schreiben Sie zwei Namen, etwa: names x, y",
    ),
    (
        "how many points a step of 1 takes",
        "wie viele Bildpunkte ein Schritt von 1 hat",
    ),
    (
        "Write how many points a step of 1 takes, such as: scale 48",
        "Schreiben Sie, wie viele Bildpunkte ein Schritt von 1 hat, etwa: scale 48",
    ),
    ("another scale upwards", "ein anderer Maßstab nach oben"),
    ("what lengths are counted in", "worin Längen gezählt werden"),
    (
        "There are too many lines and measures.",
        "Es sind zu viele Linien und Maße.",
    ),
    (
        "The curves have too many points.",
        "Die Kurven haben zu viele Punkte.",
    ),
    (
        "The formulas are too long together.",
        "Die Formeln sind zusammen zu lang.",
    ),
    (
        "This point needs others that stand above it.",
        "Dieser Punkt braucht andere, die über ihm stehen.",
    ),
    (
        "This point has no place: the lines or circles do not meet, or they need two different points.",
        "Dieser Punkt hat keinen Ort: Die Linien oder Kreise treffen sich nicht, oder sie brauchen zwei verschiedene Punkte.",
    ),
    (
        "This point is too far away.",
        "Dieser Punkt ist zu weit weg.",
    ),
    (
        "Two of these points stand in one place.",
        "Zwei dieser Punkte liegen an derselben Stelle.",
    ),
    ("A curve needs a point.", "Eine Kurve braucht einen Punkt."),
    (
        "The formula has no value here.",
        "Die Formel hat hier keinen Wert.",
    ),
    (
        "A curve goes from a smaller to a larger number.",
        "Eine Kurve geht von einer kleineren zu einer größeren Zahl.",
    ),
    (
        "An axis goes from a smaller to a larger number.",
        "Eine Achse geht von einer kleineren zu einer größeren Zahl.",
    ),
    (
        "Circles, angles and lengths need the same scale in both directions.",
        "Kreise, Winkel und Längen brauchen in beiden Richtungen denselben Maßstab.",
    ),
    (
        "This is too wide. A smaller scale helps, such as: scale 10",
        "Das ist zu breit. Ein kleinerer Maßstab hilft, etwa: scale 10",
    ),
    (
        "a point: to the right, upwards",
        "ein Punkt: nach rechts, nach oben",
    ),
    (
        "with another name and a dot",
        "mit einem anderen Namen und einem Punktzeichen",
    ),
    (
        "where two lines cross; circles and on-circle work alike",
        "wo sich zwei Linien schneiden; circles und on-circle gehen genauso",
    ),
    (
        "a line; arrow, line and circle are written alike",
        "eine Linie; arrow, line und circle schreibt man genauso",
    ),
    (
        "the angle at the second point, with its size",
        "der Winkel am zweiten Punkt, mit seiner Größe",
    ),
    ("the curve of a formula", "die Kurve einer Formel"),
    (
        "axes with squares behind the figure",
        "Achsen mit Kästchen hinter der Figur",
    ),
    ("This formula is too long.", "Diese Formel ist zu lang."),
    (
        "This sign cannot stand here in a formula.",
        "Dieses Zeichen kann in einer Formel hier nicht stehen.",
    ),
    (
        "A formula knows x, pi, e and functions such as sin(x).",
        "Eine Formel kennt x, pi, e und Funktionen wie sin(x).",
    ),
    (
        "A closing parenthesis is missing.",
        "Eine schließende Klammer fehlt.",
    ),
    (
        "Write what the function takes in parentheses, such as: sin(x)",
        "Schreiben Sie in Klammern, was die Funktion bekommt, etwa: sin(x)",
    ),
    (
        "The formula goes on here.",
        "Hier geht die Formel noch weiter.",
    ),
];
