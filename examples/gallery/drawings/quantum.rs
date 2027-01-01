//! The page `quantum-circuits`: well-known quantum circuits.

use rune_kit_extended::model::drawing::QuantumCircuit;

use super::Shelf;
use super::written::Texts;

/// Moves a state to another qubit with a shared pair and two bits.
const TELEPORT: &str = r#"message qubit "$|\psi\rangle$"
alice qubit "$|0\rangle$"
bob qubit "$|0\rangle$" end "$|\psi\rangle$"

h1 gate "$H$" on alice
pair not on bob if alice
join not on alice if message
h2 gate "$H$" on message
m1 measure on message
m2 measure on alice
x gate "$X$" on bob if alice
z gate "$Z$" on bob if message

shared frame "Shared pair" from h1 to pair color 1
bell frame "Bell measurement" from join to m2 color 2
"#;

/// The quantum Fourier transform of three qubits.
const FOURIER: &str = r#"q1 qubit "$|x_1\rangle$"
q2 qubit "$|x_2\rangle$"
q3 qubit "$|x_3\rangle$"

h1 gate "$H$" on q1
r12 gate "$R_2$" on q1 if q2
r13 gate "$R_3$" on q1 if q3
first slice "First qubit"
h2 gate "$H$" on q2
r23 gate "$R_2$" on q2 if q3
second slice "Second qubit"
h3 gate "$H$" on q3
order swap on q1, q3 note "Order"

bracket after q1 to q3 "$\mathrm{QFT}|x\rangle$"
"#;

/// Whether a function of one bit is constant, with a single question.
const DEUTSCH: &str = r#"x qubit "$|0\rangle$"
y qubit "$|1\rangle$"
c bit "$c$" end "$f(0)\oplus f(1)$"

h1 gate "$H$" on x
h2 gate "$H$" on y
oracle gate "$U_f$" on x, y color 1 ports "$x$", "$y$" -> "$x$", "$y\oplus f(x)$"
h3 gate "$H$" on x
rest discard on y
result measure on x into c
"#;

/// Reads the phase that a gate gives to a state, bit by bit.
const PHASE: &str = r#"t1 qubit "$|0\rangle$"
more wires-left-out
t2 qubit "$|0\rangle$"
t3 qubit "$|0\rangle$"
u qubit "$|u\rangle$" end "$|u\rangle$" many "$m$"

h1 gate "$H$" on t1
h2 gate "$H$" on t2
h3 gate "$H$" on t3
u1 gate "$U^{2^0}$" on u if t3
u2 gate "$U^{2^1}$" on u if t2
dots steps-left-out
u3 gate "$U^{2^{t-1}}$" on u if t1
inverse gate "$\mathrm{QFT}^\dagger$" on t1, t2, t3 color 1
m1 measure on t1
m2 measure on t2
m3 measure on t3

bracket before t1 to t3 "$t$ qubits"
bracket after t1 to t3 "$\tilde{\varphi}$"
"#;

/// Finds a flipped bit with two more qubits and turns it back.
const ERRORS: &str = r#"a qubit "$|\psi\rangle$" end "$|\psi\rangle$"
b qubit "$|0\rangle$"
c qubit "$|0\rangle$"
s1 qubit "" later
s2 qubit "" later

e1 not on b if a
e2 not on c if a
noise gate "Noise" on a, b, c bad
p1 prepare "$|0\rangle$" on s1
p2 prepare "$|0\rangle$" on s2
s1a not on s1 if a
s1b not on s1 if b
s2b not on s2 if b
s2c not on s2 if c
m1 measure on s1
m2 measure on s2
xa gate "$X$" on a if s1 if-not s2
xb gate "$X$" on b if s1, s2
xc gate "$X$" on c if s2 if-not s1

encode frame "Encode" from e1 to e2 color 1
find frame "Find the error" from p1 to m2 color 2
mend frame "Turn it back" from xa to xc color 3
"#;

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let all = [
        ("Teleport", "quantum-teleport", TELEPORT),
        ("Fourier", "quantum-fourier", FOURIER),
        ("Deutsch", "quantum-deutsch", DEUTSCH),
        ("Phase", "quantum-phase", PHASE),
        ("Errors", "quantum-errors", ERRORS),
    ];
    let mut texts = all.into_iter();
    let page = texts.try_fold(Texts::default(), |page, (name, key, text)| {
        page.with::<QuantumCircuit>(name, key, text)
    });
    Some(Box::new(page?))
}
