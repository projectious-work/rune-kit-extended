//! What circuits and logic diagrams say to assistive technology and where a part is selected.

/// Makes [`CircuitWords`] from a table with the English and the German text of each field.
macro_rules! words {
    ($($(#[$doc:meta])+ $field:ident: $english:literal, $german:literal;)+) => {
        /// The words of circuits and logic diagrams, in English by default.
        #[derive(Clone, Debug, PartialEq)]
        pub struct CircuitWords {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl CircuitWords {
            /// The English words.
            pub fn english() -> CircuitWords {
                CircuitWords { $($field: $english.into(),)+ }
            }

            /// The German words.
            pub fn german() -> CircuitWords {
                CircuitWords { $($field: $german.into(),)+ }
            }
        }
    };
}

words! {
    /// The number of parts of a drawing.
    parts: "{count} parts", "{count} Bauteile";
    /// The parts that share a wire with this one.
    connected: "connected to {names}", "verbunden mit {names}";
    /// The names of the parts whose signals a part takes.
    takes: "takes {names}", "nimmt {names}";
    /// A value that is known.
    value: "value {value}", "Wert {value}";
    /// A value that the inputs do not decide.
    unknown: "value not known", "Wert nicht bekannt";
    /// A signal from outside.
    input: "Input", "Eingang";
    /// A signal that leaves the circuit.
    output: "Output", "Ausgang";
    /// A box with named inputs and outputs.
    block: "Block", "Baustein";
    /// The gate of [`super::GateKind::And`].
    and: "AND gate", "UND-Gatter";
    /// The gate of [`super::GateKind::Nand`].
    nand: "NAND gate", "NAND-Gatter";
    /// The gate of [`super::GateKind::Or`].
    or: "OR gate", "ODER-Gatter";
    /// The gate of [`super::GateKind::Nor`].
    nor: "NOR gate", "NOR-Gatter";
    /// The gate of [`super::GateKind::Xor`].
    xor: "XOR gate", "XOR-Gatter";
    /// The gate of [`super::GateKind::Xnor`].
    xnor: "XNOR gate", "XNOR-Gatter";
    /// The gate of [`super::GateKind::Not`].
    not: "NOT gate", "NICHT-Gatter";
    /// The gate of [`super::GateKind::Buffer`].
    buffer: "Buffer", "Puffer";
    /// A resistor.
    resistor: "Resistor", "Widerstand";
    /// A fuse.
    fuse: "Fuse", "Sicherung";
    /// A capacitor.
    capacitor: "Capacitor", "Kondensator";
    /// A capacitor whose two sides differ.
    polarized_capacitor: "Polarized capacitor", "Elektrolytkondensator";
    /// A coil.
    inductor: "Inductor", "Spule";
    /// A crystal.
    crystal: "Crystal", "Schwingquarz";
    /// A diode.
    diode: "Diode", "Diode";
    /// A Zener diode.
    zener: "Zener diode", "Z-Diode";
    /// A diode that gives light.
    led: "Light-emitting diode", "Leuchtdiode";
    /// A diode that light changes.
    photodiode: "Photodiode", "Fotodiode";
    /// A source of voltage.
    voltage_source: "Voltage source", "Spannungsquelle";
    /// A source of current.
    current_source: "Current source", "Stromquelle";
    /// A source of alternating voltage.
    ac_source: "AC source", "Wechselspannungsquelle";
    /// A battery.
    battery: "Battery", "Batterie";
    /// A lamp.
    lamp: "Lamp", "Lampe";
    /// A motor.
    motor: "Motor", "Motor";
    /// A generator.
    generator: "Generator", "Generator";
    /// A meter for voltage.
    voltmeter: "Voltmeter", "Spannungsmesser";
    /// A meter for current.
    ammeter: "Ammeter", "Strommesser";
    /// A meter for resistance.
    ohmmeter: "Ohmmeter", "Widerstandsmesser";
    /// A switch that is open until it is used.
    open_switch: "Open switch", "Schließer, offen";
    /// A switch that is closed until it is used.
    closed_switch: "Closed switch", "Öffner, geschlossen";
    /// A switch that is closed only as long as it is pressed.
    push_button: "Push button", "Taster";
    /// The connection to ground.
    ground: "Ground", "Masse";
    /// The connection to a supply.
    supply: "Supply", "Versorgung";
    /// An open end of a wire.
    terminal: "Terminal", "Anschluss";
    /// An NPN transistor.
    npn: "NPN transistor", "NPN-Transistor";
    /// A PNP transistor.
    pnp: "PNP transistor", "PNP-Transistor";
    /// A field-effect transistor with an n channel.
    nmos: "N-channel MOSFET", "N-Kanal-MOSFET";
    /// A field-effect transistor with a p channel.
    pmos: "P-channel MOSFET", "P-Kanal-MOSFET";
    /// An operational amplifier.
    op_amp: "Operational amplifier", "Operationsverstärker";
    /// A transformer.
    transformer: "Transformer", "Transformator";
    /// Something that can be adjusted.
    adjustable: "adjustable", "einstellbar";
}

impl Default for CircuitWords {
    fn default() -> CircuitWords {
        CircuitWords::english()
    }
}

/// The name of a part: its own one, else what it is.
pub(in crate::model::drawing) fn named(name: &str, kind: &str) -> String {
    let own: String = super::write::plain(name).0;
    if own.is_empty() { kind.to_owned() } else { own }
}

/// Joins what there is to say.
pub(in crate::model::drawing) fn said(parts: &[String]) -> String {
    let there = parts.iter().filter(|part| !part.is_empty());
    there.map(String::as_str).collect::<Vec<_>>().join(", ")
}
