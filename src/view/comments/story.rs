//! The picture of the comments (`comments`).

use rune::{El, col};
use rune_kit::Kit;

use super::state::{Comment, CommentFilter, CommentThread, CommentsState};
use super::{CommentBadge, Comments};
use crate::model::base::Id;
use crate::view::tokens::measures;

fn comment(id: &str, author: &str, when: &str, text: &str, own: bool) -> Comment {
    Comment {
        id: Id::new(id),
        author: author.into(),
        when: when.into(),
        text: text.into(),
        edited: own,
        own,
    }
}

/// Three conversations and the button of a record.
pub(in crate::view) fn story_comments(kit: &Kit) -> El {
    let thread = |id: &str, about: &str, comments| CommentThread {
        id: Id::new(id),
        about: about.into(),
        lost: false,
        resolved: false,
        comments,
    };
    let mut state = CommentsState::new("comments");
    let first = vec![
        comment("a", "Ada Lind", "09:12", "Is the date fixed?", false),
        comment("b", "Ben Okafor", "09:40", "Yes, since Monday.", true),
    ];
    let mut gone = thread(
        "gone",
        "the old lift",
        vec![comment("c", "Ada Lind", "10:05", "Who repairs it?", false)],
    );
    gone.lost = true;
    let mut done = thread(
        "done",
        "Papers signed",
        vec![comment("d", "Chris Vega", "10:20", "All here.", false)],
    );
    done.resolved = true;
    let _ = state.set_threads(vec![thread("open", "12 May", first), gone, done]);
    state.set_filter(CommentFilter::All);
    state.active = Some(Id::new("open"));
    let pane = Comments::new(|s: &CommentsState| s, |s| s)
        .still()
        .draw(&state, kit);
    col()
        .w(WIDTH)
        .gap(measures(kit).space.group)
        .child(CommentBadge::new(3).build(kit).key("comments/count"))
        .child(col().w_full().h(HEIGHT).child(pane))
}

/// The size of the picture, in points.
const WIDTH: f32 = 340.0;
const HEIGHT: f32 = 860.0;
