//! Runs a TeX file and prints its log: `cargo run -p rune-kit-extended-tex --example tex_log a.tex`.
//! With a second word after the name, files are read byte by byte, which LaTeX for pdfTeX expects.
#![allow(clippy::disallowed_methods)] // A program around the engine reads the files.

use rune_kit_extended_tex::{Clock, Host, Limits, run};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

struct Folder {
    path: PathBuf,
    written: HashMap<String, Vec<u8>>,
    bytes: bool,
}

impl Host for Folder {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        let name = name.trim_start_matches("./");
        if let Some(content) = self.written.get(name) {
            return Some(content.clone());
        }
        let content = std::fs::read(self.path.join(name)).ok().or_else(|| {
            // Files of an installed TeX, where there is one.
            let found = Command::new("kpsewhich").arg(name).output().ok()?.stdout;
            std::fs::read(String::from_utf8(found).ok()?.trim_end()).ok()
        })?;
        if !self.bytes || name.ends_with(".tfm") {
            return Some(content);
        }
        // Each byte is a sign of its own, as in the original.
        let text: String = content.iter().map(|b| char::from(*b)).collect();
        Some(text.into_bytes())
    }

    fn write(&mut self, name: &str, content: &[u8]) {
        self.written.insert(name.to_string(), content.to_vec());
    }
}

fn main() -> std::io::Result<()> {
    let file = PathBuf::from(std::env::args().nth(1).unwrap_or_default());
    let source = std::fs::read(&file)?;
    let path = file.parent().map(PathBuf::from).unwrap_or_default();
    let job = file
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut host = Folder {
        path,
        written: HashMap::new(),
        bytes: std::env::args().nth(2).is_some(),
    };
    let clock = Clock {
        year: 2027,
        month: 1,
        day: 2,
        minutes: 720,
    };
    let outcome = run(&mut host, &source, &job, clock, Limits::default());
    println!("{}", outcome.log);
    println!("{}", outcome.stop);
    Ok(())
}
