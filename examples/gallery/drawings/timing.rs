//! The page `timing`: signals over time, registers and heads of protocols.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    BitFields, Clock, Field, TimingDiagram, TimingLink, TimingRow, TimingSignal, Tone,
};
use rune_kit_extended::view::graph::DrawingState;

use super::{Action, Sample, Shelf};

/// The handshake as a file in WaveJSON has it.
const HANDSHAKE: &str = "{ signal: [
  { name: 'clk', wave: 'P........' },
  ['Sender',
    { name: 'valid', wave: '01.0.1..0', node: '.a...c...' },
    { name: 'data', wave: 'x3.x.4..x', data: 'D0 D1' },
  ],
  {},
  ['Receiver',
    { name: 'ready', wave: '0.10...10', node: '..b....d.' },
  ]],
  edge: ['a~>b', 'c~>d wait'],
  head: { text: 'Two words with a handshake', tick: 0 },
}";

struct Timing {
    samples: [Sample; 5],
    /// The mode of the bus, from 0 to 3.
    mode: u8,
    register: BitFields,
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let register = register()?;
    let samples = [
        Sample::new("Bus", DrawingState::new("timing-spi", spi(0)?)),
        Sample::new("Memory", DrawingState::new("timing-memory", memory()?)),
        Sample::new(
            "WaveJSON",
            DrawingState::new(
                "timing-wavejson",
                TimingDiagram::from_wavejson(HANDSHAKE).ok()?,
            ),
        ),
        Sample::new(
            "Register",
            DrawingState::new("fields-register", register.clone()),
        ),
        Sample::new("Packet", DrawingState::new("fields-packet", packet()?)),
    ];
    Some(Box::new(Timing {
        samples,
        mode: 0,
        register,
    }))
}

/// One byte on a serial bus in one of its four modes: the first bit of the mode moves the time at which
/// data are read, the second one turns the clock around.
fn spi(mode: u8) -> Option<TimingDiagram> {
    let (late, turned) = (mode & 1 == 1, mode & 2 == 2);
    let idle = |signal: TimingSignal, steps: f32| {
        if turned {
            signal.high(steps)
        } else {
            signal.low(steps)
        }
    };
    let clock = if turned {
        Clock::falling(8)
    } else {
        Clock::rising(8)
    };
    let sck = idle(idle(TimingSignal::new("sck", "SCK"), 1.5).clock(clock), 1.5);
    let word = |id: &str, name: &str, bits: [&str; 8]| {
        let mut signal = TimingSignal::new(id, name).floating(1.0);
        if late {
            signal = signal.unknown(0.5);
        }
        for bit in bits {
            signal = signal.value(bit, 1.0);
        }
        if !late {
            signal = signal.unknown(0.5);
        }
        signal.floating(1.5)
    };
    let rows = vec![
        TimingRow::from(
            TimingSignal::new("cs", "CS")
                .active_low()
                .high(1.0)
                .mark("on")
                .low(8.5)
                .mark("off")
                .high(1.5),
        ),
        sck.into(),
        word(
            "mosi",
            "MOSI",
            ["B7", "B6", "B5", "B4", "B3", "B2", "B1", "B0"],
        )
        .into(),
        word("miso", "MISO", ["1", "0", "1", "1", "0", "0", "1", "0"]).into(),
    ];
    let links = vec![TimingLink::measure("frame", "on", "off").words("one byte")];
    let mut diagram = TimingDiagram::new(rows, links)
        .ok()?
        .title(format!("Mode {mode}"));
    let read = if late { 2.0 } else { 1.5 };
    for bit in 0..8_u8 {
        let words = if bit == 0 { "data are read" } else { "" };
        diagram = diagram.guide(read + f32::from(bit), words);
    }
    Some(diagram)
}

