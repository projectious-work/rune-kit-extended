//! `MobileShell`, its state and what it reports.

use std::rc::Rc;

use rune::{Cx, El, Icon, ScrollSpec, Tx, col, el, row};
use rune_kit::{Kit, SheetState};

use super::pull::Pull;
use crate::model::base::Id;
use crate::view::tokens::{Design, WidthClass};

/// A place of an application that its navigation leads to.
#[derive(Clone, Debug)]
pub struct Destination {
    pub(super) id: Id,
    pub(super) label: String,
    pub(super) icon: &'static Icon,
    pub(super) badge: u32,
}

impl Destination {
    /// The place `id` with its text and its icon.
    pub fn new(id: Id, label: impl Into<String>, icon: &'static Icon) -> Destination {
        Destination {
            id,
            label: label.into(),
            icon,
            badge: 0,
        }
    }

    /// How many new things wait there; 0 shows nothing.
    pub fn badge(mut self, count: u32) -> Destination {
        self.badge = count;
        self
    }
}

/// What the user asks of the application.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MobileEvent {
    /// Go to this destination. The current one is reported too: many applications then scroll to
    /// the top.
    Selected(Id),
    /// Leave the page that is open.
    Back,
    /// Load the content again.
    Refresh,
}

/// The state of a [`MobileShell`], which the host stores.
#[derive(Clone, Debug)]
pub struct MobileShellState {
    pub(super) key: String,
    pub(super) wide: Option<bool>,
    pub(super) more: SheetState,
    pub(super) pull: Pull,
}

impl MobileShellState {
    /// The state of the frame under the element key `key`.
    pub fn new(key: impl Into<String>) -> MobileShellState {
        MobileShellState {
            key: key.into(),
            wide: None,
            more: SheetState::new(),
            pull: Pull::default(),
        }
    }
}

pub(super) type Report<S> = Rc<dyn Fn(&mut S, MobileEvent, &mut Tx)>;
pub(super) type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut MobileShellState>;

/// The frame of an application: a bar with the title, the content and the navigation.
///
/// The host owns the current destination and applies what [`MobileShell::on_event`] reports. The
/// frame fills its parent, which is usually the window.
#[must_use = "build gives the element"]
pub struct MobileShell<S> {
    pub(super) title: String,
    pub(super) current: Id,
    pub(super) get: Rc<dyn Fn(&S) -> &MobileShellState>,
    pub(super) get_mut: GetMut<S>,
    pub(super) destinations: Vec<Destination>,
    pub(super) back: bool,
    pub(super) actions: Vec<El>,
    pub(super) refreshing: Option<bool>,
    pub(super) report: Report<S>,
    content: El,
    scrolls: bool,
    bare: bool,
}

