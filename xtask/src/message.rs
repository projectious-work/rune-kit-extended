//! What is printed for people: one line, without the absolute paths of this computer, so that output
//! can be compared and shared (`WSC-018`, `output.setup_error`).

use std::path::Path;

/// `message` as one line: line breaks, as in Cargo's error output, become ` / `. Paths below `root`
/// become relative to it, and other absolute paths keep only their last part.
pub fn clean(root: &Path, message: &str) -> String {
    let mut line = message
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" / ");
    let canonical = std::fs::canonicalize(root).ok();
    for dir in canonical.iter().map(|p| p.as_path()).chain([root]) {
        if dir.is_absolute() && dir.parent().is_some() {
            let dir = dir.to_string_lossy();
            line = line.replace(&format!("{dir}/"), "").replace(&*dir, ".");
        }
    }
    shorten_absolute(&line)
}

/// Replaces each remaining absolute path of at least two parts by its last part.
fn shorten_absolute(line: &str) -> String {
    let ends = |c: char| c.is_whitespace() || "\"'`()[]<>,;:".contains(c);
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find('/') {
        let (head, tail) = rest.split_at(at);
        out.push_str(head);
        // In `file:///a/b` the two slashes of the scheme stay.
        let url = out.ends_with("file:") && tail.starts_with("///");
        let starts = url
            || out
                .chars()
                .next_back()
                .is_none_or(|c| c.is_whitespace() || "\"'`([<=".contains(c));
        let end = tail.find(ends).unwrap_or(tail.len());
        let (path, after) = tail.split_at(end);
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        match parts.last() {
            Some(last) if starts && parts.len() > 1 => {
                out.push_str(if url { "//" } else { "" });
                out.push_str(last);
            }
            _ => out.push_str(path),
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_of_the_computer_are_left_out() {
        let root = Path::new("/nowhere/repo");
        assert_eq!(
            clean(
                root,
                "error: /nowhere/repo/Cargo.toml\n  at (/home/x/.cargo/a.rs:3)"
            ),
            "error: Cargo.toml / at (a.rs:3)"
        );
        assert_eq!(
            clean(root, "git+https://a.example/b/c and `//!` in src/a.rs / x"),
            "git+https://a.example/b/c and `//!` in src/a.rs / x"
        );
        assert_eq!(clean(root, "path+file:///tmp/a/b#1"), "path+file://b#1");
    }
}
