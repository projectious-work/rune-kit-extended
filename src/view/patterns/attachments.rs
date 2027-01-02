//! `AttachmentStrip`: the files that go with a message (`talks`).

use std::rc::Rc;

use rune::{El, Icon, Tx, TxHandler, col, icon, row, text};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit, Progress, glyphs};

use super::signs;
use crate::model::base::Id;
use crate::model::base::effort::{Room, name as short};
use crate::model::base::unseen::revealed_name;
use crate::model::form::{Attachment, AttachmentState};
use crate::view::messages::{AttachmentMessages, fill};
use crate::view::tokens::{Readable, caption, measures};

/// The widest attachment, in points.
const WIDEST: f32 = 280.0;

/// An arrow into a tray: save it.
static SAVE: Icon = Icon {
    name: "attachment-save",
    view: 16.0,
    body: r#"<path d="M8 2.5V10M4.8 7L8 10.2L11.2 7M3 11.5V13.3H13V11.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// What the user wants with an attachment. The host does it, or not.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttachmentEvent {
    /// Show it.
    Opened(Id),
    /// Put it into a file.
    Saved(Id),
    /// Take it away from the message.
    Removed(Id),
    /// Try again to bring one that failed.
    Retried(Id),
}

type Handler<S> = Rc<dyn Fn(&mut S, AttachmentEvent, &mut Tx)>;

/// The files of a message, each with its name, its size and how it stands. It only has the buttons
/// that the host asks for, and opens, loads and saves nothing itself.
///
/// ```
/// # use rune_kit_extended::model::form::{Attachment, AttachmentState};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::patterns::{AttachmentEvent, AttachmentStrip};
/// struct App {
///     files: Vec<Attachment>,
/// }
/// let offer = Attachment::new("1", "offer.pdf").detail("240 KB");
/// let app = App { files: vec![offer.state(AttachmentState::Running(Some(0.4)))] };
/// let element = AttachmentStrip::new("files", &app.files)
///     .removes(true)
///     .on_event(|app: &mut App, event, _| {
///         if let AttachmentEvent::Removed(id) = event {
///             app.files.retain(|file| file.id != id);
///         }
///     })
///     .build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct AttachmentStrip<'a, S> {
    key: String,
    files: &'a [Attachment],
    opens: bool,
    saves: bool,
    removes: bool,
    retries: bool,
    emit: Option<Handler<S>>,
}

