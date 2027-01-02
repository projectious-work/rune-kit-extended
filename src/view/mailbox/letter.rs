//! An open message: its head, its files and its text.

use std::rc::Rc;

use rune::{El, GrowthSpec, Image, ScrollSpec, Tx, col, icon, row, text};
use rune_kit::{ButtonVariant, IconButton, IconButtonVariant, Kit, glyphs};

use super::action::{MailAction, MailEvent};
use super::markdown::ready;
use super::parts::{
    FLAG, FLAGGED, PEN, READ, Times, UNREAD, address_whole, doing, label, named, quiet, said,
    subject, who, with_end, word_button,
};
use super::state::{Letter, MailboxState, Meant, scroll_key};
use super::view::Link;
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::base::target::LinkTarget;
use crate::model::mailbox::{MailAddress, MailBody, MailLetter, plain_as_markdown};
use crate::view::document::{self, DocumentLimits, DocumentState};
use crate::view::messages::{MailMessages, fill};
use crate::view::patterns::people::{disc, small};
use crate::view::patterns::{
    Act, AttachmentEvent, AttachmentStrip, FoldedLine, StatePanel, ToolItem,
};
use crate::view::tokens::{Readable, caption, measures, text_roles};

/// The bytes of a text that are looked at. A longer one shows its beginning.
const TEXT: usize = 2_000_000;

/// The recipients of each kind before the rest waits behind a button.
const FIRST: usize = 3;

/// The height of the list of all recipients, in rows.
const ALL: f32 = 7.0;

/// The labels above a message.
const LABELS: usize = 12;

/// The people of whom the view says that they have the message open.
const PEOPLE: usize = 4;

/// The widest text, in points: lines that are longer are hard to read.
const WIDEST: f32 = 760.0;

/// Gives the picture for its place in a message.
pub(super) type Pictures = Rc<dyn Fn(&str) -> Option<Image>>;

/// An open message with what the user changed about how it shows.
pub(super) struct Shown {
    pub(super) letter: MailLetter,
    text: DocumentState,
    /// The text was too long, and only its beginning shows.
    cut: bool,
    /// How many pictures would be loaded from outside.
    outside: usize,
    /// How many stand where none can show.
    hidden: usize,
    /// Whether they may be.
    pictures: bool,
    /// Whether every recipient shows.
    everyone: bool,
}

/// Whether a picture came with the message or stands in its text, so that nobody learns when it is
/// shown.
fn inside(place: &str) -> bool {
    let scheme = place.split(':').next().unwrap_or_default();
    ["cid", "data"]
        .iter()
        .any(|own| scheme.eq_ignore_ascii_case(own))
}

impl Shown {
    pub(super) fn new(key: String, letter: MailLetter) -> Shown {
        let (text, hidden, cut) = read(format!("{key}/body"), &letter.body);
        let outside = text.pictures().iter().filter(|p| !inside(p)).count();
        Shown {
            text,
            cut,
            outside,
            hidden,
            pictures: letter.pictures,
            everyone: false,
            letter,
        }
    }

    /// Keeps what the user changed about the same message.
    pub(super) fn keep(&mut self, before: &Shown) {
        self.pictures |= before.pictures;
        self.everyone = before.everyone;
    }

    fn recipients(&self) -> usize {
        self.letter.to.len() + self.letter.cc.len() + self.letter.bcc.len()
    }
}

/// The text of a message within what a view can show, how many of its pictures cannot show, and whether
/// something of it is missing.
fn read(key: String, body: &MailBody) -> (DocumentState, usize, bool) {
    let mut state = DocumentState::new(key);
    // A stranger's `$` is money more often than a formula.
    #[cfg(feature = "math")]
    state.set_formulas(false);
    let whole = match body {
        MailBody::Plain(text) | MailBody::Markdown(text) => text.as_str(),
    };
    let mut part = beginning(whole, TEXT);
    let mut cut = part.len() < whole.len();
    loop {
        let (source, hidden) = match body {
            MailBody::Plain(_) => (plain_as_markdown(part), 0),
            MailBody::Markdown(_) => {
                let ready = ready(part);
                (ready.source.into_owned(), ready.hidden)
            }
        };
        if state.set_source(source, &DocumentLimits::default()).is_ok() {
            return (state, hidden, cut);
        }
        cut = true;
        part = beginning(part, part.len() / 4);
    }
}

