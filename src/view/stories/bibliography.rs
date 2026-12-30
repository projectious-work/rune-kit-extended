//! The stories of the document with citations (`bibliography@v1`).

use rune::El;
use rune_kit::Kit;

use super::{Story, page};
use crate::view::bibliography::{story_cited, story_faults};

fn cited(kit: &Kit) -> El {
    page(kit, story_cited(kit))
}

fn faults(kit: &Kit) -> El {
    page(kit, story_faults(kit))
}

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            id: "bibliography.cited.numbers",
            component: "CitedView",
            variant: "numbers",
            states: &["one work cited twice"],
            feature: "bibliography",
            fixture: "two works",
            seed: 0,
            controls: &["Tab", "Enter"],
            expected: &[("region", "References"), ("button", "Copy BibTeX")],
            build: cited,
        },
        Story {
            id: "bibliography.faults.three",
            component: "FaultList",
            variant: "three",
            states: &["brace open", "comma missing", "name missing"],
            feature: "bibliography",
            fixture: "a file with mistakes",
            seed: 0,
            controls: &[],
            expected: &[("list", "Mistakes in the file: 3")],
            build: faults,
        },
    ]
}
