//! What the engine asks of the program around it. It reads no file and no clock by itself.

/// The files and the output of a run.
pub trait Host {
    /// The content of a file that the document reads, or nothing if there is none.
    fn read(&mut self, name: &str) -> Option<Vec<u8>>;
    /// How many bytes a file has, or nothing if there is none. Packages ask this often, also for
    /// large pictures, so a host that can tell without reading the file should do so.
    fn size(&mut self, name: &str) -> Option<u64> {
        self.read(name).map(|content| content.len() as u64)
    }
    /// Keeps a file that the document wrote with `\openout`: first without content when it is
    /// opened, then with all of it.
    fn write(&mut self, name: &str, content: &[u8]);
}

/// The day and time that `\year`, `\month`, `\day` and `\time` give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    /// The year.
    pub year: i32,
    /// The month, from 1.
    pub month: i32,
    /// The day of the month, from 1.
    pub day: i32,
    /// Minutes since midnight.
    pub minutes: i32,
}

/// How much a run may use. A document can contain a program that never ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most tokens that are read.
    pub steps: u64,
    /// How deep files, macros and conditions may lie in each other.
    pub depth: usize,
    /// How deep commands may be expanded in each other, which uses the stack of the program: one
    /// to a few kilobytes each. pdfTeX allows 10,000, and a few packages need more than the default.
    pub nested: usize,
    /// The most tokens in one list.
    pub list: usize,
    /// The most bytes of the log and of all written files together.
    pub output: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            steps: 500_000_000,
            depth: 10_000,
            nested: 400,
            list: 5_000_000,
            output: 64 * 1024 * 1024,
        }
    }
}

/// Why a run ended before the document did.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Stop {
    /// `\end`, which is how every document should end.
    #[error("the document has ended")]
    End,
    /// The text ended without `\end`.
    #[error("the text ended without \\end")]
    NoEnd,
    /// The document went over a limit of [`Limits`].
    #[error("the document needs too much: {0}")]
    Limit(&'static str),
    /// The stored state is damaged or comes from another version.
    #[error("the stored state cannot be used")]
    Format,
    /// TeX gave up after an error it cannot repair.
    #[error("{0}")]
    Fatal(String),
}

/// The result of a step.
pub(crate) type Run<T> = Result<T, Stop>;
