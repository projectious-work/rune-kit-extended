//! What the story of the document viewer shows.
//!
//! A story is built from a `Kit` alone, so its document is made here and its views take no input: a
//! handler of a view expects the state in the host, which a story has not.

use rune::{El, col, text};
use rune_kit::Kit;

use super::{DocumentLimits, DocumentOutline, DocumentSearch, DocumentState, DocumentView};
use crate::model::base::ModelError;
use crate::view::tokens::measures;

/// The size of the story.
const VIEW: [f32; 2] = [388.0, 420.0];

const SOURCE: &str = "# Release notes

The **viewer** draws Markdown of anyone. A [link](https://example.org) is only reported.

## Changes

- Search marks every match.
- An image without a resolver is its text: ![A diagram](diagram.png)

## Next

> Nothing loads by itself.
";

fn state() -> Result<DocumentState, ModelError> {
    let mut state = DocumentState::new("document");
    state.set_source(SOURCE, &DocumentLimits::default())?;
    state.set_query("viewer");
    Ok(state)
}

/// A document with its search and outline, for the stories.
pub(in crate::view) fn story_document(kit: &Kit) -> El {
    let state = match state() {
        Ok(state) => state,
        Err(error) => return text(error.to_string()),
    };
    let all = col()
        .size(VIEW[0], VIEW[1])
        .gap(measures(kit).space.related)
        .children([
            DocumentSearch::<DocumentState>::new(|s| s)
                .still()
                .build(&state, kit),
            DocumentOutline::<DocumentState>::new(|s| s).build(&state, kit),
            DocumentView::<DocumentState>::new().build(&state, kit),
        ]);
    all.inert()
}
