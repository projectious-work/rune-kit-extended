//! Bit fields: how a register or the head of a protocol is divided (`drawings`).

mod draw;

use std::collections::BTreeSet;
use std::ops::Range;

use super::loose::{Loose, WaveError, WaveFault, read};
use super::sketch::Tone;
use crate::model::base::{Id, ModelError};

/// The most fields of one diagram.
pub const MOST_FIELDS: usize = 300;
/// The most bits of all fields together.
pub const MOST_BITS: u32 = 1_048_576;
/// The most bits of a row.
pub const MOST_WIDTH: u32 = 128;

/// Up to here a number with a point or an exponent is exact.
const EXACT: f64 = 9_007_199_254_740_992.0;

/// How many bits a field has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Long {
    Bits(u32),
    /// So many as there are data.
    Open,
}

/// A field of a [`BitFields`].
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    id: Id,
    name: String,
    long: Long,
    note: String,
    value: Option<u64>,
    tone: Option<Tone>,
    reserved: bool,
}

impl Field {
    /// A field with a name and so many bits.
    pub fn new(id: impl Into<String>, name: impl Into<String>, bits: u32) -> Field {
        Field {
            id: Id::new(id),
            name: name.into(),
            long: Long::Bits(bits),
            note: String::new(),
            value: None,
            tone: None,
            reserved: false,
        }
    }

    /// Bits without a use, shown in gray.
    pub fn reserved(id: impl Into<String>, bits: u32) -> Field {
        Field {
            reserved: true,
            ..Field::new(id, "", bits)
        }
    }

    /// A field of a packet whose length varies, such as its data. It takes the rest of its row, or a
    /// whole one, and what follows begins with a new row.
    pub fn open(id: impl Into<String>, name: impl Into<String>) -> Field {
        Field {
            long: Long::Open,
            ..Field::new(id, name, 0)
        }
    }

    /// A few words below the name, such as who may write the field.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Field {
        self.note = note.into();
        self
    }

    /// The bits that it holds, shown one by one.
    #[must_use]
    pub fn value(mut self, value: u64) -> Field {
        self.value = Some(value);
        self
    }

    /// The color of its area, such as one for each kind of field.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Field {
        self.tone = Some(tone);
        self
    }
}

/// Fields that share a name at the side.
#[derive(Clone, Debug, PartialEq)]
struct Group {
    /// The positions of its first and of its last field.
    fields: [usize; 2],
    name: String,
}

/// The fields of a register or of a packet, bit by bit.
#[derive(Clone, Debug, PartialEq)]
pub struct BitFields {
    fields: Vec<Field>,
    /// The first bit of each field and the one after its last; open fields end their row.
    places: Vec<[u32; 2]>,
    width: u32,
    packet: bool,
    offsets: bool,
    groups: Vec<Group>,
    title: String,
}

impl BitFields {
    /// A register, with its fields from bit 0 upwards and so many bits in a row. Bit 0 stands at the
    /// right, and the numbers of the bits stand above the ends of each field.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above one of the limits, [`ModelError::DuplicateId`] for an
    /// identity that two fields have, and [`ModelError::InvalidDomain`] for a row or a field without
    /// bits, a value that does not fit its field, and an open field.
    pub fn register(width: u32, fields: Vec<Field>) -> Result<BitFields, ModelError> {
        if fields.iter().any(|f| f.long == Long::Open) {
            return Err(ModelError::InvalidDomain);
        }
        BitFields::check(width, fields, false)
    }

    /// The head of a packet or a file, with its fields in the order in which they are sent and so many
    /// bits in a row. Bit 0 stands at the left, and one scale stands above all rows.
    ///
    /// # Errors
    ///
    /// Those of [`BitFields::register`]; an open field is allowed.
    pub fn packet(width: u32, fields: Vec<Field>) -> Result<BitFields, ModelError> {
        BitFields::check(width, fields, true)
    }

