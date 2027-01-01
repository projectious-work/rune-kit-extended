//! The texts of `model.drawing.feynman`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Incoming: {incoming}, outgoing: {outgoing}, vertices: {vertices}, loops: {loops}",
        "Einlaufend: {incoming}, auslaufend: {outgoing}, Vertizes: {vertices}, Schleifen: {loops}",
    ),
    (
        "Incoming particle {number}",
        "Einlaufendes Teilchen {number}",
    ),
    (
        "Outgoing particle {number}",
        "Auslaufendes Teilchen {number}",
    ),
    ("Vertex {number}", "{number}. Vertex"),
    ("Line {number}", "Linie {number}"),
    ("joins {names}", "verbindet {names}"),
    ("comes in, to {name}", "läuft ein, zu {name}"),
    ("goes out, from {name}", "läuft aus, von {name}"),
    (
        "momentum {name} toward {to}",
        "Impuls {name} in Richtung {to}",
    ),
    (
        "fermion from {from} to {to}",
        "Fermion von {from} nach {to}",
    ),
    (
        "Majorana fermion between {from} and {to}",
        "Majorana-Fermion zwischen {from} und {to}",
    ),
    (
        "photon between {from} and {to}",
        "Photon zwischen {from} und {to}",
    ),
    (
        "boson between {from} and {to}",
        "Boson zwischen {from} und {to}",
    ),
    (
        "charged boson from {from} to {to}",
        "geladenes Boson von {from} nach {to}",
    ),
    (
        "gluon between {from} and {to}",
        "Gluon zwischen {from} und {to}",
    ),
    (
        "scalar between {from} and {to}",
        "Skalar zwischen {from} und {to}",
    ),
    (
        "charged scalar from {from} to {to}",
        "geladener Skalar von {from} nach {to}",
    ),
    ("ghost from {from} to {to}", "Geist von {from} nach {to}"),
    (
        "graviton between {from} and {to}",
        "Graviton zwischen {from} und {to}",
    ),
    (
        "gaugino between {from} and {to}",
        "Gaugino zwischen {from} und {to}",
    ),
    (
        "gluino between {from} and {to}",
        "Gluino zwischen {from} und {to}",
    ),
    (
        "line between {from} and {to}",
        "Linie zwischen {from} und {to}",
    ),
    // What can stand at the caret, the help beside the text, and mistakes.
    (
        "Write a point, such as: a vertex",
        "Schreiben Sie einen Punkt, etwa: a vertex",
    ),
    (
        "Write in, out or vertex for a new point, or an arrow for a particle.",
        "Schreiben Sie in, out oder vertex für einen neuen Punkt oder einen Pfeil für ein Teilchen.",
    ),
    ("a particle that comes in", "ein Teilchen, das hereinkommt"),
    (
        "Write numbers from -100 to 100: a column and a row.",
        "Schreiben Sie Zahlen von -100 bis 100: eine Spalte und eine Zeile.",
    ),
    ("a dot", "ein Punkt"),
    ("nothing but the lines", "nur die Linien"),
    ("a small square", "ein kleines Quadrat"),
    ("a circle with a cross", "ein Kreis mit einem Kreuz"),
    (
        "a large circle for what is not drawn in detail",
        "ein großer Kreis für alles, was nicht einzeln gezeichnet ist",
    ),
    ("a particle that goes out", "ein Teilchen, das hinausgeht"),
    (
        "a point where particles meet",
        "ein Punkt, an dem sich Teilchen treffen",
    ),
    (
        "a particle to another point",
        "ein Teilchen zu einem anderen Punkt",
    ),
    (
        "matter, such as an electron: an arrow",
        "Materie, etwa ein Elektron: ein Pfeil",
    ),
    (
        "its own antiparticle: two arrows",
        "sein eigenes Antiteilchen: zwei Pfeile",
    ),
    ("light: a wave", "Licht: eine Welle"),
    (
        "a boson without a charge: a wave",
        "ein Boson ohne Ladung: eine Welle",
    ),
    (
        "a boson with a charge: a wave with an arrow",
        "ein Boson mit Ladung: eine Welle mit einem Pfeil",
    ),
    ("a gluon: a coil", "ein Gluon: eine Spirale"),
    (
        "a particle without spin: a dashed line",
        "ein Teilchen ohne Spin: eine gestrichelte Linie",
    ),
    (
        "one with a charge: a dashed line with an arrow",
        "eines mit Ladung: eine gestrichelte Linie mit einem Pfeil",
    ),
    (
        "a ghost: a dotted line with an arrow",
        "ein Geist: eine gepunktete Linie mit einem Pfeil",
    ),
    (
        "a graviton: a double wave",
        "ein Graviton: eine doppelte Welle",
    ),
    (
        "the partner of a boson: a wave with a line",
        "der Partner eines Bosons: eine Welle mit einer Linie",
    ),
    (
        "the partner of a gluon: a coil with a line",
        "der Partner eines Gluons: eine Spirale mit einer Linie",
    ),
    (
        "a line that says nothing about its kind",
        "eine Linie, die nichts über die Art sagt",
    ),
    (
        "an arrow beside it, with its name",
        "ein Pfeil daneben, mit seinem Namen",
    ),
    (
        "an arrow the other way, with its name",
        "ein Pfeil in die andere Richtung, mit seinem Namen",
    ),
    (
        "how far it bends to the left, in degrees",
        "wie weit sie sich nach links biegt, in Grad",
    ),
    (
        "Write degrees, such as: bend 40",
        "Schreiben Sie Grad, etwa: bend 40",
    ),
    ("stronger than the others", "kräftiger als die anderen"),
    (
        "a name of its own for the application",
        "ein eigener Name für die Anwendung",
    ),
    (
        "There are too many particles.",
        "Es sind zu viele Teilchen.",
    ),
    (
        "What comes in or goes out needs exactly one line with an arrow.",
        "Was hereinkommt oder hinausgeht, braucht genau eine Zeile mit einem Pfeil.",
    ),
    (
        "a particle that comes in, with its name",
        "ein Teilchen, das hereinkommt, mit seinem Namen",
    ),
    (
        "a point with another look: bare, square, crossed or blob",
        "ein Punkt, der anders aussieht: bare, square, crossed oder blob",
    ),
    (
        "a particle from one point to another, with an arrow",
        "ein Teilchen von einem Punkt zum anderen, mit einem Pfeil",
    ),
    (
        "a wave with a name; gluon, scalar and others look different",
        "eine Welle mit einem Namen; gluon, scalar und andere sehen anders aus",
    ),
    (
        "with an arrow for the momentum",
        "mit einem Pfeil für den Impuls",
    ),
    (
        "bends to the left; a minus to the right",
        "biegt sich nach links; mit einem Minus nach rechts",
    ),
    (
        "its column and row; with one for all points nothing is arranged",
        "seine Spalte und Zeile; haben alle Punkte eine, wird nichts angeordnet",
    ),
];
