//! The page `quantum-circuits`: well-known quantum circuits.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::drawing::{
    QuantumBracket, QuantumCircuit, QuantumFrame, QuantumStep as Step, QuantumWire as Wire, Tone,
};
use rune_kit_extended::view::graph::DrawingState;

use super::{Sample, Shelf};

struct Circuits {
    samples: Vec<Sample>,
}

impl Shelf for Circuits {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }
}

type Made = Result<QuantumCircuit, ModelError>;

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let made: [(&str, &str, Made); 5] = [
        ("Teleport", "quantum-teleport", teleport()),
        ("Fourier", "quantum-fourier", fourier()),
        ("Deutsch", "quantum-deutsch", deutsch()),
        ("Phase", "quantum-phase", estimate()),
        ("Errors", "quantum-errors", errors()),
    ];
    let samples = made.into_iter().map(|(name, key, circuit)| {
        let circuit = circuit.ok()?.formulas();
        Some(Sample::new(name, DrawingState::new(key, circuit)))
    });
    let samples = samples.collect::<Option<Vec<_>>>()?;
    Some(Box::new(Circuits { samples }))
}

const ZERO: &str = r"$|0\rangle$";

/// Moves a state to another qubit with a shared pair and two bits.
fn teleport() -> Made {
    let wires = vec![
        Wire::qubit("message", r"$|\psi\rangle$"),
        Wire::qubit("alice", ZERO),
        Wire::qubit("bob", ZERO).ending(r"$|\psi\rangle$"),
    ];
    let steps = vec![
        Step::gate("h1", "$H$", ["alice"]),
        Step::not("pair", ["bob"]).controlled_by(["alice"]),
        Step::not("join", ["alice"]).controlled_by(["message"]),
        Step::gate("h2", "$H$", ["message"]),
        Step::measure("m1", ["message"]),
        Step::measure("m2", ["alice"]),
        Step::gate("x", "$X$", ["bob"]).controlled_by(["alice"]),
        Step::gate("z", "$Z$", ["bob"]).controlled_by(["message"]),
    ];
    let frames = vec![
        QuantumFrame::new("shared", "Shared pair", "h1", "pair").tone(Tone::Series(0)),
        QuantumFrame::new("bell", "Bell measurement", "join", "m2").tone(Tone::Series(1)),
    ];
    QuantumCircuit::new(wires, steps)?.framed(frames)
}

/// The quantum Fourier transform of three qubits.
fn fourier() -> Made {
    let wires = (1..=3)
        .map(|n| Wire::qubit(format!("q{n}"), format!(r"$|x_{n}\rangle$")))
        .collect();
    let turn = |id: &str, by: usize, on: &str, control: &str| {
        Step::gate(id, format!("$R_{by}$"), [on]).controlled_by([control])
    };
    let steps = vec![
        Step::gate("h1", "$H$", ["q1"]),
        turn("r12", 2, "q1", "q2"),
        turn("r13", 3, "q1", "q3"),
        Step::slice("first", "First qubit"),
        Step::gate("h2", "$H$", ["q2"]),
        turn("r23", 2, "q2", "q3"),
        Step::slice("second", "Second qubit"),
        Step::gate("h3", "$H$", ["q3"]),
        Step::swap("order", "q1", "q3").noted("Order"),
    ];
    let out = QuantumBracket::after(r"$\mathrm{QFT}|x\rangle$", "q1", "q3");
    QuantumCircuit::new(wires, steps)?.bracketed(vec![out])
}

