//! Why a data block of a document was refused (`document-blocks`).

use std::fmt;

/// Why a block was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlockFault {
    /// The text is not JSON.
    NotJson,
    /// A field that the schema does not have.
    UnknownField,
    /// A field that occurs twice.
    RepeatedField,
    /// A field that has to be there.
    MissingField,
    /// A value of another kind than the field takes.
    WrongKind,
    /// A value that the field does not take.
    BadValue,
    /// Another schema than the fence asks for.
    OtherSchema,
    /// A version of the schema that this release does not know.
    UnsupportedVersion,
    /// The block or the document is larger than the limit of this name.
    Limit(&'static str),
}

/// A refused block: the reason, the field and the byte where it was found. It holds no text of
/// the block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockError {
    /// The reason.
    pub fault: BlockFault,
    /// The fields of the schema down to the place, such as `series[1].values`; empty for the
    /// whole block. A field that the schema does not have is not named.
    pub path: String,
    /// The byte offset in the block.
    pub offset: usize,
}

impl BlockError {
    /// An error of this kind at this place. A kind of block of the host builds its own.
    pub fn new(fault: BlockFault, path: impl Into<String>, offset: usize) -> BlockError {
        BlockError {
            fault,
            path: path.into(),
            offset,
        }
    }

    /// The stable code of the error (`RKA-026`).
    pub fn code(&self) -> &'static str {
        match self.fault {
            BlockFault::Limit(_) => "limit_exceeded",
            BlockFault::UnsupportedVersion => "unsupported_version",
            _ => "invalid_block",
        }
    }
}

impl fmt::Display for BlockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.code(), self.offset)
    }
}

impl std::error::Error for BlockError {}