impl<'a, S: 'static> AttachmentStrip<'a, S> {
    /// These files. `key` starts the keys of the elements.
    pub fn new(key: impl Into<String>, files: &'a [Attachment]) -> AttachmentStrip<'a, S> {
        AttachmentStrip {
            key: key.into(),
            files,
            opens: false,
            saves: false,
            removes: false,
            retries: false,
            emit: None,
        }
    }

    /// Whether a press on a file that is there opens it.
    pub fn opens(mut self, on: bool) -> Self {
        self.opens = on;
        self
    }

    /// Whether a file that is there has a button that saves it.
    pub fn saves(mut self, on: bool) -> Self {
        self.saves = on;
        self
    }

    /// Whether each file has a button that takes it away.
    pub fn removes(mut self, on: bool) -> Self {
        self.removes = on;
        self
    }

    /// Whether a file that failed has a button that tries it again.
    pub fn retries(mut self, on: bool) -> Self {
        self.retries = on;
        self
    }

    /// Reports what the user wants. Without it there are no buttons.
    pub fn on_event(mut self, f: impl Fn(&mut S, AttachmentEvent, &mut Tx) + 'static) -> Self {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The element; an empty row without files.
    pub fn build(self, kit: &Kit) -> El {
        self.build_within(kit, &Room::new())
    }

    /// The same as one part of a view whose texts share `room`.
    pub(in crate::view) fn build_within(self, kit: &Kit, room: &Room) -> El {
        let messages = kit.ext::<AttachmentMessages>();
        let all = self.files.iter();
        let all: Vec<El> = all.map(|f| self.file(f, kit, room, &messages)).collect();
        row()
            .key(self.key.clone())
            .role("list")
            .label(messages.list.clone())
            .max_w_full()
            .flex_wrap()
            .gap(measures(kit).space.related)
            .children(all)
    }

    fn press(&self, event: AttachmentEvent) -> Option<TxHandler> {
        let emit = self.emit.clone()?;
        Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            emit(s, event.clone(), tx);
        }))
    }

    fn button(
        &self,
        kit: &Kit,
        (key, sign): (String, &'static Icon),
        name: String,
        event: AttachmentEvent,
    ) -> Option<El> {
        let target = measures(kit).target;
        let button = IconButton::new(sign)
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .help(name.clone())
            .on_press(self.press(event)?)
            .build(kit);
        let button = button.min_h(target).min_w(target);
        Some(button.label(name).key(key))
    }

    fn file(&self, file: &Attachment, kit: &Kit, room: &Room, messages: &AttachmentMessages) -> El {
        let layout = measures(kit);
        let key = format!("{}/file/{}", self.key, file.id.key_part());
        let part = |part: &str| format!("{key}/{part}");
        let name = file_name(&file.name, room);
        let called = |words: &str| fill(words, &[("name", &name)]);
        let id = || file.id.clone();
        let ready = file.is_ready();
        let retry = (self.retries && matches!(file.state, AttachmentState::Failed(_))).then(|| {
            let sign = (part("retry"), &signs::RESET);
            let event = AttachmentEvent::Retried(id());
            self.button(kit, sign, called(&messages.retry), event)
        });
        let save = (self.saves && ready).then(|| {
            let event = AttachmentEvent::Saved(id());
            self.button(kit, (part("save"), &SAVE), called(&messages.save), event)
        });
        let remove = self.removes.then(|| {
            let sign = (part("remove"), &glyphs::CLOSE);
            let event = AttachmentEvent::Removed(id());
            self.button(kit, sign, called(&messages.remove), event)
        });
        let opens = (self.opens && ready).then(|| self.press(AttachmentEvent::Opened(id())));
        let mut words = words(file, &name, kit, room, messages)
            .key(part("name"))
            .min_h(layout.size.row.max(layout.target))
            .px(layout.space.related)
            .py(layout.space.hairline)
            .radius(layout.shape.control);
        if let Some(press) = opens.flatten() {
            words = words
                .role("button")
                .label(called(&messages.open))
                .focusable(true)
                .press_on_return()
                .hover_fill(kit.c.hover)
                .on_press(press);
        }
        row()
            .key(key.clone())
            .role("listitem")
            .label(name.clone())
            .items_center()
            .gap(layout.space.related)
            .shrink()
            .max_w(WIDEST)
            .radius(layout.shape.control)
            .border(layout.shape.line, kit.c.border_base)
            .fill(kit.c.bg_base)
            .child(words)
            .children(retry.flatten())
            .children(save.flatten())
            .children(remove.flatten())
    }
}

/// The name of a file. A long one is shortened before its ending, which says what the file is.
fn file_name(name: &str, room: &Room) -> String {
    /// The most letters of an ending.
    const ENDING: usize = 12;
    /// How many last letters of a name without an ending stay.
    const LAST: usize = 8;
    let name = revealed_name(name.trim());
    // Some systems pass over dots and spaces at the end.
    let core = name.trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    let dot = core.rfind('.');
    let dot = dot.filter(|&at| core[at..].chars().count() <= ENDING + 1);
    let last = || core.char_indices().rev().nth(LAST - 1);
    let at = dot.unwrap_or_else(|| last().map_or(0, |(at, _)| at));
    let (start, ending) = core.split_at(at);
    let rest = &name[core.len()..];
    let rest = if rest.chars().count() > 3 {
        "…"
    } else {
        rest
    };
    let start = room.text(short(start).into_owned());
    if room.takes(ending) {
        format!("{start}{ending}{rest}")
    } else {
        // What a system acts on is written in these letters.
        let ending: String = ending.chars().filter(char::is_ascii).collect();
        format!("{start}…{ending}{rest}")
    }
}

