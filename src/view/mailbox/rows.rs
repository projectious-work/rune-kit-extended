//! How a line of the list looks.

use rune::{El, TextStyle, col, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::parts::{
    CLIP, FLAGGED, PEN, Times, doing, label, named, preview, quiet, sign, subject, who, with_end,
};
use super::state::MailboxState;
use crate::model::base::effort::RowTexts;
use crate::model::mailbox::{MailColleague, MailPlace, MailSummary, MailThread};
use crate::view::messages::{MailMessages, fill};
use crate::view::tokens::{Measures, Readable, caption, measures};

/// The labels of a row before the rest becomes a number.
const LABELS: usize = 2;

/// The most letters of a preview.
const PREVIEW: usize = 200;

/// The side of the mark of an unread message, in points.
const DOT: f32 = 8.0;

/// The columns of a slim row, in rows.
const WHO: f32 = 4.5;

/// How the rows look, found once for all of them.
#[derive(Clone)]
pub(super) struct Rows {
    pub(super) kit: Kit,
    pub(super) messages: MailMessages,
    pub(super) times: Times,
    /// One line for each message, for a list with room at its sides.
    pub(super) slim: bool,
}

/// A row with what it stands for.
pub(super) struct Line<'s> {
    pub(super) mail: &'s MailSummary,
    pub(super) thread: Option<&'s MailThread>,
    pub(super) place: &'s MailPlace,
    /// A message below its open thread.
    pub(super) inner: bool,
    pub(super) expanded: bool,
    pub(super) colleagues: Vec<&'s MailColleague>,
}

impl Line<'_> {
    fn unread(&self) -> bool {
        self.thread
            .map_or(self.mail.unread, |thread| thread.unread > 0)
    }

    fn flagged(&self) -> bool {
        self.thread
            .map_or(self.mail.flagged, |thread| thread.flagged > 0)
    }

    fn files(&self) -> bool {
        self.thread
            .map_or(self.mail.attachments, |thread| thread.attachments > 0)
    }
}

/// How a row stands among the others.
#[derive(Clone, Copy)]
pub(super) struct Standing {
    pub(super) selected: bool,
    pub(super) open: bool,
    pub(super) cursor: bool,
}

impl Rows {
    pub(super) fn height(&self) -> f32 {
        let (kit, layout) = (&self.kit, measures(&self.kit));
        if self.slim {
            return layout.target.max(layout.size.row);
        }
        let lines = 2.0 * kit.ty.ui.line_height + caption(kit).line_height;
        lines + 2.0 * layout.space.hairline + 2.0 * layout.space.related
    }

    pub(super) fn day_height(&self) -> f32 {
        let space = measures(&self.kit).space;
        self.kit.ty.small_medium.line_height + space.related + space.control
    }

    /// The day above its messages. Each message says its day itself, so a reader leaves this out.
    pub(super) fn day(&self, day: i64) -> El {
        let (kit, space) = (&self.kit, measures(&self.kit).space);
        row()
            .w_full()
            .h(self.day_height())
            .items_end()
            .px(space.panel)
            .pb(space.control)
            .a11y_hidden()
            .child(
                text(self.times.day(&self.messages, day))
                    .readable(kit)
                    .font(kit.ty.small_medium)
                    .color(kit.c.text_muted)
                    .single_line(),
            )
    }

    /// What a screen reader says for a row.
    fn name(&self, line: &Line, state: &MailboxState) -> String {
        let (words, mail) = (&self.messages, line.mail);
        let mut parts = Vec::new();
        let mut say = |on: bool, words: &str| {
            if on && !words.is_empty() {
                parts.push(words.to_owned());
            }
        };
        say(line.unread(), &words.unread);
        say(line.flagged(), &words.flagged);
        say(true, &who(words, &mail.who));
        if let Some(thread) = line.thread {
            let count = thread.members.len().to_string();
            say(true, &fill(&words.thread, &[("count", &count)]));
        }
        say(true, &subject(words, &mail.subject));
        say(true, &self.times.whole(words, state.list(), mail.at));
        say(line.files(), &words.attachments);
        if !mail.labels.is_empty() {
            let names: Vec<_> = mail
                .labels
                .iter()
                .take(LISTED)
                .map(|l| named(&l.name))
                .collect();
            say(true, &fill(&words.labels, &[("names", &names.join(", "))]));
        }
        for who in line.colleagues.iter().take(LISTED) {
            say(true, &doing(words, who));
        }
        say(true, &preview(&mail.preview));
        parts.join(", ")
    }

