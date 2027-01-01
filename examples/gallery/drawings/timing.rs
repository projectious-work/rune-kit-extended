//! The page `timing`: signals over time, registers and heads of protocols.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{BitFields, TimingDiagram};
use rune_kit_extended::view::graph::DrawingState;
use rune_kit_extended::view::patterns::SourceDraft;

use super::super::written::{Kind, Written};
use super::{Action, Sample, Shelf, Source};

/// Reading from a memory, with the times of its data sheet.
const MEMORY: &str = "{ signal: [
  ['Processor',
    { name: 'Address', wave: 'x3......x.', data: '0x4000', node: '.a' },
    { name: 'CE', wave: '1.0....1..', activeLow: true },
    { name: 'OE', wave: '1..0...1..', activeLow: true, node: '...b...c' },
  ],
  ['Memory',
    { name: 'Data', wave: 'z...x5..z.', data: '0xCAFE', node: '.....d..e' },
  ]],
  edge: ['a+d tAA', 'b+d tOE', 'c+e', 'c->e'],
  head: { text: 'Reading a word' },
  config: { step: 10, unit: 'ns' },
}";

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

/// The control register of a serial port.
const REGISTER: &str = "{ reg: [
  { bits: 1, name: 'EN', attr: ['RW', 1] },
  { bits: 1, name: 'Receive', attr: ['RW', 0] },
  { bits: 1, name: 'Transmit', attr: ['RW', 1] },
  { bits: 2, name: 'Parity', attr: ['RW', 0] },
  { bits: 1, name: 'Two stop bits', attr: ['RW', 0] },
  { bits: 2 },
  { bits: 8, name: 'Clock divider', attr: ['RW', 0x1A], type: 2 },
  { bits: 8 },
  { bits: 4, name: 'State', attr: ['R', 2], type: 4 },
  { bits: 4, name: 'Version', attr: ['R', 5], type: 4 },
  ],
  head: { text: 'Control register, 32 bits in two rows' },
  config: { lanes: 2 },
}";

/// The head of a segment of TCP (RFC 9293).
const PACKET: &str = "{ reg: [
  { bits: 16, name: 'Source port' },
  { bits: 16, name: 'Destination port' },
  { bits: 32, name: 'Sequence number' },
  { bits: 32, name: 'Acknowledgment number' },
  { bits: 4, name: 'Offset' },
  { bits: 4 },
  { bits: 1, name: 'CWR', type: 2 },
  { bits: 1, name: 'ECE', type: 2 },
  { bits: 1, name: 'URG', type: 2 },
  { bits: 1, name: 'ACK', type: 2 },
  { bits: 1, name: 'PSH', type: 2 },
  { bits: 1, name: 'RST', type: 2 },
  { bits: 1, name: 'SYN', type: 2 },
  { bits: 1, name: 'FIN', type: 2 },
  { bits: 16, name: 'Window' },
  { bits: 16, name: 'Checksum' },
  { bits: 16, name: 'Urgent pointer' },
  { bits: 'open', name: 'Options' },
  { bits: 'open', name: 'Data', type: 4 },
  ],
  groups: [[1, 18, 'Head']],
  head: { text: 'A segment of TCP' },
  config: { packet: 32, offsets: true },
}";

/// Texts with signals.
static WAVES: Kind<TimingDiagram> = Kind {
    label: "Signals in WaveJSON",
    read: |text| {
        let read = TimingDiagram::from_wavejson(text);
        read.map_err(|error| error.mistake(text, &str::to_owned))
    },
    suggest: |text, caret| TimingDiagram::suggest(text, caret, &str::to_owned),
    hints: |_| TimingDiagram::hints(&str::to_owned),
};

/// Texts with the fields of a register or a packet.
static FIELDS: Kind<BitFields> = Kind {
    label: "Fields in WaveJSON",
    read: |text| {
        let read = BitFields::from_wavejson(text);
        read.map_err(|error| error.mistake(text, &str::to_owned))
    },
    suggest: |text, caret| BitFields::suggest(text, caret, &str::to_owned),
    hints: |_| BitFields::hints(&str::to_owned),
};

/// The position of the register among the drawings, and the first of its fields.
const REGISTER_AT: usize = 3;
const ENABLE: &str = "field-1";

