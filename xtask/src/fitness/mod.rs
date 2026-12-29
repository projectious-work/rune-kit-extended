//! The fitness functions (`fitness` in the specification) and what they share.

mod capability;
mod companion;
mod compatibility;
mod layout;
mod manifest;
mod matrix;
mod revision;
mod sizes;
mod source;
mod tokens;

use crate::catalog::Catalog;
use crate::files::{self, Entry, FileText, LINK_MESSAGE};
use std::path::{Path, PathBuf};

/// A broken rule, reported as one line (`WSC-018`).
#[derive(Debug, Clone)]
pub struct Violation {
    /// File relative to the root, if the violation has one.
    pub path: Option<String>,
    /// Line in that file, if known.
    pub line: Option<usize>,
    /// What is wrong.
    pub message: String,
}

impl Violation {
    /// A violation at a file and line.
    pub fn at(path: &str, line: usize, message: impl Into<String>) -> Self {
        Self {
            path: Some(path.to_string()),
            line: Some(line),
            message: message.into(),
        }
    }
    /// A violation of a file as a whole.
    pub fn in_file(path: &str, message: impl Into<String>) -> Self {
        Self {
            path: Some(path.to_string()),
            line: None,
            message: message.into(),
        }
    }
    /// A violation without a file.
    pub fn general(message: impl Into<String>) -> Self {
        Self {
            path: None,
            line: None,
            message: message.into(),
        }
    }
}

/// Why a fitness function could not finish.
#[derive(Debug, Clone)]
pub enum Failure {
    /// The check could not run, for example because Cargo failed; reported as a violation line of
    /// the function, which fails it, and the others still run.
    Check(String),
    /// The root has no `src/` to read; reported as `xtask: <reason>`, exit 1
    /// (`output.setup_error`). A single file that cannot be read is a violation instead.
    Setup(String),
}

impl From<String> for Failure {
    fn from(s: String) -> Self {
        Failure::Check(s)
    }
}

/// What a fitness function returns.
pub type Outcome = Result<Vec<Violation>, Failure>;

/// What every fitness function reads.
pub struct Ctx {
    /// The repository root being checked.
    pub root: PathBuf,
    /// Both catalogs.
    pub catalog: Catalog,
}

/// A source file with its stripped tokens.
pub struct SourceFile {
    /// Path relative to the root, with `/`.
    pub rel: String,
    /// Tokens of the text without comments and literals.
    pub tokens: Vec<crate::scan::Token>,
}

impl Ctx {
    /// Every `.rs` file under `src/`, sorted by path, and a violation for each symbolic link,
    /// which is not followed, and for each file or folder that cannot be read.
    pub fn sources(&self) -> Result<(Vec<SourceFile>, Vec<Violation>), Failure> {
        self.sources_of("src")
    }

    /// The same for another folder of the repository, such as an example.
    pub fn sources_of(&self, dir: &str) -> Result<(Vec<SourceFile>, Vec<Violation>), Failure> {
        let mut found = Vec::new();
        let mut problems = Vec::new();
        match files::entry(&self.root, dir) {
            Entry::Link => problems.push(Violation::in_file(dir, LINK_MESSAGE)),
            Entry::Found(m) if m.is_dir() => {
                collect_rs(&self.root, &self.root.join(dir), &mut found, &mut problems);
            }
            Entry::Found(_) => return Err(Failure::Setup(format!("{dir}: not a directory"))),
            Entry::Missing => return Err(Failure::Setup(format!("{dir}: the folder is missing"))),
            Entry::Unreadable(e) => return Err(Failure::Setup(format!("{dir}: {e}"))),
        }
        found.sort();
        let mut sources = Vec::new();
        for rel in found {
            match files::read_rel(&self.root, &rel) {
                FileText::Text(raw) => {
                    let tokens = crate::scan::tokens(&crate::scan::strip(&raw));
                    sources.push(SourceFile { rel, tokens });
                }
                FileText::Unreadable(e) => {
                    problems.push(Violation::in_file(&rel, format!("cannot be read: {e}")));
                }
                // Removed or replaced since the folder was listed.
                FileText::Missing | FileText::Link => {
                    problems.push(Violation::in_file(&rel, "changed while it was checked"));
                }
            }
        }
        problems.sort_by(|a, b| a.path.cmp(&b.path));
        Ok((sources, problems))
    }

    /// A violation for each input of Cargo that is a link, so that no function starts Cargo to
    /// read through one.
    pub fn linked_inputs(&self) -> Vec<Violation> {
        ["Cargo.toml", "Cargo.lock", ".cargo/config.toml", "src"]
            .into_iter()
            .filter(|rel| matches!(files::entry(&self.root, rel), Entry::Link))
            .map(|rel| Violation::in_file(rel, LINK_MESSAGE))
            .collect()
    }
}

