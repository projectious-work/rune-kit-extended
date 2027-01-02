//! Systems without sockets of this kind.

use std::io;
use std::path::{Path, PathBuf};

use rune_kit_extended::model::command::ProgramId;

use crate::{DoorError, DoorEvent};

/// The door, which does not open here.
pub struct Door(std::convert::Infallible);

impl Door {
    /// Always an error on this system.
    ///
    /// # Errors
    ///
    /// [`DoorError::Unsupported`].
    pub fn open(_: &Path, _: impl Fn() + Send + Sync + 'static) -> Result<Door, DoorError> {
        Err(DoorError::Unsupported)
    }

    /// Nothing happens here.
    pub fn next(&self) -> Option<DoorEvent> {
        match self.0 {}
    }

    /// Nothing is sent here.
    pub fn send(&self, _: ProgramId, _: String) {
        match self.0 {}
    }

    /// Nothing is closed here.
    pub fn close(&self, _: ProgramId) {
        match self.0 {}
    }
}

/// There is no place on this system.
///
/// # Errors
///
/// [`DoorError::Unsupported`].
pub fn default_path(_: &str) -> Result<PathBuf, DoorError> {
    Err(DoorError::Unsupported)
}

/// There is nothing to connect to.
///
/// # Errors
///
/// Always.
pub fn connect(_: &Path) -> io::Result<(io::Empty, io::Sink)> {
    Err(io::ErrorKind::Unsupported.into())
}
