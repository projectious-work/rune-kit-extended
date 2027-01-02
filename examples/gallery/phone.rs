//! The gallery on a phone (`mobile-gallery`): the frame of `view::mobile` with the pages, the list of
//! all pages and the settings as its destinations.

use std::cell::Cell;

use super::pages::Page;
use super::{Gallery, platform, shell, signs, space, stage, themes};
use rune::{Cx, El, Icon, Key, KeyEvent, ScrollSpec, Tx, col, row, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune_kit::{Kit, glyphs};
use rune_kit_extended::view::mobile::{Destination, MobileEvent, MobileShell, MobileShellState};
use rune_kit_extended::view::tokens::{Design, WidthClass};

/// Below this height a window that is used by touch is a phone held sideways.
const LOW: f32 = 480.0;

/// Whether this build runs on a phone or tablet, where a recording is shared and not saved.
pub const MOBILE: bool = cfg!(any(target_os = "ios", target_os = "android"));

/// What the pages read from the `Kit`: how they are drawn on a phone (`MOG-011`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Compact {
    /// Whether the window is drawn for a phone.
    pub on: bool,
    /// Whether what stands beside a component elsewhere has its place now.
    pub aside: bool,
    /// Whether a table of values has no room beside its chart.
    pub narrow: bool,
}

/// How the page is drawn, on a phone or not.
pub fn compact(k: &Kit) -> Compact {
    k.ext_override::<Compact>().copied().unwrap_or_default()
}

/// A destination of the frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    /// The start page, or the page that is open.
    #[default]
    Page,
    /// The list of all pages, with the search.
    Pages,
    /// Appearance, theme, size and recording.
    Settings,
}

/// The state of the frame.
pub struct Phone {
    frame: MobileShellState,
    /// The destination that is shown.
    pub tab: Tab,
    /// Whether the settings of the open component are shown in its place.
    pub aside: bool,
    /// Whether the last view was drawn for a phone.
    shown: Cell<bool>,
}

impl Phone {
    /// The frame at the open page.
    pub fn new() -> Phone {
        Phone {
            frame: MobileShellState::new("phone"),
            tab: Tab::default(),
            aside: false,
            shown: Cell::new(false),
        }
    }
}

/// Whether the window is drawn for a phone.
pub fn wanted(state: &Gallery, cx: &mut Cx<Gallery>, k: &Kit) -> bool {
    let (width, height) = cx.window_size();
    let narrow = k.ext::<Design>().breakpoint.class(width) == WidthClass::Narrow;
    let wanted = narrow || (cx.touch_controls() && height < LOW);
    state.phone.shown.set(wanted);
    wanted
}

/// Where the button of the bar leads back to, if anywhere: from an example to its page, from a
/// page to the list.
fn back(state: &mut Gallery, tx: &mut Tx) -> bool {
    if state.phone.tab != Tab::Page || state.page() == Page::Start {
        return false;
    }
    if state.example().is_some() {
        shell::go(state, tx, state.page(), None);
    } else {
        state.phone.tab = Tab::Pages;
    }
    true
}

/// The system's way back on a phone arrives as Escape, after everything that is open has closed.
pub fn on_key(state: &mut Gallery, event: &KeyEvent, tx: &mut Tx) -> bool {
    state.phone.shown.get() && event.key == Key::Escape && back(state, tx)
}

/// The frame around the open page. The list of the destinations without room opens in `layer`.
pub fn frame(state: &Gallery, cx: &mut Cx<Gallery>, k: &Kit, layer: &mut Vec<El>) -> El {
    let tab = state.phone.tab;
    let at_start = state.page() == Page::Start;
    let [_, right, _, left] = cx.safe_area();
    let room = cx.window_size().0 - left - right;
    let (title, content, current) = match tab {
        Tab::Page if at_start => ("Gallery", stage::content(state, cx, k, room), "start"),
        Tab::Page => {
            let title = stage::open(state).map_or(state.page().title(), |e| e.title);
            (title, stage::content(state, cx, k, room), "pages")
        }
        Tab::Pages => ("Pages", pages(state, k), "pages"),
        Tab::Settings => ("Settings", settings(state, k), "settings"),
    };
    let to =
        |id: &str, title: &str, icon: &'static Icon| Destination::new(Id::new(id), title, icon);
    let content = col().w_full().grow(1.0).min_h(0.0).child(content);
    let mut frame = MobileShell::new(
        title,
        Id::new(current),
        content,
        |s: &Gallery| &s.phone.frame,
        |s: &mut Gallery| &mut s.phone.frame,
    )
    .fills()
    .back(tab == Tab::Page && !at_start)
    .destination(to("start", "Start", &glyphs::SPARKLE))
    .destination(to("pages", "Pages", &glyphs::SEARCH))
    .destination(to("settings", "Settings", &signs::SLIDERS))
    .on_event(|s: &mut Gallery, event, tx| match event {
        MobileEvent::Back => drop(back(s, tx)),
        MobileEvent::Selected(to) => match to.as_str() {
            "start" => shell::go(s, tx, Page::Start, None),
            "pages" => s.phone.tab = Tab::Pages,
            _ => s.phone.tab = Tab::Settings,
        },
        MobileEvent::Refresh => {}
    });
    for sign in shell::indicator(state, k) {
        frame = frame.action(sign);
    }
    frame.build(state, k, cx, layer)
}

/// The search and the list of all pages, as in the navigation of a wide window.
fn pages(state: &Gallery, k: &Kit) -> El {
    let space = space::of(k);
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(
            col()
                .w_full()
                .padding(space.group)
                .child(shell::search(state, k)),
        )
        .child(
            col()
                .key("phone/list")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(space.group)
                .pb(space.section)
                .scroll(ScrollSpec::default())
                .child(shell::list(state, k)),
        )
}

/// A setting below its name.
fn setting(k: &Kit, name: &str, control: El) -> El {
    col()
        .w_full()
        .items_start()
        .gap(space::of(k).related)
        .child(
            text(name.to_owned())
                .selectable(true)
                .selection_color(k.selection())
                .role("heading")
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
        .child(control)
}

fn settings(state: &Gallery, k: &Kit) -> El {
    let space = space::of(k);
    let mut settings = col()
        .key("phone/settings")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(space.group)
        .gap(space.section)
        .scroll(ScrollSpec::default())
        .child(setting(
            k,
            "Appearance",
            shell::appearance_control(state, k),
        ))
        // The wide control, which shows the name of the theme.
        .child(setting(k, "Theme", themes::control(state, k, space::WIDE)))
        .child(setting(k, "Size", shell::zoom_control(state, k)))
        .child(setting(k, "Motion", shell::motion_switch(state, k)));
    if platform::BROWSER || MOBILE {
        let controls = row()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(space.group)
            .children(shell::recording_controls(state, k));
        settings = settings.child(setting(k, "Recording", controls));
    }
    settings
}

/// Hands the recording to the share sheet of the phone.
#[cfg(any(target_os = "ios", target_os = "android"))]
pub fn share(state: &mut Gallery, tx: &mut Tx) {
    let Some(text) = state.recording_text() else {
        return;
    };
    let share = rune::Share::new().title(super::file_name()).text(text);
    tx.share(share, "recording/save", |s: &mut Gallery, result, _| {
        let failed = result.err();
        let failed = failed.map(|e| format!("The recording could not be shared: {e}."));
        s.log().set_message(failed);
    });
}
