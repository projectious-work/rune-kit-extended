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
];
