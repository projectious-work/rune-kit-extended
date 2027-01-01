//! The texts of `model.drawing.tikz`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "All corners of a path are alike here.",
        "Alle Ecken eines Pfads sind hier gleich.",
    ),
    (
        "Nodes are not turned here.",
        "Knoten werden hier nicht gedreht.",
    ),
    (
        "Only the layer background is known here.",
        "Nur die Ebene background ist hier bekannt.",
    ),
    (
        "A node takes no more labels than 20.",
        "Ein Knoten nimmt nicht mehr als 20 Beschriftungen.",
    ),
    ("This number is too large.", "Diese Zahl ist zu groß."),
    (
        "These macros lie too deep within each other.",
        "Diese Makros liegen zu tief ineinander.",
    ),
    (
        "This letter has no such accent here.",
        "Diesen Akzent gibt es hier bei diesem Buchstaben nicht.",
    ),
    (
        "A node has no place with this name.",
        "Eine Stelle mit diesem Namen hat ein Knoten nicht.",
    ),
    (
        "A path ends with a semicolon.",
        "Ein Pfad endet mit einem Semikolon.",
    ),
    ("Area {number}", "Fläche {number}"),
    (
        "Nodes: {nodes}, lines: {lines}",
        "Knoten: {nodes}, Linien: {lines}",
    ),
    ("left out: {count}", "ausgelassen: {count}"),
    (
        "Loops and scopes lie too deep within each other.",
        "Schleifen und Bereiche liegen zu tief ineinander.",
    ),
    (
        "Nothing begins this environment.",
        "Nichts beginnt diese Umgebung.",
    ),
    (
        "Nothing closes this formula.",
        "Nichts schließt diese Formel.",
    ),
    (
        "Nothing ends this environment.",
        "Nichts beendet diese Umgebung.",
    ),
    (
        "Only a macro without values is known here, such as: \\def\\r{2}",
        "Nur ein Makro ohne Werte ist hier bekannt, etwa: \\def\\r{2}",
    ),
    (
        "Only what stands in the first picture is drawn.",
        "Gezeichnet wird nur, was im ersten Bild steht.",
    ),
    (
        "Places in three dimensions are not known here.",
        "Orte in drei Dimensionen sind hier nicht bekannt.",
    ),
    (
        "Styles with values are not known here.",
        "Stile mit Werten sind hier nicht bekannt.",
    ),
    (
        "Texts are not turned here.",
        "Texte werden hier nicht gedreht.",
    ),
    (
        "The step has to be above 0.",
        "Die Schrittweite muss über 0 liegen.",
    ),
    (
        "There are too many brackets within each other.",
        "Zu viele Klammern liegen ineinander.",
    ),
    (
        "There is no node with this name before this line.",
        "Vor dieser Zeile gibt es keinen Knoten mit diesem Namen.",
    ),
    (
        "These styles lie too deep within each other.",
        "Diese Stile liegen zu tief ineinander.",
    ),
    (
        "This belongs to no command and was left out.",
        "Das gehört zu keinem Befehl und wurde ausgelassen.",
    ),
    ("This code draws too much.", "Dieser Code zeichnet zu viel."),
    (
        "This color is not known here.",
        "Diese Farbe ist hier nicht bekannt.",
    ),
    (
        "This command is not known here and was left out.",
        "Dieser Befehl ist hier nicht bekannt und wurde ausgelassen.",
    ),
    (
        "This environment is not known here and was left out.",
        "Diese Umgebung ist hier nicht bekannt und wurde ausgelassen.",
    ),
    (
        "This function has no value here.",
        "Diese Funktion hat hier keinen Wert.",
    ),
    (
        "This function is not known here.",
        "Diese Funktion ist hier nicht bekannt.",
    ),
    (
        "This function needs two numbers.",
        "Diese Funktion braucht zwei Zahlen.",
    ),
    (
        "This option is not known here and was left out.",
        "Diese Option ist hier nicht bekannt und wurde ausgelassen.",
    ),
    (
        "This part of a path is not known here; the whole path was left out.",
        "Dieser Teil eines Pfads ist hier nicht bekannt; der ganze Pfad wurde ausgelassen.",
    ),
    (
        "This shape is not known here; a rectangle stands for it.",
        "Diese Form ist hier nicht bekannt; ein Rechteck steht dafür.",
    ),
    (
        "This text has too many lines.",
        "Dieser Text hat zu viele Zeilen.",
    ),
    (
        "This way to write a place is not known here.",
        "Diese Schreibweise für einen Ort ist hier nicht bekannt.",
    ),
    (
        "Write a loop as: \\foreach \\x in {1,...,5} { .. }",
        "Schreiben Sie eine Schleife so: \\foreach \\x in {1,...,5} { .. }",
    ),
    (
        "Write a number or a calculation, such as: 2*sin(30)",
        "Schreiben Sie eine Zahl oder eine Rechnung, etwa: 2*sin(30)",
    ),
    (
        "Write a path, such as: \\draw (0,0) -- (2,1);",
        "Schreiben Sie einen Pfad, etwa: \\draw (0,0) -- (2,1);",
    ),
    (
        "Write a place, such as (1,2), (30:2) or the name of a node.",
        "Schreiben Sie einen Ort, etwa (1,2), (30:2) oder den Namen eines Knotens.",
    ),
    (
        "Write it as: (a)!0.5!(b)",
        "Schreiben Sie es so: (a)!0.5!(b)",
    ),
    (
        "Write it as: .. controls (1,1) and (2,1) .. (3,0)",
        "Schreiben Sie es so: .. controls (1,1) and (2,1) .. (3,0)",
    ),
    (
        "Write it as: arc (0:90:1)",
        "Schreiben Sie es so: arc (0:90:1)",
    ),
    ("Write it as: domain=0:5", "Schreiben Sie es so: domain=0:5"),
    (
        "Write the text of the node in braces, such as: {A}",
        "Schreiben Sie den Text des Knotens in geschweifte Klammern, etwa: {A}",
    ),
    (
        "Write two dots and the place where the curve ends.",
        "Schreiben Sie zwei Punkte und den Ort, an dem die Kurve endet.",
    ),
    (
        "a bent line with a text above it",
        "eine gebogene Linie mit einem Text darüber",
    ),
    ("a circle around this place", "ein Kreis um diesen Ort"),
    ("a color of the theme", "eine Farbe des Themes"),
    ("a grid to this corner", "ein Gitter bis zu dieser Ecke"),
    (
        "a line between two places; 1 is a centimeter",
        "eine Linie zwischen zwei Orten; 1 ist ein Zentimeter",
    ),
    ("a line of dots", "eine Linie aus Punkten"),
    ("a line of its own to", "eine eigene Linie nach"),
    ("a line of strokes", "eine Linie aus Strichen"),
    (
        "a line that options can bend",
        "eine Linie, die Optionen biegen können",
    ),
    ("a line", "eine Linie"),
    ("a name for a place", "ein Name für einen Ort"),
    ("a node or a place", "ein Knoten oder ein Ort"),
    (
        "a node with a name and a text",
        "ein Knoten mit einem Namen und einem Text",
    ),
    ("a part of a circle", "ein Teil eines Kreises"),
    (
        "a path that only its options draw",
        "ein Pfad, den nur seine Optionen zeichnen",
    ),
    (
        "a rectangle between two corners",
        "ein Rechteck zwischen zwei Ecken",
    ),
    (
        "a rectangle to this corner",
        "ein Rechteck bis zu dieser Ecke",
    ),
    (
        "a round node with a formula",
        "ein runder Knoten mit einer Formel",
    ),
    ("a straight line to", "eine gerade Linie nach"),
    ("a text on the line", "ein Text an der Linie"),
    (
        "a text, with a name for lines",
        "ein Text, mit einem Namen für Linien",
    ),
    ("a thick line", "eine dicke Linie"),
    ("a very thick line", "eine sehr dicke Linie"),
    ("above another node", "über einem anderen Knoten"),
    ("above this place", "über diesem Ort"),
    (
        "an area in a pale color",
        "eine Fläche in einer blassen Farbe",
    ),
    ("an area with an outline", "eine Fläche mit einem Umriss"),
    ("an area", "eine Fläche"),
    (
        "an arrow; its options stand in square brackets",
        "ein Pfeil; seine Optionen stehen in eckigen Klammern",
    ),
    ("arrows at both ends", "Pfeile an beiden Enden"),
    ("back to where it began", "zurück zum Anfang"),
    ("below another node", "unter einem anderen Knoten"),
    ("below this place", "unter diesem Ort"),
    ("bent to the left", "nach links gebogen"),
    ("bent to the right", "nach rechts gebogen"),
    ("filled with a color", "mit einer Farbe gefüllt"),
    (
        "how far nodes are apart",
        "wie weit Knoten auseinander stehen",
    ),
    (
        "how large a node is at least",
        "wie groß ein Knoten mindestens ist",
    ),
    (
        "how wide a node is at least",
        "wie breit ein Knoten mindestens ist",
    ),
    (
        "how wide the lines of its text are",
        "wie breit die Zeilen seines Textes sind",
    ),
    ("in the middle of the line", "in der Mitte der Linie"),
    ("larger or smaller", "größer oder kleiner"),
    ("options for several paths", "Optionen für mehrere Pfade"),
    ("quiet lines of a grid", "leise Linien eines Gitters"),
    ("styles with a name", "Stile mit einem Namen"),
    (
        "the curve of a function; angles are in degrees",
        "die Kurve einer Funktion; Winkel sind in Grad",
    ),
    ("the same for several values", "dasselbe für mehrere Werte"),
    ("the shape of a node", "die Form eines Knotens"),
    (
        "to the left of another node",
        "links neben einem anderen Knoten",
    ),
    ("to the left of this place", "links neben diesem Ort"),
    (
        "to the right of another node",
        "rechts neben einem anderen Knoten",
    ),
    ("to the right of this place", "rechts neben diesem Ort"),
    (
        "to the side, then up or down",
        "zur Seite, dann nach oben oder unten",
    ),
    (
        "up or down, then to the side",
        "nach oben oder unten, dann zur Seite",
    ),
    (
        "where the lines of its text begin",
        "wo die Zeilen seines Textes beginnen",
    ),
    ("with an outline", "mit einem Umriss"),
    ("with round corners", "mit runden Ecken"),
];
