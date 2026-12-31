//! The page `feynman`: what happens to particles, as lines that meet.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::drawing::{
    FeynmanDiagram, FeynmanLine, FeynmanVertex, Particle, VertexLook,
};
use rune_kit_extended::view::graph::DrawingState;

use super::{Sample, Shelf};

type Made = Result<FeynmanDiagram, ModelError>;

struct Processes {
    samples: Vec<Sample>,
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let made = [
        ("Annihilation", "feynman-pair", pair()),
        ("Muon decay", "feynman-muon", muon()),
        ("Two photons", "feynman-higgs", higgs()),
        ("Electron cloud", "feynman-cloud", cloud()),
        ("Vertex correction", "feynman-moment", moment()),
        ("Self-energy", "feynman-own", own()),
        ("Gluons", "feynman-gluons", gluons()),
        ("Neutron decay", "feynman-neutron", neutron()),
        ("Kinds of lines", "feynman-kinds", kinds()),
    ];
    let samples = made.into_iter().map(|(name, key, picture)| {
        let picture = picture.ok()?.formulas(true);
        Some(Sample::new(name, DrawingState::new(key, picture)))
    });
    let samples = samples.collect::<Option<Vec<_>>>()?;
    Some(Box::new(Processes { samples }))
}

fn incoming(id: &str, name: &str) -> FeynmanVertex {
    FeynmanVertex::incoming(id, name)
}

fn outgoing(id: &str, name: &str) -> FeynmanVertex {
    FeynmanVertex::outgoing(id, name)
}

/// A line whose identity is made of its ends.
fn line(particle: Particle, from: &str, to: &str) -> FeynmanLine {
    FeynmanLine::new(format!("{from}>{to}"), particle, from, to)
}

fn fermion(from: &str, to: &str) -> FeynmanLine {
    line(Particle::Fermion, from, to)
}

/// An electron and a positron become a muon and its antiparticle.
fn pair() -> Made {
    let vertices = vec![
        incoming("electron", "$e^-$"),
        incoming("positron", "$e^+$"),
        FeynmanVertex::new("a"),
        FeynmanVertex::new("b"),
        outgoing("muon", r"$\mu^-$"),
        outgoing("antimuon", r"$\mu^+$"),
    ];
    let lines = vec![
        fermion("electron", "a").momentum("$p_1$"),
        fermion("a", "positron").momentum_back("$p_2$"),
        line(Particle::Photon, "a", "b")
            .named(r"$\gamma$")
            .momentum("$p_1 + p_2$"),
        fermion("b", "muon").momentum("$k_1$"),
        fermion("antimuon", "b").momentum_back("$k_2$"),
    ];
    FeynmanDiagram::new(vertices, lines)
}

/// A muon becomes an electron and two neutrinos.
fn muon() -> Made {
    let vertices = vec![
        incoming("muon", r"$\mu^-$"),
        FeynmanVertex::new("a"),
        FeynmanVertex::new("b"),
        outgoing("nu-muon", r"$\nu_\mu$"),
        outgoing("electron", "$e^-$"),
        outgoing("nu-electron", r"$\bar\nu_e$"),
    ];
    let lines = vec![
        fermion("muon", "a"),
        fermion("a", "nu-muon"),
        line(Particle::ChargedBoson, "a", "b").named("$W^-$"),
        fermion("b", "electron"),
        fermion("nu-electron", "b"),
    ];
    FeynmanDiagram::new(vertices, lines)
}

/// Two gluons make a Higgs boson through a loop of top quarks, and it becomes two photons.
fn higgs() -> Made {
    let vertices = vec![
        incoming("g1", "$g$"),
        incoming("g2", "$g$"),
        FeynmanVertex::new("a"),
        FeynmanVertex::new("b"),
        FeynmanVertex::new("c"),
        FeynmanVertex::new("d").look(VertexLook::Blob),
        outgoing("y1", r"$\gamma$"),
        outgoing("y2", r"$\gamma$"),
    ];
    let lines = vec![
        line(Particle::Gluon, "g1", "a"),
        line(Particle::Gluon, "g2", "b"),
        fermion("a", "c").named("$t$"),
        fermion("c", "b").named("$t$"),
        fermion("b", "a").named("$t$"),
        line(Particle::Scalar, "c", "d").named("$H$"),
        line(Particle::Photon, "d", "y1"),
        line(Particle::Photon, "d", "y2"),
    ];
    FeynmanDiagram::new(vertices, lines)
}

