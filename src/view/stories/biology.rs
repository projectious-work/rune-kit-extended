//! The stories of the notations of biology (`biological-notation@v1`).

use rune::El;
use rune_kit::Kit;

use super::{Story, page};
use crate::view::biology::{story_alignment, story_pedigree, story_phylogeny, story_wheel};

fn alignment(kit: &Kit) -> El {
    page(kit, story_alignment(kit))
}

fn wheel(kit: &Kit) -> El {
    page(kit, story_wheel(kit))
}

fn phylogeny(kit: &Kit) -> El {
    page(kit, story_phylogeny(kit))
}

fn pedigree(kit: &Kit) -> El {
    page(kit, story_pedigree(kit))
}

const fn story(id: &'static str, variant: &'static str, build: fn(&Kit) -> El) -> Story {
    Story {
        id,
        component: "NotationView",
        variant,
        states: &[],
        feature: "biology",
        fixture: "fixed notations",
        seed: 0,
        controls: &["Arrows", "Home", "End", "Escape"],
        expected: &[],
        build,
    }
}

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            states: &["residue selected", "logo"],
            expected: &[("list-box", "Globins"), ("toolbar", "Actions")],
            ..story("biology.notation.alignment", "alignment", alignment)
        },
        Story {
            states: &["residue selected", "wheel"],
            expected: &[("list-box", "Helix")],
            ..story("biology.notation.membrane", "membrane", wheel)
        },
        Story {
            states: &["tip selected"],
            expected: &[("list-box", "Apes")],
            controls: &["Arrows", "Home", "End", "Enter", "Space", "Escape"],
            ..story("biology.notation.phylogeny", "phylogeny", phylogeny)
        },
        Story {
            states: &["person selected"],
            expected: &[("list-box", "Family")],
            ..story("biology.notation.pedigree", "pedigree", pedigree)
        },
    ]
}
