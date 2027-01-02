//! A TeX engine without a window: it reads TeX and does what the original does.
//!
//! This first part reads tokens, expands macros, works out conditions and expressions, and carries
//! out assignments. Boxes, fonts, paragraphs, formulas and pages follow. The engine reads no file
//! and no clock by itself: a [`Host`] gives it the files, and [`Limits`] end a document that would
//! run for ever.

#![forbid(unsafe_code)]

mod align;
mod arith;
mod build;
mod condition;
mod define;
mod engine;
mod execute;
mod expand;
mod expression;
mod font;
mod fonts;
mod host;
mod hyphen;
mod input;
mod list;
mod math;
mod meaning;
mod mlist;
mod noad;
mod node;
mod pack;
mod page;
mod paragraph;
mod param;
mod prim;
mod scan;
mod ship;
mod show;
mod show_box;
mod table;
mod token;
mod word;
mod write;

pub use host::{Clock, Host, Limits, Stop};

/// What a run gave.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Outcome {
    /// What TeX writes to its log and the screen.
    pub log: String,
    /// The mistakes of the document, each with the line it was found in.
    pub errors: Vec<String>,
    /// How many pages the document gave out.
    pub pages: u32,
    /// Why the run ended; [`Stop::End`] if the document came to its end.
    pub stop: Stop,
}

/// Runs a document with the commands of TeX and e-TeX alone, without any format.
pub fn run(host: &mut dyn Host, source: &[u8], job: &str, clock: Clock, limits: Limits) -> Outcome {
    let mut machine = engine::Machine::new(host, limits, clock, job);
    let result = machine
        .push_file(source.to_vec(), true, false)
        .and_then(|()| machine.run());
    let mut stop = result.err().unwrap_or(Stop::End);
    if stop == Stop::End
        && let Err(e) = machine.unfinished()
    {
        stop = e;
    }
    for n in 0..16 {
        machine.close_output(n);
    }
    Outcome {
        log: std::mem::take(&mut machine.streams.log),
        errors: std::mem::take(&mut machine.streams.errors),
        pages: machine.page.shipped,
        stop,
    }
}
