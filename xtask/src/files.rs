//! Reading the files of the checked root without following a symbolic link in any part of the path
//! (`WSC-023`).

use std::path::Path;

/// The message for a path that is a symbolic link or has one on its way.
pub const LINK_MESSAGE: &str = "is a symbolic link or lies behind one; the checks do not follow \
                                links, so it must be a regular file in the repository";

/// What the root holds at a relative path.
pub enum Entry {
    /// Nothing is there.
    Missing,
    /// A part of the path is a symbolic link.
    Link,
    /// A file or directory, reached without a link.
    Found(std::fs::Metadata),
    /// The system refused, with its reason, which names no path.
    Unreadable(String),
}

/// A file of the root as read by the checks.
pub enum FileText {
    /// The file's text.
    Text(String),
    /// There is no file at the path.
    Missing,
    /// A part of the path is a symbolic link.
    Link,
    /// The file cannot be read as UTF-8 text, with the reason.
    Unreadable(String),
}

/// Looks at `rel` below `root`, one component after the other, so that a linked folder is noticed.
/// The root itself is the caller's choice and may be a link.
pub fn entry(root: &Path, rel: &str) -> Entry {
    let mut path = root.to_path_buf();
    let mut found = None;
    for part in Path::new(rel).components() {
        path.push(part);
        match std::fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Entry::Missing,
            Err(e) => return Entry::Unreadable(e.to_string()),
            Ok(m) if m.file_type().is_symlink() => return Entry::Link,
            Ok(m) => found = Some(m),
        }
    }
    found.map_or(Entry::Missing, Entry::Found)
}

/// Reads the file `rel` of `root`.
pub fn read_rel(root: &Path, rel: &str) -> FileText {
    match entry(root, rel) {
        Entry::Missing => FileText::Missing,
        Entry::Link => FileText::Link,
        Entry::Unreadable(e) => FileText::Unreadable(e),
        Entry::Found(_) => match std::fs::read_to_string(root.join(rel)) {
            Ok(t) => FileText::Text(t),
            Err(e) => FileText::Unreadable(e.to_string()),
        },
    }
}

/// Reads and parses the TOML file `rel`. The error says what is wrong without naming the file, so
/// that the caller can report it as a violation or a setup error of that file.
pub fn read_toml(root: &Path, rel: &str) -> Result<toml::Table, String> {
    match read_rel(root, rel) {
        FileText::Text(t) => t
            .parse()
            .map_err(|e: toml::de::Error| format!("is not valid TOML: {}", e.message())),
        FileText::Missing => Err("the file is missing".into()),
        FileText::Link => Err(LINK_MESSAGE.into()),
        FileText::Unreadable(e) => Err(format!("cannot be read: {e}")),
    }
}
