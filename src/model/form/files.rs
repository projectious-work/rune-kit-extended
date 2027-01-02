//! Which of the offered files a host accepts (`advanced-inputs`, ADV-050 to ADV-052). Only names
//! and sizes are looked at; nothing is opened.

/// What is known about one offered file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileInfo {
    /// Its name without folders.
    pub name: String,
    /// Its size in bytes, where the platform tells it.
    pub size: Option<u64>,
}

/// What files a place takes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileRules {
    /// The allowed endings without the dot, such as `csv` or `tar.gz`; empty allows every one.
    pub extensions: Vec<String>,
    /// The most files, those that the host holds included.
    pub max_files: Option<usize>,
    /// The most bytes of one file.
    pub max_size: Option<u64>,
}

/// Why a file was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileRefusal {
    /// Its ending is not allowed.
    Ending,
    /// Larger than this many bytes.
    TooLarge(u64),
    /// There is a size limit and the platform did not tell the size.
    SizeUnknown,
    /// More files than this.
    TooMany(usize),
}

/// The places of the offered files that are accepted, and those refused with their reasons.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileCheck {
    /// Accepted.
    pub accepted: Vec<usize>,
    /// Refused.
    pub refused: Vec<(usize, FileRefusal)>,
}

impl FileRules {
    /// Whether the ending of a name is allowed; case is ignored.
    fn ending_allowed(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.extensions.is_empty()
            || self.extensions.iter().any(|ending| {
                let ending = ending.trim_start_matches('.').to_lowercase();
                name.strip_suffix(&ending)
                    .and_then(|rest| rest.strip_suffix('.'))
                    .is_some_and(|stem| !stem.is_empty())
            })
    }

    /// Checks the offered files when the host holds `held` already. If the files that would be
    /// accepted are too many together, all of them are refused: choosing some would be a guess.
    pub fn check(&self, files: &[FileInfo], held: usize) -> FileCheck {
        let mut out = FileCheck::default();
        for (at, file) in files.iter().enumerate() {
            let refusal = if !self.ending_allowed(&file.name) {
                Some(FileRefusal::Ending)
            } else {
                self.max_size.and_then(|max| match file.size {
                    None => Some(FileRefusal::SizeUnknown),
                    Some(size) => (size > max).then_some(FileRefusal::TooLarge(max)),
                })
            };
            match refusal {
                Some(refusal) => out.refused.push((at, refusal)),
                None => out.accepted.push(at),
            }
        }
        if let Some(max) = self.max_files
            && held.saturating_add(out.accepted.len()) > max
        {
            let all = out.accepted.drain(..);
            out.refused
                .extend(all.map(|at| (at, FileRefusal::TooMany(max))));
            out.refused.sort_by_key(|(at, _)| *at);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, size: Option<u64>) -> FileInfo {
        FileInfo {
            name: name.into(),
            size,
        }
    }

    #[test]
    fn adv051_endings_sizes_and_counts() {
        let rules = FileRules {
            extensions: vec!["CSV".into(), ".tar.gz".into()],
            max_files: Some(3),
            max_size: Some(10),
        };
        let files = [
            file("a.csv", Some(10)),
            file("b.Tar.GZ", Some(1)),
            file("c.gz", Some(1)),
            file("csv", Some(1)),
            file(".csv", Some(1)),
            file("d.csv", Some(11)),
            file("e.csv", None),
        ];
        let out = rules.check(&files, 1);
        assert_eq!(out.accepted, [0, 1]);
        assert_eq!(
            out.refused,
            [
                (2, FileRefusal::Ending),
                (3, FileRefusal::Ending),
                (4, FileRefusal::Ending),
                (5, FileRefusal::TooLarge(10)),
                (6, FileRefusal::SizeUnknown),
            ]
        );
        let out = rules.check(&files[..2], 2);
        assert!(out.accepted.is_empty());
        assert_eq!(out.refused[1], (1, FileRefusal::TooMany(3)));
    }
}