/// Whether a function of one bit is constant, with a single question.
fn deutsch() -> Made {
    let wires = vec![
        Wire::qubit("x", ZERO),
        Wire::qubit("y", r"$|1\rangle$"),
        Wire::bit("c", "$c$").ending(r"$f(0)\oplus f(1)$"),
    ];
    let steps = vec![
        Step::gate("h1", "$H$", ["x"]),
        Step::gate("h2", "$H$", ["y"]),
        Step::gate("oracle", "$U_f$", ["x", "y"])
            .ports(["$x$", "$y$"], ["$x$", r"$y\oplus f(x)$"])
            .tone(Tone::Series(0)),
        Step::gate("h3", "$H$", ["x"]),
        Step::discard("rest", "y"),
        Step::measure("result", ["x"]).into_bit("c"),
    ];
    QuantumCircuit::new(wires, steps)
}

/// Reads the phase that a gate gives to a state, bit by bit.
fn estimate() -> Made {
    let wires = vec![
        Wire::qubit("t1", ZERO),
        Wire::omitted("more"),
        Wire::qubit("t2", ZERO),
        Wire::qubit("t3", ZERO),
        Wire::qubit("u", r"$|u\rangle$")
            .many("$m$")
            .ending(r"$|u\rangle$"),
    ];
    let steps = vec![
        Step::gate("h1", "$H$", ["t1"]),
        Step::gate("h2", "$H$", ["t2"]),
        Step::gate("h3", "$H$", ["t3"]),
        Step::gate("u1", "$U^{2^0}$", ["u"]).controlled_by(["t3"]),
        Step::gate("u2", "$U^{2^1}$", ["u"]).controlled_by(["t2"]),
        Step::omitted("dots"),
        Step::gate("u3", "$U^{2^{t-1}}$", ["u"]).controlled_by(["t1"]),
        Step::gate("inverse", r"$\mathrm{QFT}^\dagger$", ["t1", "t2", "t3"]).tone(Tone::Series(0)),
        Step::measure("m1", ["t1"]),
        Step::measure("m2", ["t2"]),
        Step::measure("m3", ["t3"]),
    ];
    let counted = QuantumBracket::before("$t$ qubits", "t1", "t3");
    let phase = QuantumBracket::after(r"$\tilde{\varphi}$", "t1", "t3");
    QuantumCircuit::new(wires, steps)?.bracketed(vec![counted, phase])
}

/// Finds a flipped bit with two more qubits and turns it back.
fn errors() -> Made {
    let wires = vec![
        Wire::qubit("a", r"$|\psi\rangle$").ending(r"$|\psi\rangle$"),
        Wire::qubit("b", ZERO),
        Wire::qubit("c", ZERO),
        Wire::qubit("s1", "").later(),
        Wire::qubit("s2", "").later(),
    ];
    let cnot = |id: &str, on: &str, control: &str| Step::not(id, [on]).controlled_by([control]);
    let fix = |id: &str, on: &str| Step::gate(id, "$X$", [on]);
    let steps = vec![
        cnot("e1", "b", "a"),
        cnot("e2", "c", "a"),
        Step::gate("noise", "Noise", ["a", "b", "c"]).tone(Tone::Bad),
        Step::prepare("p1", ZERO, "s1"),
        Step::prepare("p2", ZERO, "s2"),
        cnot("s1a", "s1", "a"),
        cnot("s1b", "s1", "b"),
        cnot("s2b", "s2", "b"),
        cnot("s2c", "s2", "c"),
        Step::measure("m1", ["s1"]),
        Step::measure("m2", ["s2"]),
        fix("xa", "a")
            .controlled_by(["s1"])
            .controlled_by_zero(["s2"]),
        fix("xb", "b").controlled_by(["s1", "s2"]),
        fix("xc", "c")
            .controlled_by(["s2"])
            .controlled_by_zero(["s1"]),
    ];
    let frames = vec![
        QuantumFrame::new("encode", "Encode", "e1", "e2").tone(Tone::Series(0)),
        QuantumFrame::new("find", "Find the error", "p1", "m2").tone(Tone::Series(1)),
        QuantumFrame::new("mend", "Turn it back", "xa", "xc").tone(Tone::Series(2)),
    ];
    QuantumCircuit::new(wires, steps)?.framed(frames)
}
