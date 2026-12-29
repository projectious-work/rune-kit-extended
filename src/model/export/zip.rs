//! A ZIP archive in memory, as far as a workbook needs it.

use crate::model::base::ModelError;

/// The first day that a ZIP archive can name. The library reads no clock, and equal data give equal
/// bytes.
const DATE: u16 = 0x0021;
/// How hard the text is compressed, of 10 levels. The higher ones save little for tables.
const LEVEL: u8 = 4;

/// The archive so far.
#[derive(Default)]
pub(super) struct Archive {
    bytes: Vec<u8>,
    directory: Vec<u8>,
    files: u16,
}

fn short(out: &mut Vec<u8>, value: u16) {
    out.extend(value.to_le_bytes());
}

fn long(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_le_bytes());
}

/// A length or place of the archive, which has room for 4 GiB.
fn place(value: usize) -> Result<u32, ModelError> {
    u32::try_from(value).map_err(|_| ModelError::LimitExceeded {
        limit: "archive_bytes",
    })
}

impl Archive {
    /// Adds a file. The caller gives fewer than 65,536 files with short names.
    pub(super) fn add(&mut self, name: &str, content: &[u8]) -> Result<(), ModelError> {
        let packed = miniz_oxide::deflate::compress_to_vec(content, LEVEL);
        let start = place(self.bytes.len())?;
        let mut facts = Vec::new();
        // Version 2.0, names in UTF-8, deflated.
        for value in [20, 0x0800, 8, 0, DATE] {
            short(&mut facts, value);
        }
        long(&mut facts, super::crc32(&[content]));
        long(&mut facts, place(packed.len())?);
        long(&mut facts, place(content.len())?);
        short(&mut facts, name.len() as u16);
        short(&mut facts, 0);
        self.bytes.extend(b"PK\x03\x04");
        self.bytes.extend(&facts);
        self.bytes.extend(name.as_bytes());
        self.bytes.extend(packed);
        self.directory.extend(b"PK\x01\x02");
        short(&mut self.directory, 20);
        self.directory.extend(&facts);
        // No comment, first disk, no attributes.
        self.directory.extend([0; 10]);
        long(&mut self.directory, start);
        self.directory.extend(name.as_bytes());
        self.files += 1;
        Ok(())
    }

    /// The bytes of the whole archive.
    pub(super) fn finish(mut self) -> Result<Vec<u8>, ModelError> {
        let start = place(self.bytes.len())?;
        self.bytes.extend(&self.directory);
        self.bytes.extend(b"PK\x05\x06");
        long(&mut self.bytes, 0);
        short(&mut self.bytes, self.files);
        short(&mut self.bytes, self.files);
        long(&mut self.bytes, place(self.directory.len())?);
        long(&mut self.bytes, start);
        short(&mut self.bytes, 0);
        Ok(self.bytes)
    }
}