/// Two electrons push each other off, and their photon becomes a pair for a moment.
fn cloud() -> Made {
    let vertices = vec![
        incoming("in1", "$e^-$"),
        incoming("in2", "$e^-$"),
        FeynmanVertex::new("a"),
        FeynmanVertex::new("b"),
        FeynmanVertex::new("c"),
        FeynmanVertex::new("d"),
        outgoing("out1", "$e^-$"),
        outgoing("out2", "$e^-$"),
    ];
    let lines = vec![
        fermion("in1", "a"),
        fermion("a", "out1"),
        line(Particle::Photon, "a", "b").named(r"$\gamma$"),
        fermion("b", "c").named("$e^-$"),
        fermion("c", "b").named("$e^+$"),
        line(Particle::Photon, "c", "d").named(r"$\gamma$"),
        fermion("in2", "d"),
        fermion("d", "out2"),
    ];
    FeynmanDiagram::new(vertices, lines)
}

/// What an electron does to itself while a photon meets it: the largest part of its magnetic moment
/// beyond 2.
fn moment() -> Made {
    let vertices = vec![
        incoming("light", r"$\gamma$"),
        FeynmanVertex::new("a"),
        FeynmanVertex::new("b"),
        FeynmanVertex::new("c"),
        outgoing("electron", "$e^-$"),
        outgoing("positron", "$e^+$"),
    ];
    let lines = vec![
        line(Particle::Photon, "light", "a").momentum("$q$"),
        fermion("positron", "c").momentum_back("$p$"),
        fermion("c", "a"),
        fermion("a", "b"),
        fermion("b", "electron").momentum("$p'$"),
        line(Particle::Photon, "b", "c").named("$k$"),
    ];
    FeynmanDiagram::new(vertices, lines)
}

/// An electron gives off a photon and takes it back.
fn own() -> Made {
    let vertices = vec![
        incoming("in", "$e^-$"),
        FeynmanVertex::new("a"),
        FeynmanVertex::new("b"),
        outgoing("out", "$e^-$"),
    ];
    let lines = vec![
        fermion("in", "a").momentum("$p$"),
        fermion("a", "b").momentum("$p - k$"),
        FeynmanLine::new("photon", Particle::Photon, "a", "b").named("$k$"),
        fermion("b", "out").momentum("$p$"),
    ];
    FeynmanDiagram::new(vertices, lines)
}

/// Two quarks exchange a gluon, which gives off another one.
fn gluons() -> Made {
    let vertices = vec![
        incoming("q1", "$u$"),
        incoming("q2", "$d$"),
        FeynmanVertex::new("a"),
        FeynmanVertex::new("b"),
        FeynmanVertex::new("c"),
        outgoing("q3", "$u$"),
        outgoing("g", "$g$"),
        outgoing("q4", "$d$"),
    ];
    let lines = vec![
        fermion("q1", "a"),
        fermion("a", "q3"),
        line(Particle::Gluon, "a", "b").named("$g$"),
        line(Particle::Gluon, "b", "g"),
        line(Particle::Gluon, "b", "c").named("$g$"),
        fermion("q2", "c"),
        fermion("c", "q4"),
    ];
    FeynmanDiagram::new(vertices, lines)
}

/// A neutron becomes a proton: one of its quarks changes, the others go on. Each point has a place.
fn neutron() -> Made {
    let vertices = vec![
        incoming("d1", "$d$").at(0.0, 0.0),
        incoming("u1", "$u$").at(0.0, 0.4),
        incoming("d2", "$d$").at(0.0, 0.8),
        FeynmanVertex::new("a").at(1.3, 0.8),
        FeynmanVertex::new("b").at(2.1, 1.6),
        outgoing("d3", "$d$").at(3.2, 0.0),
        outgoing("u2", "$u$").at(3.2, 0.4),
        outgoing("u3", "$u$").at(3.2, 0.8),
        outgoing("electron", "$e^-$").at(3.2, 1.35),
        outgoing("neutrino", r"$\bar\nu_e$").at(3.2, 1.95),
    ];
    let lines = vec![
        fermion("d1", "d3"),
        fermion("u1", "u2"),
        fermion("d2", "a"),
        fermion("a", "u3"),
        line(Particle::ChargedBoson, "a", "b").named("$W^-$"),
        fermion("b", "electron"),
        fermion("neutrino", "b"),
    ];
    FeynmanDiagram::new(vertices, lines)
}

/// One line of each kind with its name.
fn kinds() -> Made {
    let names = [
        "Fermion",
        "Majorana fermion",
        "Photon",
        "Neutral boson",
        "Charged boson",
        "Gluon",
        "Scalar",
        "Charged scalar",
        "Ghost",
        "Graviton",
        "Gaugino",
        "Gluino",
        "Any particle",
    ];
    let (mut vertices, mut lines) = (Vec::new(), Vec::new());
    for (n, (particle, name)) in Particle::ALL.into_iter().zip(names).enumerate() {
        let row = n as f32 * 0.34;
        let [from, to] = ["from", "to"].map(|end| format!("{end}-{n}"));
        vertices.push(incoming(&from, name).at(0.0, row));
        vertices.push(outgoing(&to, "").at(1.6, row));
        lines.push(line(particle, &from, &to));
    }
    FeynmanDiagram::new(vertices, lines)
}

impl Shelf for Processes {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }
}
