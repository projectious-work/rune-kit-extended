//! Runs a TeX file and prints its log: `cargo run -p rune-kit-extended-tex --example tex_log a.tex`.
//! With a second word after the name, files are read byte by byte, which LaTeX for pdfTeX expects.
#![allow(clippy::disallowed_methods)] // A program around the engine reads the files.

mod folder;

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let file = PathBuf::from(std::env::args().nth(1).unwrap_or_default());
    let outcome = folder::run_file(&file, std::env::args().nth(2).is_some())?;
    println!("{}", outcome.log);
    println!("{}", outcome.stop);
    Ok(())
}
