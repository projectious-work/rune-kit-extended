//! A TeX engine without a window: it reads TeX and does what the original does.
//!
//! It knows the commands of TeX, e-TeX and pdfTeX and gives finished pages as plain data, a
//! [`Drawing`](drawing::Drawing). The engine reads no file and no clock by itself: a [`Host`] gives it the files, and [`Limits`] end a
//! document that would run for ever.

#![forbid(unsafe_code)]

mod align;
mod arith;
mod build;
mod canvas;
mod canvas_text;
mod cff;
mod condition;
mod define;
pub mod drawing;
mod engine;
mod execute;
mod expand;
mod expression;
mod file_font;
mod filter;
mod font;
mod fonts;
mod format;
mod function;
mod held;
mod host;
mod hyphen;
mod image;
mod inflate;
mod input;
mod letters;
mod list;
mod math;
mod meaning;
mod microtype;
mod mlist;
mod noad;
mod node;
mod pack;
mod page;
mod paragraph;
mod param;
mod pdf;
mod pdf_file;
mod prim;
mod random;
mod raster;
mod regex;
mod scan;
mod script;
mod shading;
mod ship;
mod show;
mod show_box;
mod space;
mod table;
mod token;
mod truetype;
mod type1;
mod word;
mod work;
mod write;

pub use host::{Clock, Host, Limits, Stop};

/// A document and how it is to be run.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Job<'a> {
    /// The text of the document.
    pub source: &'a [u8],
    /// Its name without an ending, which `\jobname` gives.
    pub name: &'a str,
    /// The day and the time that it sees.
    pub clock: Clock,
    /// How much it may use.
    pub limits: Limits,
    /// Whether each byte of a file is a sign of its own, as LaTeX expects it from pdfTeX. Otherwise
    /// files are read as UTF-8.
    pub bytes: bool,
    /// The state that an earlier run stored with `\dump` ([`Outcome::format`]).
    pub format: Option<&'a [u8]>,
}

impl<'a> Job<'a> {
    /// A document without a name on the first day of 1970, whose files are read as UTF-8.
    #[must_use]
    pub fn new(source: &'a [u8]) -> Job<'a> {
        Job {
            source,
            name: "texput",
            clock: Clock {
                year: 1970,
                month: 1,
                day: 1,
                minutes: 0,
            },
            limits: Limits::default(),
            bytes: false,
            format: None,
        }
    }
}

/// What a run gave.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Outcome {
    /// What TeX writes to its log and the screen.
    pub log: String,
    /// The mistakes of the document, each with the line it was found in.
    pub errors: Vec<String>,
    /// The finished pages.
    pub drawing: drawing::Drawing,
    /// The files that the host did not have: metrics and outlines of fonts, pictures and lists.
    pub missing: Vec<String>,
    /// The state after `\dump`, to begin later documents with.
    pub format: Option<Vec<u8>>,
    /// Why the run ended; [`Stop::End`] if the document came to its end.
    pub stop: Stop,
}

/// Runs a document: with the commands of TeX, e-TeX and pdfTeX alone, or with a stored state.
pub fn run(host: &mut dyn Host, job: &Job) -> Outcome {
    let mut machine = engine::Machine::new(host, job);
    let result = start(&mut machine, job).and_then(|()| machine.run());
    let mut stop = result.err().unwrap_or(Stop::End);
    if stop == Stop::End
        && let Err(e) = machine.unfinished()
    {
        stop = e;
    }
    for n in 0..16 {
        machine.close_output(n);
    }
    machine.finish_outline();
    let boxes = machine.kept_boxes();
    let whole = script::draw_all(
        &machine.scripts,
        (&machine.pdf, &boxes),
        &machine.documents,
        &job.limits,
        Box::new(|name| machine.host.read(name)),
        &mut machine.drawing,
    );
    if !whole && stop == Stop::End {
        stop = Stop::Limit("drawings");
    }
    let text = |t: String| {
        if job.bytes {
            read_bytes(&pdf::bytes_of(&t))
        } else {
            t
        }
    };
    let errors = std::mem::take(&mut machine.streams.errors);
    Outcome {
        log: text(std::mem::take(&mut machine.streams.log)),
        errors: errors.into_iter().map(text).collect(),
        drawing: std::mem::take(&mut machine.drawing),
        missing: std::mem::take(&mut machine.missing),
        format: machine.format.take(),
        stop,
    }
}

/// Gets ready to read the document.
fn start(machine: &mut engine::Machine, job: &Job) -> Result<(), Stop> {
    if let Some(format) = job.format {
        if machine.take_stored(format).is_none() {
            return Err(Stop::Format);
        }
        machine.set_date();
    }
    machine.push_file(job.source.to_vec(), true, false)?;
    match machine.values.toks(param::at::EVERYJOB) {
        Some(tokens) => machine.push_list(tokens),
        None => Ok(()),
    }
}

/// Bytes as text; those that are no UTF-8, such as the codes of letters in old fonts, one by one.
fn read_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for part in bytes.utf8_chunks() {
        out.push_str(part.valid());
        out.extend(part.invalid().iter().map(|b| char::from(*b)));
    }
    out
}
