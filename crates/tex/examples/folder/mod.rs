//! Gives the engine the files of a folder and those of an installed TeX, where there is one.

use rune_kit_extended_tex::{Clock, Host, Job, Outcome, run};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Folder {
    path: PathBuf,
    written: HashMap<String, Vec<u8>>,
    /// Where `kpsewhich` found files, also in earlier runs; it takes longer than the engine.
    found: HashMap<String, String>,
}

impl Host for Folder {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        let name = name.trim_start_matches("./");
        if let Some(content) = self.written.get(name) {
            return Some(content.clone());
        }
        std::fs::read(self.path.join(name)).ok().or_else(|| {
            if let Some(path) = self.found.get(name) {
                return std::fs::read(path).ok();
            }
            let look = |more: &[&str]| {
                let mut command = Command::new("kpsewhich");
                let found = command.arg("-progname=pdflatex").args(more).arg(name);
                let found = String::from_utf8(found.output().ok()?.stdout).ok()?;
                Some(found.trim_end().to_string())
            };
            // A name such as `x.map` can be a text as well as a list of fonts.
            let text = name.ends_with(".map").then(|| look(&["-format=tex"]));
            let found = match text.flatten().filter(|f| !f.is_empty()) {
                Some(found) => found,
                None => look(&[])?,
            };
            self.found.insert(name.to_string(), found.clone());
            std::fs::read(found).ok()
        })
    }

    fn write(&mut self, name: &str, content: &[u8]) {
        self.written.insert(name.to_string(), content.to_vec());
    }
}

/// Runs a file. With a second word on the command line, each byte is a sign of its own, as LaTeX for
/// pdfTeX expects it. A third word names a stored state (`\dump`) to begin with.
pub fn run_file(file: &Path) -> std::io::Result<Outcome> {
    let bytes = std::env::args().nth(2).is_some();
    let format = std::env::args().nth(3).map(std::fs::read).transpose()?;
    let source = std::fs::read(file)?;
    let name = file.file_stem().unwrap_or_default().to_string_lossy();
    let places = std::env::temp_dir().join("rune-kit-extended-tex-places");
    let known = std::fs::read_to_string(&places).unwrap_or_default();
    let known = known.lines().filter_map(|l| l.split_once('\t'));
    let mut host = Folder {
        found: known.map(|(n, p)| (n.to_string(), p.to_string())).collect(),
        path: file.parent().map(PathBuf::from).unwrap_or_default(),
        written: HashMap::new(),
    };
    let mut job = Job::new(&source);
    // Large manuals need more than a host should allow without asking.
    job.limits.steps = 20_000_000_000;
    job.limits.output = 1 << 30;
    job.name = &name;
    job.clock = Clock {
        year: 2027,
        month: 1,
        day: 2,
        minutes: 720,
    };
    job.bytes = bytes;
    job.format = format.as_deref();
    let outcome = run(&mut host, &job);
    let found = host.found.iter().map(|(n, p)| format!("{n}\t{p}\n"));
    // Several runs at once must not read half a list.
    let part = places.with_extension(std::process::id().to_string());
    std::fs::write(&part, found.collect::<String>())?;
    std::fs::rename(part, places)?;
    if let Some(format) = &outcome.format {
        std::fs::write(file.with_extension("fmt"), format)?;
    }
    Ok(outcome)
}
