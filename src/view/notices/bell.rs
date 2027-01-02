//! `NoticeBell`: the button that says how many messages are unread, and `NoticePopover`, which
//! shows the center below it.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Color, El, Icon, Tx, col, el, text};
use rune_kit::{IconButton, IconButtonVariant, Kit, Placement, Popover};

use super::Report;
use super::center::NoticeCenter;
use super::notice::Notice;
use crate::view::messages::{NoticeMessages, fill};
use crate::view::tokens::{Design, measures};

/// A bell.
static BELL: Icon = Icon {
    name: "notice-bell",
    view: 16.0,
    body: r#"<path d="M4 11.5V7a4 4 0 0 1 8 0v4.5M2.5 11.5h11M6.5 13.5a1.6 1.6 0 0 0 3 0" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// The most that the number beside the bell says; above it there is a plus.
const MOST: usize = 99;
/// The width and the greatest height of the content of the popover.
const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 480.0;

/// The ground of the number and its ink, which stands out enough on it in every theme.
pub(super) fn number_colors(kit: &Kit) -> [Color; 2] {
    [kit.c.info.icon, kit.ext::<Design>().state.on_info]
}

/// A button with a bell and the number of unread messages, for the bar of an application.
#[must_use = "build gives the element"]
pub struct NoticeBell<S> {
    key: String,
    unread: usize,
    open: Report<S, ()>,
}

impl<S: 'static> NoticeBell<S> {
    /// The bell for these messages.
    pub fn new(key: impl Into<String>, notices: &[Notice]) -> NoticeBell<S> {
        NoticeBell {
            key: key.into(),
            unread: notices.iter().filter(|n| !n.read).count(),
            open: Report(None),
        }
    }

    /// Reports a press; the host shows or hides the center.
    pub fn on_press(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> NoticeBell<S> {
        self.open = Report(Some(Rc::new(move |s: &mut S, (): (), tx: &mut Tx| {
            f(s, tx);
        })));
        self
    }

    /// The element. The number is a sign beside the bell; the name of the button holds it too.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<NoticeMessages>();
        let size = measures(kit);
        let name = if self.unread == 0 {
            messages.bell.clone()
        } else {
            let count = self.unread.to_string();
            fill(&messages.bell_unread, &[("count", &count)])
        };
        let open = self.open;
        let button = IconButton::new(&BELL)
            .variant(IconButtonVariant::Ghost)
            .side(size.size.row)
            .help(name.clone())
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| open.send(s, (), tx))
            .build(kit)
            .key(self.key.clone())
            .label(name);
        let number = (self.unread > 0).then(|| {
            let words = if self.unread > MOST {
                format!("{MOST}+")
            } else {
                self.unread.to_string()
            };
            let style = kit.ty.small_medium;
            let [fill, ink] = number_colors(kit);
            col()
                .key(format!("{}/count", self.key))
                .a11y_hidden()
                .inert()
                .center()
                .min_w(style.line_height)
                .h(style.line_height)
                .px(size.space.hairline)
                .radius(size.shape.full)
                .fill(fill)
                .child(
                    text(words)
                        .readable_by(ink)
                        .font(style)
                        .color(ink)
                        .single_line(),
                )
        });
        rune::row()
            .items_center()
            .gap(size.space.hairline)
            .child(button)
            .children(number)
    }
}

/// Shows a [`NoticeCenter`] below the bell. Escape and a press outside close it; the focus then
/// goes back to the bell.
#[must_use = "build adds the popover to the layer"]
pub struct NoticePopover<S> {
    bell: String,
    close: Report<S, ()>,
}

impl<S: 'static> NoticePopover<S> {
    /// The popover below the bell with the key `bell`.
    pub fn new(bell: impl Into<String>) -> NoticePopover<S> {
        NoticePopover {
            bell: bell.into(),
            close: Report(None),
        }
    }

    /// Reports that the popover is to close.
    pub fn on_close(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> NoticePopover<S> {
        self.close = Report(Some(Rc::new(move |s: &mut S, (): (), tx: &mut Tx| {
            f(s, tx);
        })));
        self
    }

    /// Puts the open popover into `layer`, which the host mounts over its view. In a
    /// narrow window the popover is narrower.
    pub fn build(self, center: NoticeCenter<'_, S>, kit: &Kit, layer: &mut Vec<El>) {
        let messages = kit.ext::<NoticeMessages>();
        let space = measures(kit).space;
        let window = rune::memo::window_width().unwrap_or(f32::MAX);
        let width = WIDTH.min(window - 2.0 * space.related);
        let body = el()
            .w_full()
            .shrink()
            .min_h(0.0)
            .max_h(HEIGHT)
            .child(center.build(kit));
        let close = self.close;
        Popover::new(format!("{}/popover", self.bell))
            .anchor_key(self.bell.clone())
            .focus_return_key(self.bell)
            .title(messages.center.clone())
            .placement(Placement::BottomEnd)
            .padding(space.panel)
            .width(width)
            .open(true)
            .close_on_escape(true)
            .on_close_tx(move |s: &mut S, tx| close.send(s, (), tx))
            .child(body)
            .build_overlay(kit, layer);
    }
}