/// Reading from a memory, with the times of its data sheet.
fn memory() -> Option<TimingDiagram> {
    let rows = vec![
        TimingRow::Group("Processor".into()),
        TimingSignal::new("address", "Address")
            .unknown(1.0)
            .mark("address")
            .colored("0x4000", 7.0, Tone::Series(0))
            .unknown(2.0)
            .into(),
        TimingSignal::new("select", "CE")
            .active_low()
            .high(2.0)
            .mark("select")
            .low(5.0)
            .high(3.0)
            .into(),
        TimingSignal::new("output", "OE")
            .active_low()
            .high(3.0)
            .mark("output")
            .low(4.0)
            .mark("release")
            .high(3.0)
            .into(),
        TimingRow::End,
        TimingRow::Group("Memory".into()),
        TimingSignal::new("data", "Data")
            .floating(4.0)
            .unknown(1.0)
            .mark("valid")
            .colored("0xCAFE", 3.0, Tone::Series(2))
            .mark("free")
            .floating(2.0)
            .into(),
        TimingRow::End,
    ];
    let links = vec![
        TimingLink::measure("t-aa", "address", "valid").words("tAA"),
        TimingLink::measure("t-oe", "output", "valid").words("tOE"),
        TimingLink::measure("t-oh", "release", "free"),
        TimingLink::new("cause", "release", "free"),
    ];
    let diagram = TimingDiagram::new(rows, links).ok()?;
    Some(diagram.step(10.0, "ns").title("Reading a word"))
}

/// The control register of a serial port.
fn register() -> Option<BitFields> {
    let fields = vec![
        Field::new("enable", "EN", 1).note("RW").value(1),
        Field::new("receive", "Receive", 1).note("RW").value(0),
        Field::new("transmit", "Transmit", 1).note("RW").value(1),
        Field::new("parity", "Parity", 2).note("RW").value(0),
        Field::new("stop", "Two stop bits", 1).note("RW").value(0),
        Field::reserved("free", 2),
        Field::new("divider", "Clock divider", 8)
            .note("RW")
            .value(0x1A)
            .tone(Tone::Series(0)),
        Field::reserved("free-high", 8),
        Field::new("state", "State", 4)
            .note("R")
            .value(2)
            .tone(Tone::Series(2)),
        Field::new("version", "Version", 4)
            .note("R")
            .value(5)
            .tone(Tone::Series(2)),
    ];
    let register = BitFields::register(16, fields).ok()?;
    Some(register.title("Control register, 32 bits in two rows"))
}

/// The head of a segment of TCP (RFC 9293).
fn packet() -> Option<BitFields> {
    let mut fields = vec![
        Field::new("source", "Source port", 16),
        Field::new("destination", "Destination port", 16),
        Field::new("sequence", "Sequence number", 32),
        Field::new("acknowledgment", "Acknowledgment number", 32),
        Field::new("offset", "Offset", 4),
        Field::reserved("free", 4),
    ];
    for flag in ["CWR", "ECE", "URG", "ACK", "PSH", "RST", "SYN", "FIN"] {
        let field = Field::new(flag.to_lowercase(), flag, 1);
        fields.push(field.tone(Tone::Series(0)));
    }
    fields.extend([
        Field::new("window", "Window", 16),
        Field::new("checksum", "Checksum", 16),
        Field::new("urgent", "Urgent pointer", 16),
        Field::open("options", "Options"),
        Field::open("data", "Data").tone(Tone::Series(2)),
    ]);
    let packet = BitFields::packet(32, fields).ok()?;
    let packet = packet.title("A segment of TCP").offsets();
    packet.group("source", "options", "Head").ok()
}

impl Timing {
    /// Turns the only bit of a field around.
    fn turn(&mut self, id: &str) -> Option<String> {
        const BITS: [&str; 4] = ["enable", "receive", "transmit", "stop"];
        if !BITS.contains(&id) {
            return Some("Only a field with one bit turns around here.".into());
        }
        let field = Id::new(id);
        let value = 1 - self.register.value(&field)?;
        self.register.set_value(&field, value).ok()?;
        self.samples[3].state.set_picture(self.register.clone());
        Some(format!("Set {id} to {value}"))
    }
}

impl Shelf for Timing {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    fn actions(&self, shown: usize) -> Vec<Action> {
        let action = |id: &str, label: &str| Action {
            id: id.into(),
            label: label.into(),
            enabled: true,
        };
        match shown {
            0 => vec![
                action("turn", "Turn the clock"),
                action("shift", "Read at the other edge"),
            ],
            3 => vec![action("enable", "Turn EN")],
            _ => Vec::new(),
        }
    }

    fn act(&mut self, shown: usize, id: &str) -> Option<String> {
        if shown == 3 {
            return self.turn(id);
        }
        self.mode ^= if id == "turn" { 2 } else { 1 };
        self.samples[0].state.set_picture(spi(self.mode)?);
        Some(format!("Mode {}", self.mode))
    }

    fn activated(&mut self, shown: usize, part: &str) -> Option<String> {
        (shown == 3).then(|| self.turn(part)).flatten()
    }
}
