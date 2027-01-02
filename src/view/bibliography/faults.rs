//! `FaultList`: what could not be read in a file.

use crate::view::tokens::Readable;
use rune::{El, col, text};
use rune_kit::Kit;

use super::list::quiet;
use crate::model::base::effort::brief;
use crate::model::bibliography::{BibliographyFault, BibliographyProblem};
use crate::view::messages::{BibliographyMessages, fill};
use crate::view::tokens::measures;

/// The most mistakes that are shown.
const SHOWN: usize = 20;

/// The mistakes in a file with their lines, so that its owner can correct them.
#[must_use = "build gives the element"]
pub struct FaultList<'a> {
    faults: &'a [BibliographyFault],
}

impl<'a> FaultList<'a> {
    /// The mistakes of [`BibliographyReading::faults`](crate::model::bibliography::BibliographyReading).
    pub fn new(faults: &'a [BibliographyFault]) -> FaultList<'a> {
        FaultList { faults }
    }

    /// The words for a mistake.
    pub fn words(fault: &BibliographyFault, kit: &Kit) -> String {
        let messages = kit.ext::<BibliographyMessages>();
        let what = match fault.problem {
            BibliographyProblem::NoKey => &messages.fault_no_key,
            BibliographyProblem::KeyTwice => &messages.fault_key_twice,
            BibliographyProblem::Open => &messages.fault_open,
            BibliographyProblem::Separator => &messages.fault_separator,
            BibliographyProblem::Field => &messages.fault_field,
            BibliographyProblem::UnknownWord => &messages.fault_unknown_word,
            BibliographyProblem::FieldTwice => &messages.fault_field_twice,
            BibliographyProblem::TooManyFields => &messages.fault_many_fields,
            BibliographyProblem::TooMany => &messages.fault_many,
        };
        let line = fault.line.to_string();
        match &fault.key {
            Some(key) => {
                let key = brief(key.clone());
                let values = [("line", line.as_str()), ("key", &key), ("what", what)];
                fill(&messages.fault_of, &values)
            }
            None => fill(&messages.fault, &[("line", &line), ("what", what)]),
        }
    }

    /// The element; nothing for a file without mistakes.
    pub fn build(self, kit: &Kit) -> Option<El> {
        if self.faults.is_empty() {
            return None;
        }
        let messages = kit.ext::<BibliographyMessages>();
        let layout = measures(kit);
        let count = self.faults.len().to_string();
        let title = fill(&messages.faults, &[("count", &count)]);
        let lines = self.faults.iter().take(SHOWN).map(|fault| {
            quiet(kit, FaultList::words(fault, kit))
                .role("listitem")
                .wrap_anywhere()
                .self_stretch()
        });
        let left = self.faults.len().saturating_sub(SHOWN);
        let more = (left > 0).then(|| {
            let left = left.to_string();
            quiet(kit, fill(&messages.faults_more, &[("count", &left)]))
        });
        Some(
            col()
                .role("list")
                .label(title.clone())
                .self_stretch()
                .gap(layout.space.control)
                .child(
                    text(title)
                        .readable(kit)
                        .font(kit.ty.ui_medium)
                        .color(kit.c.text_base)
                        .wrap(),
                )
                .children(lines.collect::<Vec<_>>())
                .children(more),
        )
    }
}
