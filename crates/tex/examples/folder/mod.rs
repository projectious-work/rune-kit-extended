//! Gives the engine the files of a folder and those of an installed TeX, where there is one.

use rune_kit_extended_tex::{Clock, Host, Job, Outcome, run};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Folder {
    path: PathBuf,
    written: HashMap<String, Vec<u8>>,
    /// Where `kpsewhich` found files, also in earlier runs; it takes longer than the engine.
    found: HashMap<String, String>,
}

fn places() -> PathBuf {
    std::env::temp_dir().join("rune-kit-extended-tex-places")
}

impl Folder {
    /// Where a file is, if there is one.
    fn place(&mut self, name: &str) -> Option<PathBuf> {
        let near = self.path.join(name);
        if near.is_file() {
            return Some(near);
        }
        if let Some(path) = self.found.get(name) {
            return Some(PathBuf::from(path));
        }
        let look = |more: &[&str]| {
            let mut command = Command::new("kpsewhich");
            let found = command.arg("-progname=pdflatex").args(more).arg(name);
            let found = String::from_utf8(found.output().ok()?.stdout).ok()?;
            Some(found.trim_end().to_string())
        };
        // `kpsewhich` knows the usual endings. A name such as `x.map` can also be a text.
        let text = ["-format=tex"].as_slice();
        let ways = if name.ends_with(".map") {
            [text, &[]]
        } else {
            [&[], text]
        };
        let mut found = ways.iter().filter_map(|w| look(w));
        let found = found.find(|f| !f.is_empty()).unwrap_or_default();
        self.found.insert(name.to_string(), found.clone());
        // Kept at once, a line at a time, since several runs may share the list.
        let mut list = std::fs::OpenOptions::new();
        let list = list.create(true).append(true).open(places());
        let line = format!("{name}\t{found}\n");
        let _ = list.and_then(|mut l| l.write_all(line.as_bytes()));
        Some(PathBuf::from(found))
    }
}

impl Host for Folder {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        let name = name.trim_start_matches("./");
        if let Some(content) = self.written.get(name) {
            return Some(content.clone());
        }
        std::fs::read(self.place(name)?).ok()
    }

    fn size(&mut self, name: &str) -> Option<u64> {
        let name = name.trim_start_matches("./");
        if let Some(content) = self.written.get(name) {
            return Some(content.len() as u64);
        }
        let about = std::fs::metadata(self.place(name)?).ok()?;
        (!about.is_dir()).then_some(about.len())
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
    let known = std::fs::read_to_string(places()).unwrap_or_default();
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
    job.limits.nested = 10_000;
    job.name = &name;
    job.clock = Clock {
        year: 2027,
        month: 1,
        day: 2,
        minutes: 720,
    };
    job.bytes = bytes;
    job.format = format.as_deref();
    // Deep expansions need more of the stack than a program has at its start.
    let outcome = std::thread::scope(|scope| {
        let thread = std::thread::Builder::new().stack_size(1 << 28);
        let running = thread.spawn_scoped(scope, || run(&mut host, &job));
        running.and_then(|r| r.join().map_err(|_| std::io::Error::other("failed")))
    })?;
    if let Some(format) = &outcome.format {
        std::fs::write(file.with_extension("fmt"), format)?;
    }
    Ok(outcome)
}
