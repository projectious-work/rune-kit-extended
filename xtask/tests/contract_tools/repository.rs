//! Copies of this repository under `target/`, and the tools that run on them.

// These tests start programs and write files, as their contracts ask for.
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use toml::{Table, Value};

/// The root of the repository that is tested.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

/// A copy that a test may change. Its files are links to the same bytes until they are written.
pub struct Copy {
    pub path: PathBuf,
}

/// What a tool printed and how it ended.
pub struct Ran {
    pub code: i32,
    pub out: String,
    pub err: String,
}

impl From<Output> for Ran {
    fn from(output: Output) -> Self {
        Self {
            code: output.status.code().unwrap(),
            out: String::from_utf8(output.stdout).unwrap(),
            err: String::from_utf8(output.stderr).unwrap(),
        }
    }
}

impl Ran {
    /// The lines about one function: its own and its violations, which begin with two spaces.
    pub fn violations(&self, id: &str) -> Vec<&str> {
        let begin = format!("  {id}: ");
        let lines = self.out.lines();
        lines.filter(|line| line.starts_with(&begin)).collect()
    }

    pub fn has(&self, line: &str) -> bool {
        self.out.lines().any(|found| found == line)
    }

    /// The function failed, said where, and the program ended with 1.
    pub fn fails(&self, id: &str, what: &str) {
        assert!(self.has(&format!("FAIL {id}")), "{what}: {}", self.out);
        assert!(!self.violations(id).is_empty(), "{what}: {}", self.out);
        assert_eq!(self.code, 1, "{what}");
    }

    pub fn passes(&self, id: &str, what: &str) {
        assert!(self.has(&format!("ok {id}")), "{what}: {}", self.out);
        assert!(self.violations(id).is_empty(), "{what}: {}", self.out);
    }
}

fn link(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let (name, kind) = (entry.file_name(), entry.file_type().unwrap());
        if name == "target" || name == ".git" || name == "node_modules" {
            continue;
        }
        let (from, to) = (entry.path(), to.join(&name));
        if kind.is_symlink() {
            std::os::unix::fs::symlink(fs::read_link(&from).unwrap(), &to).unwrap();
        } else if kind.is_dir() {
            link(&from, &to);
        } else if kind.is_file() {
            // Cargo may write these where they stand, so they never share their bytes.
            let end = from.extension().and_then(|end| end.to_str());
            let own = matches!(end, Some("lock" | "toml"));
            if own || fs::hard_link(&from, &to).is_err() {
                fs::copy(&from, &to).unwrap();
            }
        }
    }
}

impl Copy {
    pub fn new(name: &str) -> Self {
        let path = root().join("target/contract-tools").join(name);
        if path.exists() {
            fs::remove_dir_all(&path).unwrap();
        }
        link(&root(), &path);
        Self { path }
    }

    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.path.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
    }

    /// Writes a file anew, so that the repository itself keeps its bytes.
    pub fn write(&self, file: &str, text: &str) {
        let path = self.path.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        self.remove(file);
        fs::write(path, text).unwrap();
    }

    pub fn remove(&self, file: &str) {
        let path = self.path.join(file);
        if path.is_dir() {
            fs::remove_dir_all(path).unwrap();
        } else if path.symlink_metadata().is_ok() {
            fs::remove_file(path).unwrap();
        }
    }

    pub fn toml(&self, file: &str) -> Table {
        self.read(file).parse().unwrap()
    }

    /// Changes a TOML file, runs the function, and puts the file back.
    pub fn with(&self, file: &str, id: &str, change: impl FnOnce(&mut Table)) -> Ran {
        let before = self.read(file);
        let mut table: Table = before.parse().unwrap();
        change(&mut table);
        self.write(file, &table.to_string());
        let ran = self.fitness(&[id]);
        self.write(file, &before);
        ran
    }

    /// The same with the text of a file.
    pub fn with_text(&self, file: &str, id: &str, text: &str) -> Ran {
        let before = self.path.join(file).exists().then(|| self.read(file));
        self.write(file, text);
        let ran = self.fitness(&[id]);
        match before {
            Some(before) => self.write(file, &before),
            None => self.remove(file),
        }
        ran
    }

    pub fn command(&self, ids: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
        command
            .current_dir(root())
            .args(["fitness", "--root"])
            .arg(&self.path)
            .args(ids);
        command
    }

    pub fn fitness(&self, ids: &[&str]) -> Ran {
        self.command(ids).output().unwrap().into()
    }

    /// Brings the lock file in line with changed manifests, from what Cargo has already loaded.
    pub fn lock_again(&self) {
        let args = [
            "metadata",
            "--offline",
            "--all-features",
            "--format-version",
            "1",
        ];
        let mut cargo = Command::new("cargo");
        let ran = cargo.current_dir(&self.path).args(args).output().unwrap();
        let words = String::from_utf8_lossy(&ran.stderr).into_owned();
        assert!(ran.status.success(), "{words}");
    }

    /// The frozen versions of a contract in this copy, the newest first.
    pub fn catalogs(&self, slug: &str) -> Vec<String> {
        let folder = format!("docs/specs/{slug}");
        let mut versions: Vec<u32> = fs::read_dir(self.path.join(&folder))
            .unwrap()
            .filter_map(|e| {
                e.unwrap()
                    .file_name()
                    .to_str()?
                    .strip_prefix('v')?
                    .parse()
                    .ok()
            })
            .collect();
        versions.sort_unstable_by(|a, b| b.cmp(a));
        let frozen = |version: &u32| {
            let spec = self.toml(&format!("{folder}/v{version}/SPEC.toml"));
            spec.get("status").and_then(Value::as_str) == Some("frozen")
        };
        let all = versions.into_iter().filter(frozen);
        all.map(|version| format!("{folder}/v{version}/interfaces.toml"))
            .collect()
    }

    /// Every file below the copy with its length and the time of its last change.
    pub fn files(&self) -> BTreeMap<PathBuf, (u64, std::time::SystemTime)> {
        fn walk(folder: &Path, out: &mut BTreeMap<PathBuf, (u64, std::time::SystemTime)>) {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let data = path.symlink_metadata().unwrap();
                if data.is_dir() {
                    walk(&path, out);
                } else {
                    out.insert(path, (data.len(), data.modified().unwrap()));
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.path, &mut out);
        out
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        // A copy of a test that failed stays, so that one can look at it.
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

/// The table or value at a path like `rune.packages`.
pub fn at<'a>(table: &'a Table, path: &str) -> &'a Value {
    let mut parts = path.split('/');
    let first = parts.next().unwrap();
    let mut value = table.get(first).unwrap_or_else(|| panic!("{path}"));
    for part in parts {
        value = value.get(part).unwrap_or_else(|| panic!("{path}"));
    }
    value
}

pub fn words(value: &Value) -> Vec<String> {
    let all = value.as_array().unwrap().iter();
    all.map(|v| v.as_str().unwrap().to_owned()).collect()
}

/// The entries of a list of tables such as `[[platform]]`.
pub fn list<'a>(table: &'a Table, name: &str) -> Vec<&'a Table> {
    let all = at(table, name).as_array().unwrap().iter();
    all.map(|v| v.as_table().unwrap()).collect()
}

pub fn text<'a>(table: &'a Table, name: &str) -> &'a str {
    table[name].as_str().unwrap()
}