    fn check(width: u32, fields: Vec<Field>, packet: bool) -> Result<BitFields, ModelError> {
        if fields.len() > MOST_FIELDS {
            return Err(ModelError::LimitExceeded { limit: "fields" });
        }
        if width > MOST_WIDTH {
            return Err(ModelError::LimitExceeded { limit: "width" });
        }
        if width == 0 {
            return Err(ModelError::InvalidDomain);
        }
        let mut ids = BTreeSet::new();
        let mut places = Vec::with_capacity(fields.len());
        let mut from = 0_u32;
        for field in &fields {
            if !ids.insert(&field.id) {
                let id = field.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
            let bits = match field.long {
                Long::Bits(bits) => bits,
                Long::Open => width - from % width,
            };
            let fits = |v: u64| bits >= 64 || v >> bits == 0;
            if bits == 0 || !field.value.is_none_or(fits) {
                return Err(ModelError::InvalidDomain);
            }
            let to = from.saturating_add(bits);
            if to > MOST_BITS {
                return Err(ModelError::LimitExceeded { limit: "bits" });
            }
            places.push([from, to]);
            from = to;
        }
        Ok(BitFields {
            fields,
            places,
            width,
            packet,
            offsets: false,
            groups: Vec::new(),
            title: String::new(),
        })
    }

    /// Reads a register in the notation that WaveDrom has for it, such as
    /// `{reg: [{bits: 7, name: 'opcode'}, ..]}`. The fields get the identities `field-1`,
    /// `field-2` and so on; one without a name is reserved.
    ///
    /// Some names are read that WaveDrom does not know: `head: { text: 'Title' }`, and for a packet
    /// `config: { packet: 32 }` with the bits of a row, `offsets: true` beside it, `bits: 'open'` for a field
    /// whose length varies, and `groups: [[1, 4, 'Head']]` with the numbers of the first and the last field.
    ///
    /// # Errors
    ///
    /// A [`WaveError`] with the place where the text cannot be read, or with the fault of its data.
    pub fn from_wavejson(text: &str) -> Result<BitFields, WaveError> {
        let root = read(text)?;
        let all = root.get("reg").and_then(Loose::list);
        let all = all.ok_or(WaveFault::Missing("reg"))?;
        let mut fields = Vec::new();
        for (at, one) in all.iter().enumerate().take(MOST_FIELDS + 1) {
            let bits = one.get("bits");
            let open = matches!(bits, Some(Loose::Text(words)) if words == "open");
            let bits = bits.and_then(Loose::number);
            let bits = bits.filter(|bits| bits.fract() == 0.0);
            let name = one.get("name").map(Loose::words).unwrap_or_default();
            let id = format!("field-{}", at + 1);
            let mut field = match bits {
                _ if open => Field::open(id, name),
                // A number beyond the limit is refused below.
                Some(bits) if name.is_empty() => Field::reserved(id, bits as u32),
                Some(bits) => Field::new(id, name, bits as u32),
                None => return Err(WaveFault::Missing("bits").into()),
            };
            let attributes = match one.get("attr") {
                Some(Loose::List(all)) => all.as_slice(),
                Some(one) => std::slice::from_ref(one),
                None => &[],
            };
            let mut notes = Vec::new();
            for attribute in attributes {
                match attribute {
                    Loose::Whole(n, _) if field.value.is_none() => field.value = Some(*n),
                    // More than any field shows, or not exact.
                    Loose::Number(n) if *n >= EXACT => {
                        return Err(ModelError::InvalidDomain.into());
                    }
                    Loose::Number(n) if n.fract() == 0.0 && *n >= 0.0 && field.value.is_none() => {
                        field.value = Some(*n as u64);
                    }
                    other => notes.push(other.words()),
                }
            }
            notes.retain(|n| !n.is_empty());
            field.note = notes.join(", ");
            let kind = one.get("type").and_then(Loose::number);
            if let Some(kind) = kind.filter(|k| *k >= 2.0) {
                field.tone = Some(Tone::Series(kind as usize - 2));
            }
            fields.push(field);
        }
        let config = |name: &str| {
            let config = root.get("config").and_then(|c| c.get(name));
            config.and_then(Loose::number).filter(|n| *n >= 1.0)
        };
        let title = root.get("head").and_then(|h| h.get("text"));
        let title = title.map(Loose::words).unwrap_or_default();
        if let Some(width) = config("packet") {
            let mut packet = BitFields::packet(width as u32, fields)?.title(title);
            let offsets = root.get("config").and_then(|c| c.get("offsets"));
            packet.offsets = offsets.is_some_and(Loose::is_on);
            for group in root.get("groups").and_then(Loose::list).unwrap_or_default() {
                let part = |at: usize| group.list().and_then(|all| all.get(at));
                let number = |at: usize| part(at).and_then(Loose::number);
                let id = |n: f64| format!("field-{n}");
                if let (Some(from), Some(to)) = (number(0), number(1)) {
                    let name = part(2).map(Loose::words).unwrap_or_default();
                    packet = packet.group(id(from), id(to), name)?;
                }
            }
            return Ok(packet);
        }
        let own = fields.iter().map(|f| match f.long {
            Long::Bits(bits) => u64::from(bits),
            Long::Open => 0,
        });
        let bits = config("bits").map_or(own.sum::<u64>(), |bits| bits as u64);
        let lanes = config("lanes").map_or(1, |lanes| lanes as u64);
        let width = bits.div_ceil(lanes).max(1);
        let width = u32::try_from(width).unwrap_or(u32::MAX);
        Ok(BitFields::register(width, fields)?.title(title))
    }

    /// What to change in a text for [`from_wavejson`](BitFields::from_wavejson) so that a field has this
    /// value: the bytes of its value now, and the new ones. `None` for a field that is not there or has no
    /// value, and for a value that does not fit it.
    pub fn valued(text: &str, field: &Id, value: u64) -> Option<(Range<usize>, String)> {
        BitFields::from_wavejson(text)
            .ok()?
            .set_value(field, value)
            .ok()?;
        let at: usize = field.as_str().strip_prefix("field-")?.parse().ok()?;
        let root = read(text).ok()?;
        let one = root.get("reg")?.list()?.get(at.checked_sub(1)?)?;
        let attribute = one.get("attr")?;
        let own = attribute.list().unwrap_or(std::slice::from_ref(attribute));
        own.iter().find_map(|one| match one {
            Loose::Whole(_, bytes) => {
                let hex = text[bytes.clone()].starts_with("0x");
                let words = if hex {
                    format!("0x{value:X}")
                } else {
                    value.to_string()
                };
                Some((bytes.clone(), words))
            }
            _ => None,
        })
    }

    /// A title above the fields.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> BitFields {
        self.title = title.into();
        self
    }

