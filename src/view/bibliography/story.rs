//! The pictures of this module for the catalogue of stories.

use rune::{El, col, text};
use rune_kit::Kit;

use super::{CitedState, CitedView, FaultList};
use crate::model::base::ModelError;
use crate::model::bibliography::{
    Bibliography, BibliographyLimits, CitationStyle, CitationWords, Entry, EntryKind, Person,
};
use crate::view::document::DocumentLimits;

/// The size of the story.
const VIEW: [f32; 2] = [420.0, 420.0];

const TEXT: &str = "# On order

Clocks need not agree [@lamport78, p. 559], as every author of a manual knows [@lamport78; @knuth84].
";

fn state() -> Result<CitedState, ModelError> {
    let mut works = Bibliography::new();
    works.add(
        Entry::new("lamport78", EntryKind::Article)
            .author(Person::new("Leslie", "Lamport"))
            .date("1978")
            .with("title", "Time, Clocks, and the Ordering of Events")
            .with("journal", "Communications of the ACM")
            .with("pages", "558-565")
            .with("doi", "10.1145/359545.359563"),
    )?;
    works.add(
        Entry::new("knuth84", EntryKind::Book)
            .author(Person::new("Donald E.", "Knuth"))
            .date("1984")
            .with("title", "The TeXbook"),
    )?;
    let mut state = CitedState::new("cited");
    state.set_text(
        TEXT,
        &works,
        &CitationStyle::numbers(),
        &CitationWords::default(),
        &DocumentLimits::default(),
    )?;
    Ok(state)
}

/// A short text with two works.
pub(in crate::view) fn story_cited(kit: &Kit) -> El {
    let state = match state() {
        Ok(state) => state,
        Err(error) => return text(error.to_string()),
    };
    let view = CitedView::new(|s: &CitedState| s, |s: &mut CitedState| s);
    col()
        .size(VIEW[0], VIEW[1])
        .child(view.build(&state, kit))
        .inert()
}

/// The mistakes of a file.
pub(in crate::view) fn story_faults(kit: &Kit) -> El {
    let file =
        "@book{a, title = {One}\n@book{b, title = {Two} year = 1999}\n@book{, title = {Three}}";
    let faults = Bibliography::read(file, &BibliographyLimits::default())
        .map(|read| read.faults)
        .unwrap_or_default();
    col()
        .w(VIEW[0])
        .children(FaultList::new(&faults).build(kit))
}