/// The first bytes of a text, up to the end of a line if there is one.
fn beginning(text: &str, bytes: usize) -> &str {
    if text.len() <= bytes {
        return text;
    }
    let part = &text[..text.floor_char_boundary(bytes)];
    match part.rfind('\n') {
        Some(end) if end > part.len() / 2 => &part[..end],
        _ => part,
    }
}

/// The place where a message is read.
pub(super) struct Pane<'v, S> {
    pub(super) link: &'v Link<S>,
    pub(super) actions: &'v [MailAction],
    pub(super) pictures: Option<Pictures>,
    pub(super) kit: &'v Kit,
    pub(super) messages: &'v MailMessages,
    pub(super) times: &'v Times,
    /// The pane takes the place of the list, so that it needs a way back.
    pub(super) single: bool,
    pub(super) still: bool,
}

impl<S: 'static> Pane<'_, S> {
    pub(super) fn build(&self, state: &MailboxState, layer: &mut Vec<El>) -> El {
        let (kit, words) = (self.kit, self.messages);
        let layout = measures(kit);
        let key = |part: &str| format!("{}/letter/{part}", state.key);
        let around = col()
            .key(format!("{}/letter", state.key))
            .role("region")
            .label(words.letter.clone())
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .radius(layout.shape.panel)
            .border(layout.shape.line, kit.c.border_base)
            .fill(kit.c.bg_base);
        let (Some(mail), Some(shown)) = (state.opened(), state.shown()) else {
            let panel = StatePanel::empty(key("none"))
                .title(words.nothing_open.clone())
                .detail(words.nothing_open_detail.clone());
            return around.child(centered(panel.build(kit)));
        };
        let around = around.child(self.tools(state, mail, layer));
        match shown {
            Letter::Loading => {
                let panel = StatePanel::loading(key("loading")).title(words.loading.clone());
                around.child(centered(panel.build(kit)))
            }
            Letter::Failed(reason) => {
                let (link, mail) = (self.link.clone(), mail.clone());
                let mut panel = StatePanel::failed(key("failed"))
                    .title(words.failed.clone())
                    .detail(said(reason));
                if !self.still {
                    let again = words.retry.clone();
                    panel = panel.action(again, move |s: &mut S, tx| {
                        (link.get_mut)(s).open(&mail);
                        link.tell(s, MailEvent::Opened(mail.clone()), tx);
                    });
                }
                around.child(centered(panel.build(kit)))
            }
            Letter::Ready(shown) => around.child(self.letter(state, shown)),
        }
    }

    /// The way back and what can be done with the message.
    fn tools(&self, state: &MailboxState, mail: &Id, layer: &mut Vec<El>) -> El {
        let (kit, words) = (self.kit, self.messages);
        let layout = measures(kit);
        let get_mut = self.link.get_mut;
        let mut line = FoldedLine::new(
            &format!("{}/letter", state.key),
            words.letter_actions.clone(),
            move |s: &mut S| &mut get_mut(s).letter_tools,
        );
        let one = Meant::These(vec![mail.clone()]);
        for (rank, action) in (1_u8..).zip(self.actions) {
            line.add(
                tool(action).keep(rank),
                self.link.acts(&action.id, one.clone()),
            );
        }
        for (item, act) in own_tools(self.link, state, words, &one) {
            line.add(item, act);
        }
        #[cfg(feature = "stories")]
        if self.still {
            line = line.still();
        }
        let back = self.single.then(|| {
            let link = self.link.clone();
            let button = IconButton::new(&glyphs::CHEVRON_LEFT)
                .variant(IconButtonVariant::Ghost)
                .help(words.back.clone())
                .press_on_return(true)
                .on_press(move |s: &mut S, tx: &mut Tx| link.close(s, tx));
            button
                .build(kit)
                .min_h(layout.target)
                .min_w(layout.target)
                .label(words.back.clone())
                .key(format!("{}/letter/back", state.key))
        });
        row()
            .key(format!("{}/letter/bar", state.key))
            .self_stretch()
            .items_center()
            .gap(layout.space.related)
            .padding(layout.space.related)
            .children(back)
            .child(line.beside(&state.letter_tools, kit, layer))
    }