    /// Shows at the left of each row how many bytes lie before it, up to the first open field.
    #[must_use]
    pub fn offsets(mut self) -> BitFields {
        self.offsets = true;
        self
    }

    /// A name at the right for the rows from one field to another.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for a field that is not there, and
    /// [`ModelError::LimitExceeded`] for more groups than [`MOST_FIELDS`].
    pub fn group(
        mut self,
        from: impl Into<String>,
        to: impl Into<String>,
        name: impl Into<String>,
    ) -> Result<BitFields, ModelError> {
        let find = |id: Id| {
            let at = self.fields.iter().position(|f| f.id == id);
            at.ok_or(ModelError::UnknownId { id })
        };
        let (from, to) = (find(Id::new(from))?, find(Id::new(to))?);
        if self.groups.len() >= MOST_FIELDS {
            return Err(ModelError::LimitExceeded { limit: "groups" });
        }
        self.groups.push(Group {
            fields: [from.min(to), from.max(to)],
            name: name.into(),
        });
        Ok(self)
    }

    /// The name of a field; a reserved one has an empty one.
    pub fn name_of(&self, field: &Id) -> Option<&str> {
        let field = self.fields.iter().find(|f| f.id == *field)?;
        Some(&field.name)
    }

    /// The value of a field.
    pub fn value(&self, field: &Id) -> Option<u64> {
        self.fields.iter().find(|f| f.id == *field)?.value
    }

    /// Sets the value of a field.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for a field that is not there, and
    /// [`ModelError::InvalidDomain`] for a value that does not fit it.
    pub fn set_value(&mut self, field: &Id, value: u64) -> Result<(), ModelError> {
        let at = self.fields.iter().position(|f| f.id == *field);
        let at = at.ok_or_else(|| ModelError::UnknownId { id: field.clone() })?;
        let [from, to] = self.places[at];
        if to - from < 64 && value >> (to - from) != 0 {
            return Err(ModelError::InvalidDomain);
        }
        self.fields[at].value = Some(value);
        Ok(())
    }

    /// The first field whose length varies.
    fn first_open(&self) -> usize {
        let open = self.fields.iter().position(|f| f.long == Long::Open);
        open.unwrap_or(self.fields.len())
    }
}
