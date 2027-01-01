//! The page `comments`: a document beside its conversations. The gallery is the host: it keeps the
//! conversations in memory and gives the places of the document their identities.

use std::collections::HashMap;

use rune::{El, Tx, col, row, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::editor::TextPlace;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::comments::{
    Comment, CommentBadge, CommentEvent, CommentThread, Comments, CommentsState,
};
use rune_kit_extended::view::editor::{BlockEditor, BlockEditorEvent, BlockEditorState};
use rune_kit_extended::view::tokens::Design;

use super::super::{Gallery, layout, phone, space};

const TEXT: &str = "\
# Plan for the summer fair

The fair opens on 4 July at ten. We expect about 300 guests, and twice as many if the sun shines.

## What we need

- Eight tables from the parish hall
- A tent for the band
- Water and power beside the stage

## Money

The entrance is free. The stalls pay 20 euros each, which covers the tent.
";

/// The words of the conversations at the start: who wrote when what.
type Said = (&'static str, &'static str, &'static str);
const START: [(&str, &[Said]); 3] = [
    (
        "about 300 guests",
        &[
            (
                "Ada Lind",
                "Mon 09:12",
                "Last year we had 420. Should we plan for more chairs?",
            ),
            (
                ME,
                "Mon 09:40",
                "Good point. I ask the parish hall for forty more.",
            ),
        ],
    ),
    (
        "A tent for the band",
        &[(
            "Ben Okafor",
            "Mon 11:05",
            "The small one is torn. The large one is free on that day.",
        )],
    ),
    (
        "20 euros each",
        &[(
            "Chris Vega",
            "Tue 08:30",
            "The bakers ask whether they may pay afterwards.",
        )],
    ),
];

/// Who writes in the gallery.
const ME: &str = "You";
/// The mark of the words that a new comment is about.
const DRAFT: &str = "draft";
/// The conversation about the record, and its name.
const RECORD: (&str, &str) = ("record", "Booking: parish hall");

/// The state of the page.
pub struct Talk {
    pub(in crate::app) editor: BlockEditorState,
    pub(in crate::app) state: CommentsState,
    threads: Vec<CommentThread>,
    /// The places of conversations that are done, whose words are not marked.
    kept: HashMap<Id, TextPlace>,
    /// Whether the new comment is about the record.
    of_record: bool,
    next: u32,
}

impl Talk {
    pub fn new() -> Talk {
        let mut editor = BlockEditorState::new("notes");
        let _ = editor.open_markdown(TEXT);
        let mut talk = Talk {
            editor,
            state: CommentsState::new("comments"),
            threads: Vec::new(),
            kept: HashMap::new(),
            of_record: false,
            next: 0,
        };
        for (words, said) in START {
            let id = talk.identity();
            let found = talk.editor.document().blocks().iter().find_map(|block| {
                let from = block.text.text().find(words)?;
                let place = TextPlace::new(block.text.text(), from..from + words.len())?;
                Some(place.within(block.id, None))
            });
            if let Some(place) = found {
                talk.editor.add_place(id.clone(), place);
            }
            let comments = said.iter().map(|(author, when, text)| {
                let id = talk.identity();
                comment(id, author, when, (*text).into())
            });
            let comments = comments.collect();
            talk.threads.push(thread(id, words, comments));
        }
        talk.show();
        talk
    }

    fn identity(&mut self) -> Id {
        self.next += 1;
        Id::new(format!("c{}", self.next))
    }

    /// Gives the conversations to the column.
    fn show(&mut self) {
        let places = self.editor.places();
        for thread in &mut self.threads {
            let place = places.iter().find(|(id, _)| *id == thread.id);
            thread.lost = place.is_some_and(|(_, place)| place.is_lost());
        }
        let _ = self.state.set_threads(self.threads.clone());
    }

    fn wrote(&mut self, event: BlockEditorEvent, tx: &mut Tx) {
        match event {
            BlockEditorEvent::Changed => self.show(),
            BlockEditorEvent::Save { request, .. } => {
                let _ = self.editor.saved(request);
            }
            BlockEditorEvent::CommentWanted(place) => {
                if self.state.start(place.quote.clone(), tx) {
                    self.of_record = false;
                    self.editor.add_place(Id::new(DRAFT), place);
                }
            }
            BlockEditorEvent::PlaceReached(id) => {
                self.state.show(&id, tx);
            }
            _ => {}
        }
    }

    /// The button of the record: its conversation, or a new one.
    fn record(&mut self, tx: &mut Tx) {
        if !self.state.show(&Id::new(RECORD.0), tx) && self.state.start(RECORD.1, tx) {
            self.editor.remove_place(&Id::new(DRAFT));
            self.of_record = true;
        }
    }

    fn said(&mut self, event: CommentEvent, tx: &mut Tx) {
        let request = match event {
            CommentEvent::Add { request, text } => {
                self.add(text);
                request
            }
            CommentEvent::Reply {
                request,
                thread,
                text,
            } => {
                let id = self.identity();
                if let Some(thread) = self.thread(&thread) {
                    thread.comments.push(comment(id, ME, "just now", text));
                }
                request
            }
            CommentEvent::Edit {
                request,
                thread,
                comment,
                text,
            } => {
                let thread = self.thread(&thread);
                let own = thread.and_then(|t| t.comments.iter_mut().find(|c| c.id == comment));
                if let Some(own) = own {
                    (own.text, own.edited) = (text, true);
                }
                request
            }
            CommentEvent::Delete {
                request,
                thread,
                comment,
            } => {
                self.delete(&thread, &comment);
                request
            }
            CommentEvent::Resolve {
                request,
                thread,
                resolved,
            } => {
                self.resolve(&thread, resolved);
                request
            }
            CommentEvent::Opened(id) => {
                self.editor.show_place(&id, tx);
                return;
            }
            CommentEvent::Discarded => {
                self.editor.remove_place(&Id::new(DRAFT));
                return;
            }
            _ => return,
        };
        let _ = self.state.done(request);
        self.show();
    }

    fn thread(&mut self, id: &Id) -> Option<&mut CommentThread> {
        self.threads.iter_mut().find(|t| t.id == *id)
    }

    fn add(&mut self, text: String) {
        let first = comment(self.identity(), ME, "just now", text);
        if self.of_record {
            let id = Id::new(RECORD.0);
            self.threads.push(thread(id, RECORD.1, vec![first]));
            return;
        }
        let (id, draft) = (self.identity(), Id::new(DRAFT));
        let places = self.editor.places();
        let Some((_, place)) = places.into_iter().find(|(id, _)| *id == draft) else {
            return;
        };
        self.threads
            .push(thread(id.clone(), &place.quote, vec![first]));
        self.editor.remove_place(&draft);
        self.editor.add_place(id, place);
    }

    fn delete(&mut self, thread: &Id, comment: &Id) {
        let Some(own) = self.thread(thread) else {
            return;
        };
        if own.comments.first().is_some_and(|c| c.id == *comment) {
            self.threads.retain(|t| t.id != *thread);
            self.editor.remove_place(thread);
            self.kept.remove(thread);
        } else {
            own.comments.retain(|c| c.id != *comment);
        }
    }

    fn resolve(&mut self, id: &Id, resolved: bool) {
        if let Some(thread) = self.thread(id) {
            thread.resolved = resolved;
        }
        if resolved {
            let places = self.editor.places();
            let place = places.into_iter().find(|(own, _)| own == id);
            if let Some((id, place)) = place {
                self.editor.remove_place(&id);
                self.kept.insert(id, place);
            }
        } else if let Some(place) = self.kept.remove(id) {
            self.editor.add_place(id.clone(), place);
        }
    }
}

fn comment(id: Id, author: &str, when: &str, text: String) -> Comment {
    Comment {
        id,
        author: author.into(),
        when: when.into(),
        text,
        edited: false,
        own: author == ME,
    }
}

fn thread(id: Id, about: &str, comments: Vec<Comment>) -> CommentThread {
    CommentThread {
        id,
        about: about.into(),
        lost: false,
        resolved: false,
        comments,
    }
}

/// The page; the menus of the editor go to `layer`.
pub fn page(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    let talk = &state.editors.talk;
    let narrow = state.room.get() < space::NARROW;
    let editor = BlockEditor::new(
        |s: &Gallery| &s.editors.talk.editor,
        |s: &mut Gallery| &mut s.editors.talk.editor,
    )
    .stacked(narrow)
    .comment_button(true)
    .on_event(|s, event, tx| s.editors.talk.wrote(event, tx))
    .build(state, k, layer);
    let pane = Comments::new(
        |s: &Gallery| &s.editors.talk.state,
        |s: &mut Gallery| &mut s.editors.talk.state,
    )
    .on_event(|s, event, tx| s.editors.talk.said(event, tx))
    .build(state, k);
    let line = k.ext::<Design>().shape.line;
    let frame = |part: El| {
        col()
            .min_w(0.0)
            .min_h(0.0)
            .radius(k.radius.xl)
            .fill(k.c.bg_base)
            .border(line, k.c.border_muted)
            .padding(line)
            .clip_rounded(k.radius.xl)
            .child(part)
    };
    let record = talk.threads.iter().find(|t| t.id == Id::new(RECORD.0));
    let count = record.map_or(0, |t| t.comments.len());
    let badge = CommentBadge::new(count)
        .on_press(|s: &mut Gallery, tx: &mut Tx| s.editors.talk.record(tx))
        .build(k)
        .key("comments/record");
    let record = row()
        .gap(space::of(k).related)
        .items_center()
        .child(
            text(RECORD.1)
                .font(k.ty.ui)
                .color(k.c.text_base)
                .selectable(true)
                .selection_color(k.selection()),
        )
        .child(badge);
    let controls = Some(layout::controls(k, [record]));
    if phone::compact(k).on {
        // Both keep a height that can be used, and the page scrolls.
        return col()
            .w_full()
            .gap(space::of(k).group)
            .children(controls)
            .child(frame(editor).w_full().h(PART))
            .child(frame(pane).w_full().h(PART));
    }
    if narrow {
        let both = col()
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .gap(space::of(k).group)
            .child(frame(editor).self_stretch().h(0.0).grow(1.0))
            .child(frame(pane).self_stretch().h(0.0).grow(1.0));
        return layout::work(k, controls, both, None);
    }
    let editor = frame(editor).self_stretch().grow(1.0);
    layout::work(
        k,
        controls,
        editor,
        Some(frame(pane).w(WIDTH).self_stretch()),
    )
}

/// The height of the document and of the conversations on a phone, in points.
const PART: f32 = 460.0;
/// The width of the conversations beside the document, in points.
const WIDTH: f32 = 340.0;