    fn letter(&self, state: &MailboxState, shown: &Shown) -> El {
        let (kit, words) = (self.kit, self.messages);
        let (layout, room) = (measures(kit), Room::new());
        let letter = &shown.letter;
        let key = |part: &str| format!("{}/letter/{part}", state.key);
        let labels = state
            .list()
            .get(&letter.mail)
            .map_or(&[][..], |m| &m.labels);
        let mut parts = vec![
            text(subject(words, &letter.subject))
                .readable(kit)
                .key(key("subject"))
                .role("heading")
                .font(text_roles(kit).style(text_roles(kit).h3))
                .color(kit.c.text_base)
                .wrap_anywhere(),
        ];
        if !labels.is_empty() {
            let labels = labels.iter().take(LABELS);
            parts.push(
                row()
                    .flex_wrap()
                    .gap(layout.space.control)
                    .children(labels.map(|one| label(kit, one, named(&one.name)))),
            );
        }
        parts.push(self.head(state, shown));
        parts.extend(self.people(state, &letter.mail));
        parts.extend(self.blocked(state, shown));
        if !letter.attachments.is_empty() {
            parts.push(self.files(state, letter, &room));
        }
        if shown.hidden > 0 {
            let count = shown.hidden.to_string();
            let said = fill(&words.pictures_hidden, &[("count", &count)]);
            parts.push(quiet(kit, said).key(key("hidden")).wrap_anywhere());
        }
        if shown.cut {
            parts.push(note(kit, &words.cut, kit.c.warning.icon).key(key("cut")));
        }
        parts.push(self.body(shown));
        let content = col()
            .w_full()
            .max_w(WIDEST)
            .min_w(0.0)
            .gap(layout.space.group)
            .px(layout.space.panel)
            .pb(layout.space.section)
            .children(parts);
        // Each message starts at its top.
        col()
            .key(key(&format!("of/{}", letter.mail.key_part())))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .scroll(ScrollSpec::default())
            .child(content)
    }