/// The sign, the name and what stands below it.
fn words(
    file: &Attachment,
    name: &str,
    kit: &Kit,
    room: &Room,
    messages: &AttachmentMessages,
) -> El {
    let layout = measures(kit);
    let free = |words: String, color| {
        let words = text(words).readable(kit).font(caption(kit));
        words.color(color).min_w(0.0)
    };
    let small = |words: String, color| free(words, color).single_line().truncate();
    let title = free(name.to_owned(), kit.c.text_base).truncate_middle();
    let detail = room.text(short(&revealed_name(&file.detail)).into_owned());
    let (sign, tint) = match file.state {
        AttachmentState::Failed(_) => (&glyphs::WARNING, kit.c.danger.icon),
        _ => (&glyphs::FILE, kit.c.icon_muted),
    };
    let below = match &file.state {
        AttachmentState::Ready => vec![small(detail, kit.c.text_muted)],
        AttachmentState::Failed(reason) => {
            let reason = room.text(short(&revealed_name(reason)).into_owned());
            let words = fill(&messages.failed, &[("reason", &reason)]);
            vec![free(words, kit.c.danger.fg).wrap()]
        }
        AttachmentState::Running(share) => {
            let share = share.filter(|share| share.is_finite());
            let share = share.map(|share| share.clamp(0.0, 1.0));
            let words = share.map_or_else(
                || messages.running.clone(),
                |share| {
                    let percent = format!("{:.0}", share * 100.0);
                    fill(&messages.running_share, &[("percent", &percent)])
                },
            );
            let bar = Progress::new(share).height(layout.space.hairline);
            let bar = bar.build(kit).label(words.clone()).self_stretch();
            vec![small(words, kit.c.text_muted), bar]
        }
    };
    let below = below.into_iter().filter(|_| {
        // A file that is there and has no size needs no second line.
        !(file.is_ready() && file.detail.is_empty())
    });
    row()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .items_center()
        .gap(layout.space.related)
        .child(icon(sign, layout.icon.regular).color(tint))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(title)
                .children(below),
        )
}

/// The story: one that is there, one on its way and one that failed.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_attachments(kit: &Kit) -> El {
    let files = [
        Attachment::new("1", "offer.pdf").detail("240 KB"),
        Attachment::new("2", "plan.xlsx").state(AttachmentState::Running(Some(0.4))),
        Attachment::new("3", "photo.jpg").state(AttachmentState::Failed("No connection".into())),
    ];
    AttachmentStrip::<()>::new("story-files", &files).build(kit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tlk063_the_ending_of_a_file_stays() {
        let long = "invoice 2027 ".repeat(60);
        let marks = "క్ష్మ్యై".repeat(500);
        for (name, ending) in [
            (format!("{long}.pdf.exe"), ".exe"),
            (format!("{long}.exe ."), ".exe ."),
            (format!("{long}.exe{}", ".".repeat(300)), ".exe…"),
            (format!("{marks}.exe"), ".exe"),
            (format!("{long}.{marks}.exe"), ".exe"),
            (format!("{long}final version"), " version"),
        ] {
            let shown = file_name(&name, &Room::new());
            assert!(shown.ends_with(ending.trim_end()), "{shown}");
            assert!(shown.chars().count() < 230 && shown.contains('…'));
        }
        for name in ["offer.pdf", "notes", "a", "", ".gitignore", "Größe.txt"] {
            assert_eq!(file_name(name, &Room::new()), name);
        }
        // Many files with many marks do not take the ending away either.
        let room = Room::new();
        for _ in 0..200 {
            let shown = file_name(&format!("{marks}.క్ష్మ్exe"), &room);
            assert!(shown.ends_with("exe"), "{shown}");
        }
    }
}
