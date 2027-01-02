//! Runs a TeX file and prints its log: `cargo run -p rune-kit-extended-tex --example tex_log a.tex`.
#![allow(clippy::disallowed_methods)] // A program around the engine reads the files.

use rune_kit_extended_tex::{Clock, Host, Limits, run};
use std::collections::HashMap;
use std::path::PathBuf;

struct Folder {
    path: PathBuf,
    written: HashMap<String, Vec<u8>>,
}

impl Host for Folder {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        if let Some(content) = self.written.get(name) {
            return Some(content.clone());
        }
        std::fs::read(self.path.join(name)).ok()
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