    fn words(&self, words: String, style: TextStyle, strong: bool) -> El {
        let kit = &self.kit;
        let ink = if strong {
            kit.c.text_base
        } else {
            kit.c.text_muted
        };
        text(words)
            .readable(kit)
            .font(style)
            .color(ink)
            .single_line()
            .truncate()
            .min_w(0.0)
            .shrink()
    }

    /// The labels, and a number for those without room.
    fn labels(&self, mail: &MailSummary, texts: &mut RowTexts) -> Vec<El> {
        let kit = &self.kit;
        let shown = mail.labels.iter().take(LABELS);
        let mut all: Vec<El> = shown
            .map(|one| label(kit, one, texts.next(&named(&one.name)).into_owned()))
            .collect();
        let more = mail.labels.len().saturating_sub(LABELS);
        if more > 0 {
            let more = more.to_string();
            all.push(quiet(kit, fill(&self.messages.more, &[("count", &more)])).single_line());
        }
        all
    }

    /// Who else is at the message: the first by name, who answers before who reads.
    fn colleagues(&self, line: &Line, texts: &mut RowTexts) -> Option<El> {
        let kit = &self.kit;
        let all = &line.colleagues;
        let first = all.iter().find(|who| who.answers).or(all.first())?;
        let glyph = if first.answers { &PEN } else { &glyphs::EYE };
        let layout = measures(kit);
        let name = texts.next(&named(&first.name)).into_owned();
        let more = (all.len() > 1).then(|| {
            let more = (all.len() - 1).to_string();
            quiet(kit, fill(&self.messages.more, &[("count", &more)])).single_line()
        });
        Some(
            row()
                .max_w(layout.size.row * WHO)
                .items_center()
                .gap(layout.space.control)
                .child(icon(glyph, layout.icon.small).color(kit.c.icon_accent))
                .child(
                    quiet(kit, name)
                        .color(kit.c.text_base)
                        .single_line()
                        .truncate()
                        .min_w(0.0)
                        .shrink(),
                )
                .children(more),
        )
    }

    /// The signs and the time at the end of a row.
    fn end(&self, line: &Line, state: &MailboxState) -> Vec<El> {
        let kit = &self.kit;
        let mut all = Vec::new();
        if line.files() {
            all.push(sign(kit, &CLIP));
        }
        if line.flagged() {
            all.push(sign(kit, &FLAGGED).color(kit.c.warning.icon));
        }
        let time = Times::time(&self.messages, state.list(), line.mail.at);
        all.push(
            quiet(kit, time)
                .single_line()
                // Figures of one width keep the times in line.
                .font_features([(*b"tnum", 1)]),
        );
        all
    }

    /// Who wrote, with the sign and the number of a thread before and after.
    fn sender(&self, line: &Line, strong: bool, texts: &mut RowTexts) -> El {
        let (kit, layout) = (&self.kit, measures(&self.kit));
        let style = if strong { kit.ty.ui_medium } else { kit.ty.ui };
        let name = texts
            .next(&who(&self.messages, &line.mail.who))
            .into_owned();
        let arrow = line.thread.map(|_| {
            let glyph = if line.expanded {
                &glyphs::CHEVRON_DOWN
            } else {
                &glyphs::CHEVRON_RIGHT
            };
            sign(kit, glyph)
        });
        let count = line.thread.map(|thread| {
            row()
                .px(layout.space.control)
                .radius(layout.shape.small)
                .fill(kit.c.layer_02)
                .child(quiet(kit, thread.members.len().to_string()).single_line())
        });
        row()
            .min_w(0.0)
            .items_center()
            .gap(layout.space.control)
            .children(arrow)
            .child(with_end(&name, |words| self.words(words, style, true)))
            .children(count)
    }