    /// Who wrote, when, and who gets it.
    fn head(&self, state: &MailboxState, shown: &Shown) -> El {
        let (kit, words, letter) = (self.kit, self.messages, &shown.letter);
        let layout = measures(kit);
        // The whole name stands here, with a word of warning where it pretends to be another.
        let name = if letter.from.is_misleading() {
            named(letter.from.short())
        } else {
            who(words, &letter.from)
        };
        let person = crate::model::base::Person::new(Id::new(letter.from.address()), name.clone());
        let address = address_whole(letter.from.address());
        let named_too = (name != address).then(|| {
            quiet(kit, address.clone())
                .wrap_anywhere()
                .max_w_full()
                .min_w(0.0)
                .shrink()
        });
        let when = self.times.whole(words, state.list(), letter.at);
        let sender = row()
            .flex_wrap()
            .max_w_full()
            .items_center()
            .min_w(0.0)
            .gap(layout.space.control)
            .child(
                text(name)
                    .readable(kit)
                    .font(kit.ty.ui_medium)
                    .color(kit.c.text_base)
                    .wrap_anywhere()
                    .min_w(0.0)
                    .shrink(),
            )
            .children(named_too);
        let mut lines = vec![
            row()
                .self_stretch()
                .flex_wrap()
                .justify_between()
                .gap(layout.space.related)
                .child(sender)
                .child(quiet(kit, when).single_line()),
        ];
        if letter.from.is_misleading() {
            let words = fill(&words.misleading, &[("address", &address)]);
            lines.push(
                note(kit, &words, kit.c.warning.icon)
                    .key(format!("{}/letter/misleading", state.key)),
            );
        }
        if shown.everyone {
            lines.push(self.everyone(state, shown));
        } else {
            let all = [
                (&words.to, &letter.to),
                (&words.cc, &letter.cc),
                (&words.bcc, &letter.bcc),
            ];
            let all = all.into_iter().filter(|(_, who)| !who.is_empty());
            lines.extend(all.map(|(kind, who)| self.some(kind, who)));
        }
        lines.extend(self.more(state, shown));
        row()
            .key(format!("{}/letter/head", state.key))
            .self_stretch()
            .gap(layout.space.related)
            .child(disc(kit, &person, 2.0 * small(kit)))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(layout.space.hairline)
                    .children(lines),
            )
    }

    /// The first recipients of one kind.
    fn some(&self, kind: &str, all: &[MailAddress]) -> El {
        let kit = self.kit;
        let names: Vec<_> = all
            .iter()
            .take(FIRST)
            .map(|a| who(self.messages, a))
            .collect();
        let more = all.len().saturating_sub(FIRST);
        let mut line = format!("{kind}: {}", names.join(", "));
        if more > 0 {
            line.push(' ');
            line.push_str(&fill(&self.messages.more, &[("count", &more.to_string())]));
        }
        quiet(kit, line).wrap_anywhere()
    }

    /// Every recipient with the address, of whom only those in view are built.
    fn everyone(&self, state: &MailboxState, shown: &Shown) -> El {
        let (kit, layout) = (self.kit.clone(), measures(self.kit));
        let height = caption(&kit).line_height + layout.space.control;
        let (words, get) = (self.messages.clone(), self.link.get);
        let count = shown.recipients();
        let key = state.key.clone();
        #[allow(clippy::cast_precision_loss, reason = "a height within the view")]
        let tall = (count.min(100) as f32 * height).min(layout.size.row * ALL);
        col()
            .key(format!("{}/letter/everyone", state.key))
            .role("list")
            .label(words.to.clone())
            .self_stretch()
            .h(tall)
            .scroll(ScrollSpec::default())
            .child(col().w_full().growth(GrowthSpec::default()).virtual_rows(
                count,
                height,
                move |_: &S, at| format!("{key}/letter/everyone/{at}").into(),
                move |s: &S, at| {
                    let Some(Letter::Ready(shown)) = get(s).shown() else {
                        return col();
                    };
                    recipient(&kit, &words, &shown.letter, at)
                        .h(height)
                        .position_in_set(at + 1, count)
                },
            ))
    }

    /// The button for the other recipients.
    fn more(&self, state: &MailboxState, shown: &Shown) -> Option<El> {
        let (letter, words) = (&shown.letter, self.messages);
        let hidden = [&letter.to, &letter.cc, &letter.bcc]
            .iter()
            .any(|all| all.len() > FIRST || all.iter().any(|who| !who.name().is_empty()));
        if self.still || !hidden {
            return None;
        }
        let name = if shown.everyone {
            words.recipients_less.clone()
        } else {
            let count = shown.recipients().to_string();
            fill(&words.recipients_more, &[("count", &count)])
        };
        let get_mut = self.link.get_mut;
        let button = word_button(
            self.kit,
            format!("{}/letter/recipients", state.key),
            name,
            ButtonVariant::Ghost,
            move |s: &mut S, _| {
                if let Some(shown) = get_mut(s).shown_mut() {
                    shown.everyone = !shown.everyone;
                }
            },
        );
        // The word itself stands under the words above, not the edge of its button.
        let room = measures(self.kit).space.related;
        Some(row().mx(-room).child(button.expanded(shown.everyone)))
    }

    /// Who else has the message open.
    fn people(&self, state: &MailboxState, mail: &Id) -> Option<El> {
        let all = state.colleagues(mail);
        if all.is_empty() {
            return None;
        }
        let (kit, layout) = (self.kit, measures(self.kit));
        let one = |who: &crate::model::mailbox::MailColleague| {
            let glyph = if who.answers { &PEN } else { &glyphs::EYE };
            row()
                .items_center()
                .min_w(0.0)
                .gap(layout.space.control)
                .child(
                    icon(glyph, layout.icon.small)
                        .color(kit.c.icon_accent)
                        .a11y_hidden(),
                )
                .child(
                    quiet(kit, doing(self.messages, who))
                        .color(kit.c.text_base)
                        .single_line()
                        .truncate()
                        .min_w(0.0)
                        .shrink(),
                )
        };
        // Who answers matters more than who reads.
        let (answering, reading): (Vec<_>, Vec<_>) = all.iter().partition(|who| who.answers);
        let shown = answering.into_iter().chain(reading).take(PEOPLE).map(one);
        let more = all.len().saturating_sub(PEOPLE);
        let more = (more > 0).then(|| {
            quiet(
                kit,
                fill(&self.messages.more, &[("count", &more.to_string())]),
            )
        });
        Some(
            row()
                .key(format!("{}/letter/people", state.key))
                .role("status")
                .self_stretch()
                .flex_wrap()
                .gap(layout.space.group)
                .px(layout.space.related)
                .py(layout.space.control)
                .radius(layout.shape.control)
                .fill(kit.c.layer_01)
                .children(shown)
                .children(more),
        )
    }

    /// What is blocked, and the buttons that allow it.
    fn blocked(&self, state: &MailboxState, shown: &Shown) -> Option<El> {
        if shown.pictures || shown.outside == 0 {
            return None;
        }
        let (kit, words) = (self.kit, self.messages);
        let layout = measures(kit);
        let count = shown.outside.to_string();
        let said = fill(&words.pictures_blocked, &[("count", &count)]);
        let address = address_whole(shown.letter.from.address());
        let always = fill(&words.pictures_always, &[("address", &address)]);
        let allow = |always: bool| {
            let link = self.link.clone();
            move |s: &mut S, tx: &mut Tx| link.allow(s, always, tx)
        };
        let buttons = (!self.still && self.pictures.is_some()).then(|| {
            let key = |part: &str| format!("{}/letter/pictures/{part}", state.key);
            row().flex_wrap().gap(layout.space.related).children([
                word_button(
                    kit,
                    key("once"),
                    words.pictures_load.clone(),
                    ButtonVariant::Neutral,
                    allow(false),
                ),
                word_button(
                    kit,
                    key("always"),
                    always,
                    ButtonVariant::Ghost,
                    allow(true),
                ),
            ])
        });
        let why = quiet(kit, words.pictures_why.clone())
            .self_stretch()
            .min_w(0.0);
        Some(
            col()
                .key(format!("{}/letter/pictures", state.key))
                .role("group")
                .label(said.clone())
                .self_stretch()
                .gap(layout.space.control)
                .padding(layout.space.related)
                .radius(layout.shape.control)
                .fill(kit.c.layer_01)
                .child(note(kit, &said, kit.c.icon_muted))
                .child(why)
                .children(buttons),
        )
    }

    fn files(&self, state: &MailboxState, letter: &MailLetter, room: &Room) -> El {
        let strip =
            AttachmentStrip::new(format!("{}/letter/files", state.key), &letter.attachments);
        if self.still {
            return strip.build_within(self.kit, room);
        }
        let (link, mail) = (self.link.clone(), letter.mail.clone());
        strip
            .opens(true)
            .saves(true)
            .on_event(move |s: &mut S, event, tx| {
                let mail = mail.clone();
                match event {
                    AttachmentEvent::Opened(file) => {
                        link.tell(s, MailEvent::FileOpened { mail, file }, tx);
                    }
                    AttachmentEvent::Saved(file) => {
                        link.tell(s, MailEvent::FileSaved { mail, file }, tx);
                    }
                    _ => {}
                }
            })
            .build_within(self.kit, room)
    }

    fn body(&self, shown: &Shown) -> El {
        if shown.text.source().trim().is_empty() {
            return quiet(self.kit, self.messages.no_text.clone());
        }
        let (pictures, allowed) = (self.pictures.clone(), shown.pictures);
        let (link, mail) = (self.link.clone(), shown.letter.mail.clone());
        let images = move |place: &str| {
            // Without the user's word not even the host hears of a picture from outside.
            let pictures = pictures.as_ref().filter(|_| allowed || inside(place))?;
            pictures(place)
        };
        let open = move |s: &mut S, target: LinkTarget, tx: &mut Tx| {
            let mail = mail.clone();
            link.tell(s, MailEvent::Link { mail, target }, tx);
        };
        document::letter(&shown.text, self.kit, images, open).w_full()
    }
}

