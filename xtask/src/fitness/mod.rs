//! The fitness functions (`fitness` in the specification) and what they share.

mod layout;
mod manifest;
mod matrix;
mod source;

use crate::catalog::Catalog;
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
    /// the function, which fails it.
    Check(String),
    /// The root or its catalog cannot be read; reported as `xtask: <reason>`, exit 1
    /// (`output.setup_error`).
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

/// A file of the root as read by the checks.
pub enum FileText {
    /// The file's text.
    Text(String),
    /// There is no file at the path.
    Missing,
    /// The path is a symbolic link, which the checks do not follow (`WSC-023`).
    Link,
}

/// The message for a symbolic link under `src/`.
pub const LINK_MESSAGE: &str =
    "is a symbolic link; the checks do not follow links, so the file must be a regular file";

/// Reads the file `rel` of `root` without following a symbolic link. Errors other than a missing
/// file are setup errors.
pub fn read_rel(root: &Path, rel: &str) -> Result<FileText, Failure> {
    let p = root.join(rel);
    match std::fs::symlink_metadata(&p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(FileText::Missing),
        Err(e) => Err(Failure::Setup(format!("{rel}: {e}"))),
        Ok(m) if m.file_type().is_symlink() => Ok(FileText::Link),
        Ok(_) => std::fs::read_to_string(&p)
            .map(FileText::Text)
            .map_err(|e| Failure::Setup(format!("{rel}: {e}"))),
    }
}

impl Ctx {
    /// Every `.rs` file under `src/`, sorted by path, and a violation for each symbolic link found
    /// there, which is not followed. A missing or unreadable `src/` is a setup error.
    pub fn sources(&self) -> Result<(Vec<SourceFile>, Vec<Violation>), Failure> {
        let mut files = Vec::new();
        let mut links = Vec::new();
        let src = self.root.join("src");
        match std::fs::symlink_metadata(&src) {
            Ok(m) if m.file_type().is_symlink() => links.push(src),
            Ok(m) if m.is_dir() => collect_rs(&src, &mut files, &mut links)?,
            Ok(_) => return Err(Failure::Setup("src: not a directory".into())),
            Err(e) => return Err(Failure::Setup(format!("src: {e}"))),
        }
        files.sort();
        links.sort();
        let links = links
            .iter()
            .map(|p| Violation::in_file(&rel_path(&self.root, p), LINK_MESSAGE))
            .collect();
        let files = files
            .into_iter()
            .map(|p| {
                let raw = std::fs::read_to_string(&p)
                    .map_err(|e| Failure::Setup(format!("{}: {e}", p.display())))?;
                let rel = rel_path(&self.root, &p);
                let tokens = crate::scan::tokens(&crate::scan::strip(&raw));
                Ok(SourceFile { rel, tokens })
            })
            .collect::<Result<_, Failure>>()?;
        Ok((files, links))
    }
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>, links: &mut Vec<PathBuf>) -> Result<(), Failure> {
    let setup = |e: std::io::Error| Failure::Setup(format!("{}: {e}", dir.display()));
    for e in std::fs::read_dir(dir).map_err(setup)? {
        let e = e.map_err(setup)?;
        let p = e.path();
        let kind = e.file_type().map_err(setup)?;
        if kind.is_symlink() {
            links.push(p);
        } else if kind.is_dir() {
            collect_rs(&p, out, links)?;
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    Ok(())
}

/// `message` as one line: line breaks, as in Cargo's error output, become ` / ` (`WSC-018`).
pub fn one_line(message: &str) -> String {
    message
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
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
        run: manifest::one_rune_revision,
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