    /// The row of a message or thread, without what makes it react. `select` is the box that selects it.
    pub(super) fn row(&self, line: &Line, at: Standing, state: &MailboxState, select: El) -> El {
        let (kit, layout) = (&self.kit, measures(&self.kit));
        let strong = line.unread();
        let mut texts = RowTexts::new();
        let sender = self.sender(line, strong, &mut texts);
        let about = subject(&self.messages, &line.mail.subject);
        let about = texts.next(&about).into_owned();
        let style = if strong { kit.ty.ui_medium } else { kit.ty.ui };
        let about = self.words(about, style, strong);
        let start = preview(&line.mail.preview);
        let start = texts.next_of(&start, PREVIEW).into_owned();
        let start = self.words(start, caption(kit), false);
        let mut tail: Vec<El> = self.colleagues(line, &mut texts).into_iter().collect();
        tail.extend(self.labels(line.mail, &mut texts));
        let end = self.end(line, state);
        let content = if self.slim {
            slim(&layout, sender, about, start, tail, end)
        } else {
            tall(&layout, sender, about, start, tail, end)
        };
        let ink = if strong {
            kit.c.icon_accent
        } else {
            kit.c.icon_accent.alpha(0.0)
        };
        let dot = el_dot(layout.shape.full, ink);
        let side = if self.slim {
            row().items_center().gap(layout.space.control)
        } else {
            col().items_center().gap(layout.space.hairline)
        };
        let mut row = row()
            .w_full()
            .h(self.height())
            .pl(if line.inner {
                layout.space.section
            } else {
                0.0
            } + layout.space.control)
            .pr(layout.space.panel)
            .gap(layout.space.control)
            .items_center()
            .radius(layout.shape.small)
            .border(layout.shape.line, kit.c.icon_accent.alpha(0.0))
            .child(side.child(select).child(dot))
            .child(content.grow(1.0).min_w(0.0));
        if at.open || at.selected {
            row = row.fill(if at.open { kit.c.layer_01 } else { kit.c.hover });
        }
        if at.cursor {
            row = row.border(layout.shape.line, kit.c.icon_accent);
        }
        let row = row
            .role("option")
            .label(self.name(line, state))
            .checked(at.selected)
            .focus_selected(at.cursor);
        match line.place {
            MailPlace::Thread(_) => row.expanded(line.expanded),
            MailPlace::Mail(_) => row,
        }
    }
}

/// The labels and people that a reader says for one row.
const LISTED: usize = 5;

fn el_dot(round: f32, color: rune::Color) -> El {
    rune::el()
        .size(DOT, DOT)
        .radius(round)
        .fill(color)
        .a11y_hidden()
}

/// Three lines: who and when, what about, how it begins.
fn tall(layout: &Measures, sender: El, about: El, start: El, tail: Vec<El>, end: Vec<El>) -> El {
    let line = || {
        row()
            .self_stretch()
            .min_w(0.0)
            .items_center()
            .gap(layout.space.related)
    };
    col()
        .gap(layout.space.hairline)
        .child(
            line()
                .child(sender.grow(1.0))
                .child(row().items_center().gap(layout.space.control).children(end)),
        )
        .child(line().child(about))
        .child(line().child(start.grow(1.0)).children(tail))
}

/// One line, with the senders and the times below each other.
fn slim(layout: &Measures, sender: El, about: El, start: El, tail: Vec<El>, end: Vec<El>) -> El {
    row()
        .items_center()
        .gap(layout.space.related)
        .child(sender.w(layout.size.row * WHO))
        .child(about)
        .child(start.grow(1.0))
        .children(tail)
        .children(end)
}
