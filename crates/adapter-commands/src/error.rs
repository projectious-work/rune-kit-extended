//! Why there is no door.

/// Why the door does not open. No text names a path.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DoorError {
    /// This system has no such sockets in this version.
    #[error("commands from other programs are not supported on this system")]
    Unsupported,
    /// There is no folder of the user for the socket.
    #[error("there is no folder of the user for the socket")]
    NoFolder,
    /// Others can enter the folder, or it belongs to somebody else.
    #[error("the folder of the socket is open to others")]
    OpenFolder,
    /// Another running application has the same socket.
    #[error("another application uses the socket already")]
    InUse,
    /// Something else has the name of the socket.
    #[error("a file that is no socket has its name")]
    NotASocket,
    /// The system refused.
    #[error("the system refused the socket: {0}")]
    Io(#[from] std::io::Error),
}
