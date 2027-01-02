//! Gives the engine the files of a folder and those of an installed TeX, where there is one.

use rune_kit_extended_tex::{Clock, Host, Job, Limits, Outcome, run};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Folder {
    path: PathBuf,
    written: HashMap<String, Vec<u8>>,
}

impl Host for Folder {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        let name = name.trim_start_matches("./");
        if let Some(content) = self.written.get(name) {
            return Some(content.clone());
        }
        std::fs::read(self.path.join(name)).ok().or_else(|| {
            let found = Command::new("kpsewhich").arg(name).output().ok()?.stdout;
            std::fs::read(String::from_utf8(found).ok()?.trim_end()).ok()
        })
    }

    fn write(&mut self, name: &str, content: &[u8]) {
        self.written.insert(name.to_string(), content.to_vec());
    }
}

/// Runs a file. With `bytes`, each byte is a sign of its own, as LaTeX for pdfTeX expects it.
pub fn run_file(file: &Path, bytes: bool) -> std::io::Result<Outcome> {
    let source = std::fs::read(file)?;
    let name = file.file_stem().unwrap_or_default().to_string_lossy();
    let mut host = Folder {
        path: file.parent().map(PathBuf::from).unwrap_or_default(),
        written: HashMap::new(),
    };
    let job = Job {
        source: &source,
        name: &name,
        clock: Clock {
            year: 2027,
            month: 1,
            day: 2,
            minutes: 720,
        },
        limits: Limits::default(),
        bytes,
    };
    Ok(run(&mut host, &job))
}