fn centered(panel: El) -> El {
    col()
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .center()
        .child(panel)
}

/// A remark with a sign before it.
fn note(kit: &Kit, words: &str, ink: rune::Color) -> El {
    let layout = measures(kit);
    row()
        .role("note")
        .self_stretch()
        .gap(layout.space.control)
        .child(
            icon(&glyphs::WARNING, layout.icon.small)
                .color(ink)
                .a11y_hidden(),
        )
        .child(
            quiet(kit, words)
                .color(kit.c.text_base)
                .wrap_anywhere()
                .min_w(0.0)
                .shrink(),
        )
}

/// One of all recipients: of which kind, and with the address.
fn recipient(kit: &Kit, words: &MailMessages, letter: &MailLetter, at: usize) -> El {
    let (to, cc) = (letter.to.len(), letter.cc.len());
    let (kind, who) = if at < to {
        (&words.to, letter.to.get(at))
    } else if at < to + cc {
        (&words.cc, letter.cc.get(at - to))
    } else {
        (&words.bcc, letter.bcc.get(at - to - cc))
    };
    let Some(who) = who else { return col() };
    let (name, address) = (named(who.name()), address_whole(who.address()));
    let line = if name.is_empty() {
        format!("{kind}: {address}")
    } else {
        format!("{kind}: {name} <{address}>")
    };
    with_end(&line, |words| quiet(kit, words))
        .role("listitem")
        .w_full()
}