impl<S: 'static> MobileShell<S> {
    /// The frame around `content` with `title` in its bar, at the destination `current`. `get` and
    /// `get_mut` find its state.
    pub fn new(
        title: impl Into<String>,
        current: Id,
        content: El,
        get: impl Fn(&S) -> &MobileShellState + 'static,
        get_mut: impl Fn(&mut S) -> &mut MobileShellState + 'static,
    ) -> MobileShell<S> {
        MobileShell {
            title: title.into(),
            current,
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            destinations: Vec::new(),
            back: false,
            actions: Vec::new(),
            refreshing: None,
            report: Rc::new(|_, _, _| {}),
            content,
            scrolls: true,
            bare: false,
        }
    }

    /// Adds a destination at the end of the navigation. In a narrow width five have room; of more,
    /// the first four stand in the bar and the others behind a button.
    pub fn destination(mut self, destination: Destination) -> MobileShell<S> {
        self.destinations.push(destination);
        self
    }

    /// Whether the open page can be left; then the bar begins with a button that reports
    /// [`MobileEvent::Back`].
    pub fn back(mut self, back: bool) -> MobileShell<S> {
        self.back = back;
        self
    }

    /// Adds a control at the end of the bar.
    pub fn action(mut self, action: El) -> MobileShell<S> {
        self.actions.push(action);
        self
    }

    /// Lets the user load the content again, with a button in the bar or by pulling the content
    /// down; `busy` says that it is loading now. The content has to scroll in the frame.
    pub fn refresh(mut self, busy: bool) -> MobileShell<S> {
        self.refreshing = Some(busy);
        self
    }

    /// The content fills the room and scrolls itself, as a grid, a chart or a plan does. Otherwise
    /// the frame scrolls it.
    pub fn fills(mut self) -> MobileShell<S> {
        self.scrolls = false;
        self
    }

    /// Leaves the bar with the title out, for content that has its own, such as the
    /// `NavigationStack` of Rune Kit. The content then keeps free of the upper edge itself.
    pub fn without_bar(mut self) -> MobileShell<S> {
        self.bare = true;
        self
    }

    /// Reports what the user asks for.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, MobileEvent, &mut Tx) + 'static,
    ) -> MobileShell<S> {
        self.report = Rc::new(f);
        self
    }

    /// The frame. The list of the destinations without room opens in `layer`, which the host draws
    /// last.
    pub fn build(mut self, s: &S, kit: &Kit, cx: &mut Cx<S>, layer: &mut Vec<El>) -> El {
        let get = Rc::clone(&self.get);
        let state = get(s);
        let breakpoint = kit.ext::<Design>().breakpoint;
        let is_wide = move |width: f32| breakpoint.class(width) != WidthClass::Narrow;
        // Until the frame knows its own width, the one of the window is the best guess.
        let wide = state.wide.unwrap_or_else(|| is_wide(cx.window_size().0));
        let [top, right, bottom, left] = cx.safe_area();
        let typing = cx.keyboard_inset_target() > 0.0 || cx.keyboard_inset() > 0.0;
        // Content that scrolls runs on below the lower edge, down to the keyboard at most.
        let scrolls_on = self.scrolls && !typing;
        let free = if scrolls_on {
            0.0
        } else {
            bottom.max(cx.keyboard_inset())
        };

        let rail = (wide && !self.destinations.is_empty())
            .then(|| self.rail(state, kit, [top, bottom, left]));
        let below = !wide && !typing && !self.destinations.is_empty();
        let bar = (!self.bare).then(|| self.bar(state, kit, top));
        let content = std::mem::replace(&mut self.content, el());
        let content = if scrolls_on && !below {
            col().w_full().pb(bottom).child(content)
        } else {
            content
        };
        let body = self.body(state, kit, content);
        let sides = if rail.is_some() { 0.0 } else { left };
        let main = col()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .pr(right)
            .pl(sides)
            .pb(if below { 0.0 } else { free })
            .children(bar)
            .child(body);
        let upper = row()
            .grow(1.0)
            .min_h(0.0)
            .w_full()
            .children(rail)
            .child(main);
        let navigation =
            below.then(|| self.bottom_bar(state, kit, cx, [right, bottom, left], layer));
        let get_mut = Rc::clone(&self.get_mut);
        col()
            .key(state.key.clone())
            .w_full()
            .h_full()
            .fill(kit.c.bg_base)
            .on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
                let place = &mut get_mut(s).wide;
                let wide = Some(is_wide(width));
                if *place == wide {
                    tx.live_only();
                } else {
                    *place = wide;
                }
            })
            .child(upper)
            .children(navigation)
    }

    /// The content below the bar. Each destination scrolls for itself.
    fn body(&self, state: &MobileShellState, kit: &Kit, content: El) -> El {
        let key = format!("{}/body/{}", state.key, self.current.key_part());
        let body = col().key(key).role("main").w_full().grow(1.0).min_h(0.0);
        if !self.scrolls {
            return body.child(content);
        }
        let body = body.scroll(ScrollSpec::default()).child(content);
        match self.refreshing {
            Some(busy) => self.pulled(state, kit, body, busy),
            None => body,
        }
    }
}