struct Timing {
    samples: [Sample; 5],
    waves: [Written<TimingDiagram>; 3],
    fields: [Written<BitFields>; 2],
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let mut waves = [
        Written::new(&WAVES, spi(0)).with_help(),
        Written::new(&WAVES, MEMORY),
        Written::new(&WAVES, HANDSHAKE),
    ];
    let mut fields = [
        Written::new(&FIELDS, REGISTER).with_help(),
        Written::new(&FIELDS, PACKET),
    ];
    let samples = [
        Sample::new("Bus", DrawingState::new("timing-spi", waves[0].read()?)),
        Sample::new(
            "Memory",
            DrawingState::new("timing-memory", waves[1].read()?),
        ),
        Sample::new(
            "Handshake",
            DrawingState::new("timing-wavejson", waves[2].read()?),
        ),
        Sample::new(
            "Register",
            DrawingState::new("fields-register", fields[0].read()?),
        ),
        Sample::new(
            "Packet",
            DrawingState::new("fields-packet", fields[1].read()?),
        ),
    ];
    Some(Box::new(Timing {
        samples,
        waves,
        fields,
    }))
}

/// One byte on a serial bus in one of its four modes: the first bit of the mode moves the time at which
/// data are read, the second one turns the clock around. A step of the text is half a period.
fn spi(mode: u8) -> String {
    let (late, turned) = (mode & 1 == 1, mode & 2 == 2);
    let clock = if turned {
        "1..0101010101010101..."
    } else {
        "0..1010101010101010..."
    };
    let data = if late {
        "z.x=.=.=.=.=.=.=.=.z.."
    } else {
        "z.=.=.=.=.=.=.=.=.xz.."
    };
    let first = if late { 2.0 } else { 1.5 };
    let guides = (1..8).map(|bit: u8| (first + f32::from(bit)).to_string());
    let guides: Vec<_> = guides.collect();
    format!(
        "{{ signal: [
  {{ name: 'CS', period: 0.5, activeLow: true,
    wave: '1.0................1..',
    node: '..a................b' }},
  {{ name: 'SCK', period: 0.5,
    wave: '{clock}' }},
  {{ name: 'MOSI', period: 0.5,
    wave: '{data}',
    data: 'B7 B6 B5 B4 B3 B2 B1 B0' }},
  {{ name: 'MISO', period: 0.5,
    wave: '{data}',
    data: '1 0 1 1 0 0 1 0' }},
  ],
  edge: ['a+b one byte'],
  guides: [[{first}, 'data are read'],
    {}],
  head: {{ text: 'Mode {mode}' }},
}}",
        guides.join(", ")
    )
}

impl Timing {
    /// Turns the only bit of a field around, in the text.
    fn turn(&mut self, id: &str) -> Option<String> {
        let field = Id::new(id);
        let written = &mut self.fields[0];
        let Ok(register) = BitFields::from_wavejson(written.text()) else {
            return Some("Correct the text first".into());
        };
        let name = register.name_of(&field)?.to_owned();
        let fits = |value| BitFields::valued(written.text(), &field, value);
        // A field with room for a two has more than one bit.
        let one = fits(2).is_none();
        let change = register.value(&field).filter(|value| one && *value < 2);
        let change = change.and_then(|value| Some((1 - value, fits(1 - value)?)));
        let Some((value, (place, words))) = change else {
            return Some("Only a field with one bit turns around here.".into());
        };
        written.draft.replace(place, &words);
        self.typed(REGISTER_AT);
        Some(format!("Set {name} to {value}"))
    }

    /// The mode of the bus as the text has it.
    fn mode(&self) -> u8 {
        let is = |mode: &u8| self.waves[0].text() == spi(*mode);
        (0..4).find(is).unwrap_or(0)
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
            REGISTER_AT => vec![action("enable", "Turn EN")],
            _ => Vec::new(),
        }
    }

    fn act(&mut self, shown: usize, id: &str) -> Option<String> {
        if shown == REGISTER_AT {
            return self.turn(ENABLE);
        }
        let mode = self.mode() ^ if id == "turn" { 2 } else { 1 };
        self.waves[0].rewrite(&spi(mode));
        self.typed(0);
        Some(format!("Mode {mode}"))
    }

    fn activated(&mut self, shown: usize, part: &str) -> Option<String> {
        (shown == REGISTER_AT).then(|| self.turn(part)).flatten()
    }

    fn source(&self, shown: usize) -> Option<Source<'_>> {
        Some(match shown {
            0..REGISTER_AT => Source::of(&self.waves[shown]),
            _ => Source::of(&self.fields[shown - REGISTER_AT]),
        })
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        Some(match shown {
            0..REGISTER_AT => &mut self.waves[shown].draft,
            _ => &mut self.fields[shown - REGISTER_AT].draft,
        })
    }

    fn typed(&mut self, shown: usize) -> Option<String> {
        let state = &mut self.samples[shown].state;
        match shown {
            0..REGISTER_AT => state.set_picture(self.waves[shown].read()?),
            _ => state.set_picture(self.fields[shown - REGISTER_AT].read()?),
        }
        Some("Drawn from the text.".into())
    }
}