/// An action of the host as a tool.
pub(super) fn tool(action: &MailAction) -> ToolItem {
    let item = ToolItem::action(action.id.clone(), action.label.clone());
    let item = match &action.keys {
        Some(keys) => item.shortcut(keys.clone()),
        None => item,
    };
    match action.icon {
        Some(icon) => item.icon(icon),
        None => item,
    }
}

/// The flag and the state of reading, which every mailbox has.
pub(super) fn own_tools<S: 'static>(
    link: &Link<S>,
    state: &MailboxState,
    words: &MailMessages,
    meant: &Meant,
) -> [(ToolItem, Act<S>); 2] {
    let (flag, flag_name) = if state.all_flagged(meant) {
        (&FLAGGED, &words.unflag)
    } else {
        (&FLAG, &words.flag)
    };
    let (read, read_name) = if state.any_unread(meant) {
        (&READ, &words.mark_read)
    } else {
        (&UNREAD, &words.mark_unread)
    };
    let (flags, flagged) = (link.clone(), meant.clone());
    let (reads, unread) = (link.clone(), meant.clone());
    [
        (
            ToolItem::action(Id::new("mail-flag"), flag_name.clone())
                .icon_only(flag)
                .keep(100)
                .shortcut("F"),
            Rc::new(move |s: &mut S, tx: &mut Tx| flags.flag(s, &flagged, tx)),
        ),
        (
            ToolItem::action(Id::new("mail-read"), read_name.clone())
                .icon_only(read)
                .keep(101)
                .shortcut("U"),
            Rc::new(move |s: &mut S, tx: &mut Tx| reads.read(s, &unread, tx)),
        ),
    ]
}

impl<S: 'static> Link<S> {
    /// Opens a message. In one place with the list, the keys go with it.
    pub(super) fn open(&self, s: &mut S, mail: &Id, single: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        // One that shows already stays as it is, with its pictures and where the user reads.
        let shows =
            state.opened() == Some(mail) && !matches!(state.shown(), Some(Letter::Failed(_)));
        if !shows && !state.open(mail) {
            return;
        }
        if single {
            tx.focus(format!("{}/letter/back", state.key), false);
        }
        self.tell(s, MailEvent::Opened(mail.clone()), tx);
    }

    /// Back to the list, at the row of the message.
    fn close(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.close();
        tx.focus(scroll_key(&state.key), false);
        state.scroll_to_cursor(tx);
        self.tell(s, MailEvent::Closed, tx);
    }

    fn allow(&self, s: &mut S, always: bool, tx: &mut Tx) {
        let Some(shown) = (self.get_mut)(s).shown_mut() else {
            return;
        };
        shown.pictures = true;
        let mail = shown.letter.mail.clone();
        self.tell(s, MailEvent::PicturesAllowed { mail, always }, tx);
    }

    pub(super) fn acts(&self, action: &Id, meant: Meant) -> Act<S> {
        let (link, action) = (self.clone(), action.clone());
        Rc::new(move |s: &mut S, tx: &mut Tx| {
            let mails = (link.get)(s).ids(&meant);
            link.act(s, &action, mails, tx);
        })
    }
}
