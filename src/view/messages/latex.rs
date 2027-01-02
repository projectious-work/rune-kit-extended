//! `LatexMessages`: the texts of the editor for LaTeX (`latex-workbench`).

use rune_kit::{Kit, KitExt};

use super::fill;
use super::texts::texts;
use crate::model::latex::LatexFaultKind;

texts! {
    /// The texts of [`LatexEditor`](crate::view::latex::LatexEditor), in English by default; those of
    /// its help are `NotationMessages`. The `Kit` carries them, so a host replaces them once with
    /// `Kit::with_ext`.
    LatexMessages {
        /// The name of the buttons above the source.
        tools: "Pages",
        /// Makes the pages from the source.
        build: "Build",
        /// While they are made.
        building: "Building…",
        /// Shows the line of the caret on its page.
        show: "Show on page",
        /// After a change since then.
        old: "The pages show an earlier text.",
        /// Below a source in which nothing stays open.
        whole: "No open brackets or environments",
        /// Below a source that is too long to be looked at.
        unchecked: "This text is too long to look for open brackets",
        /// Nothing closes a bracket.
        open_brace: "Nothing closes this bracket",
        /// Nothing opens a bracket.
        loose_brace: "Nothing opens this bracket",
        /// Nothing ends an environment; `{name}`.
        open_environment: "Nothing ends “{name}”",
        /// An end without a beginning; `{name}`.
        loose_end: "“{name}” ends here but never began",
        /// An end with another name; `{open}` and `{end}`.
        other_end: "“{end}” ends here, but “{open}” is open",
        /// Nothing ends a formula in its paragraph.
        open_formula: "Nothing ends this formula in its paragraph",
        /// The name of the quick look.
        preview: "At the caret",
        /// The quick look cannot show a drawing.
        drawing_later: "This drawing shows on the pages after a build.",
        /// The quick look cannot show a drawing, whose code it reads; `{reason}`.
        drawing_fault: "No quick look at this drawing: {reason}",
        /// The quick look shows a drawing but for a part of it; `{reason}`.
        drawing_part: "Not all of it shows here: {reason}",
        /// The quick look cannot show a formula; `{reason}`.
        formula_later: "No quick look at this formula: {reason}",
        /// Before the first build.
        not_built: "Not built yet",
        /// After a build without problems.
        no_problems: "No problems",
        /// How many there are: `{errors}` and `{warnings}`.
        problems: "Errors: {errors}, warnings: {warnings}",
        /// Problems that the list leaves out; `{count}`.
        more: "And {count} more",
        /// An error.
        error: "Error",
        /// A warning.
        warning: "Warning",
        /// A line that is too full or too empty.
        layout: "Layout",
        /// The place of a problem in the open file; `{line}`.
        line: "Line {line}",
        /// The place in another file; `{file}` and `{line}`.
        place: "{file}, line {line}",
        /// A problem with the words of the source at which it was found: `{words}` and `{near}`.
        near: "{words} ({near})",
    }
}

impl LatexMessages {
    /// What stays open in a source, in words.
    pub fn fault(&self, kind: &LatexFaultKind) -> String {
        match kind {
            LatexFaultKind::OpenBrace => self.open_brace.clone(),
            LatexFaultKind::LooseBrace => self.loose_brace.clone(),
            LatexFaultKind::OpenEnvironment(name) => {
                fill(&self.open_environment, &[("name", name)])
            }
            LatexFaultKind::LooseEnd(name) => fill(&self.loose_end, &[("name", name)]),
            LatexFaultKind::OtherEnd { open, end } => {
                fill(&self.other_end, &[("open", open), ("end", end)])
            }
            LatexFaultKind::OpenFormula => self.open_formula.clone(),
        }
    }
}
