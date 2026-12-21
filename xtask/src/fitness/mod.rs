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
    /// Every `.rs` file under `src/`, sorted by path.
    pub fn sources(&self) -> Result<Vec<SourceFile>, String> {
        let mut files = Vec::new();
        collect_rs(&self.root.join("src"), &mut files)?;
        files.sort();
        files
            .into_iter()
            .map(|p| {
                let raw =
                    std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                let rel = rel_path(&self.root, &p);
                let tokens = crate::scan::tokens(&crate::scan::strip(&raw));
                Ok(SourceFile { rel, tokens })
            })
            .collect()
    }
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for e in entries {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.is_dir() {
            collect_rs(&p, out)?;
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    Ok(())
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
    /// The check. `Err` means the function could not run, which fails it.
    pub run: fn(&Ctx) -> Result<Vec<Violation>, String>,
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
