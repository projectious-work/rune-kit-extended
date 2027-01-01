//! The page `feynman`: what happens to particles, as lines that meet.

use rune_kit_extended::model::drawing::FeynmanDiagram;

use super::Shelf;
use super::written::Texts;

/// An electron and a positron become a muon and its antiparticle.
const PAIR: &str = r#"electron in "$e^-$"
positron in "$e^+$"
a vertex
b vertex
muon out "$\mu^-$"
antimuon out "$\mu^+$"

electron -> a momentum "$p_1$"
a -> positron momentum-back "$p_2$"
a -> b photon "$\gamma$" momentum "$p_1 + p_2$"
b -> muon momentum "$k_1$"
antimuon -> b momentum-back "$k_2$"
"#;

/// A muon becomes an electron and two neutrinos.
const MUON: &str = r#"muon in "$\mu^-$"
a vertex
b vertex
nu-muon out "$\nu_\mu$"
electron out "$e^-$"
nu-electron out "$\bar\nu_e$"

muon -> a
a -> nu-muon
a -> b charged-boson "$W^-$"
b -> electron
nu-electron -> b
"#;

/// Two gluons make a Higgs boson through a loop of top quarks, and it becomes two photons.
const HIGGS: &str = r#"g1 in "$g$"
g2 in "$g$"
a vertex
b vertex
c vertex
d vertex blob
y1 out "$\gamma$"
y2 out "$\gamma$"

g1 -> a gluon
g2 -> b gluon
a -> c "$t$"
c -> b "$t$"
b -> a "$t$"
c -> d scalar "$H$"
d -> y1 photon
d -> y2 photon
"#;

/// Two electrons push each other off, and their photon becomes a pair for a moment.
const CLOUD: &str = r#"in1 in "$e^-$"
in2 in "$e^-$"
a vertex
b vertex
c vertex
d vertex
out1 out "$e^-$"
out2 out "$e^-$"

in1 -> a
a -> out1
a -> b photon "$\gamma$"
b -> c "$e^-$"
c -> b "$e^+$"
c -> d photon "$\gamma$"
in2 -> d
d -> out2
"#;

/// What an electron does to itself while a photon meets it: the largest part of its magnetic moment
/// beyond 2.
const MOMENT: &str = r#"light in "$\gamma$"
a vertex
b vertex
c vertex
electron out "$e^-$"
positron out "$e^+$"

light -> a photon momentum "$q$"
positron -> c momentum-back "$p$"
c -> a
a -> b
b -> electron momentum "$p'$"
b -> c photon "$k$"
"#;

/// An electron gives off a photon and takes it back.
const OWN: &str = r#"e1 in "$e^-$"
a vertex
b vertex
e2 out "$e^-$"

e1 -> a momentum "$p$"
a -> b momentum "$p - k$"
a -> b photon "$k$"
b -> e2 momentum "$p$"
"#;

/// Two quarks exchange a gluon, which gives off another one.
const GLUONS: &str = r#"q1 in "$u$"
q2 in "$d$"
a vertex
b vertex
c vertex
q3 out "$u$"
g out "$g$"
q4 out "$d$"

q1 -> a
a -> q3
a -> b gluon "$g$"
b -> g gluon
b -> c gluon "$g$"
q2 -> c
c -> q4
"#;

/// A neutron becomes a proton: one of its quarks changes, the others go on. Each point has a place.
const NEUTRON: &str = r#"d1 in "$d$" at 0, 0
u1 in "$u$" at 0, 0.4
d2 in "$d$" at 0, 0.8
a vertex at 1.3, 0.8
b vertex at 2.1, 1.6
d3 out "$d$" at 3.2, 0
u2 out "$u$" at 3.2, 0.4
u3 out "$u$" at 3.2, 0.8
electron out "$e^-$" at 3.2, 1.35
neutrino out "$\bar\nu_e$" at 3.2, 1.95

d1 -> d3
u1 -> u2
d2 -> a
a -> u3
a -> b charged-boson "$W^-$"
b -> electron
neutrino -> b
"#;

/// The words for all kinds of lines, each with its name.
const KINDS: [(&str, &str); 13] = [
    ("fermion", "Fermion"),
    ("majorana", "Majorana fermion"),
    ("photon", "Photon"),
    ("boson", "Neutral boson"),
    ("charged-boson", "Charged boson"),
    ("gluon", "Gluon"),
    ("scalar", "Scalar"),
    ("charged-scalar", "Charged scalar"),
    ("ghost", "Ghost"),
    ("graviton", "Graviton"),
    ("gaugino", "Gaugino"),
    ("gluino", "Gluino"),
    ("plain", "Any particle"),
];

/// One line of each kind with its name.
fn kinds() -> String {
    let each = KINDS.iter().enumerate().map(|(n, (kind, name))| {
        // Whole hundredths, so that no rounding shows in the text.
        let row = n * 34;
        let row = format!("{}.{:02}", row / 100, row % 100);
        format!(
            "from-{n} in \"{name}\" at 0, {row}\nto-{n} out \"\" at 1.6, {row}\nfrom-{n} -> to-{n} {kind}\n"
        )
    });
    each.collect::<Vec<_>>().join("\n")
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let all = [
        ("Annihilation", "feynman-pair", PAIR),
        ("Muon decay", "feynman-muon", MUON),
        ("Two photons", "feynman-higgs", HIGGS),
        ("Electron cloud", "feynman-cloud", CLOUD),
        ("Vertex correction", "feynman-moment", MOMENT),
        ("Self-energy", "feynman-own", OWN),
        ("Gluons", "feynman-gluons", GLUONS),
        ("Neutron decay", "feynman-neutron", NEUTRON),
        ("Kinds of lines", "feynman-kinds", &kinds()),
    ];
    let mut texts = all.into_iter();
    let page = texts.try_fold(Texts::default(), |page, (name, key, text)| {
        page.with::<FeynmanDiagram>(name, key, text)
    });
    Some(Box::new(page?))
}