fn collect_rs(root: &Path, dir: &Path, out: &mut Vec<String>, problems: &mut Vec<Violation>) {
    let unreadable = |e: std::io::Error| {
        Violation::in_file(&rel_path(root, dir), format!("cannot be read: {e}"))
    };
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => return problems.push(unreadable(e)),
    };
    for e in entries {
        let (p, kind) = match e.and_then(|e| Ok((e.path(), e.file_type()?))) {
            Ok(found) => found,
            Err(e) => {
                problems.push(unreadable(e));
                continue;
            }
        };
        if kind.is_symlink() {
            problems.push(Violation::in_file(&rel_path(root, &p), LINK_MESSAGE));
        } else if kind.is_dir() {
            collect_rs(root, &p, out, problems);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(rel_path(root, &p));
        }
    }
}

/// `p` relative to `root`, with `/` as separator.
pub fn rel_path(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// A fitness function: its identity and how it runs.
pub struct Fitness {
    /// Identity as in the catalogs.
    pub id: &'static str,
    /// The check. `Err` means the function could not run; see `Failure`.
    pub run: fn(&Ctx) -> Outcome,
}

/// What `cargo xtask fitness` does for one identity.
pub enum Action {
    /// Run the check.
    Run(fn(&Ctx) -> Outcome),
    /// Print it as skipped, with the roadmap item that brings it.
    Skip(String),
}

/// The implementations of functions that other feature specifications define (`WSC-025`); the
/// roadmap item of such a specification adds its function here.
const EXTENSIONS: &[Fitness] = &[
    Fitness {
        id: "capability-matrix-paths",
        run: capability::capability_matrix_paths,
    },
    Fitness {
        id: "compatibility-record",
        run: compatibility::compatibility_record,
    },
    Fitness {
        id: "no-literal-size",
        run: sizes::no_literal_size,
    },
    Fitness {
        id: "token-contract-complete",
        run: tokens::token_contract_complete,
    },
];

/// Every function of the root in the order of the output: those of the feature catalog, those of
/// other specifications, then the pending ones (`WSC-020`, `WSC-025`).
pub fn plan(catalog: &Catalog) -> Vec<(String, Action)> {
    let defined = |id: &str, item: &str| {
        let found = EXTENSIONS.iter().find(|f| f.id == id);
        found.map_or_else(|| Action::Skip(item.to_string()), |f| Action::Run(f.run))
    };
    let mut out: Vec<(String, Action)> = ALL
        .iter()
        .map(|f| (f.id.to_string(), Action::Run(f.run)))
        .collect();
    let pending = |id: &str| catalog.pending.iter().any(|(p, _)| p == id);
    for e in catalog.extensions.iter().filter(|e| !pending(&e.id)) {
        out.push((e.id.clone(), defined(&e.id, &e.roadmap)));
    }
    for (id, item) in &catalog.pending {
        let action = match catalog.extensions.iter().find(|e| &e.id == id) {
            Some(e) => defined(id, &e.roadmap),
            None => Action::Skip(item.clone()),
        };
        out.push((id.clone(), action));
    }
    out
}

/// The identities that the command line accepts (`WSC-015`).
pub fn known(catalog: &Catalog) -> Vec<&str> {
    let own = ALL.iter().map(|f| f.id);
    own.chain(catalog.extensions.iter().map(|e| e.id.as_str()))
        .collect()
}

/// The fitness functions this version implements, in the order of the feature catalog.
pub const ALL: &[Fitness] = &[
    Fitness {
        id: "model-without-rune",
        run: source::model_without_rune,
    },
    Fitness {
        id: "module-dependencies",
        run: source::module_dependencies,
    },
    Fitness {
        id: "module-layout",
        run: layout::module_layout,
    },
    Fitness {
        id: "render-boundary",
        run: source::render_boundary,
    },
    Fitness {
        id: "feature-matrix",
        run: matrix::feature_matrix,
    },
    Fitness {
        id: "one-rune-revision",
        run: revision::one_rune_revision,
    },
    Fitness {
        id: "no-literal-color",
        run: source::no_literal_color,
    },
    Fitness {
        id: "no-ambient-access",
        run: source::no_ambient_access,
    },
    Fitness {
        id: "no-theme-dependency",
        run: manifest::no_theme_dependency,
    },
    Fitness {
        id: "no-glob-reexport",
        run: source::no_glob_reexport,
    },
    Fitness {
        id: "no-unsafe",
        run: source::no_unsafe,
    },
    Fitness {
        id: "build-settings",
        run: manifest::build_settings,
    },
];
