//! One panel over the whole dashboard, and the way back (`dashboard-layouts@v2`).
//!
//! What is maximized is kept beside the layout, never in it: the shares, the closed panels and a
//! stored layout stay as they are.

use rune::{El, Icon, Key, KeyEvent, LiveRegion, Tx};
use rune_kit::{Kit, glyphs};

use super::panels::{Dashboard, DashboardEvent, Link, header_button};
use crate::model::base::Id;
use crate::view::messages::{Messages, fill};

/// Four corners that point inwards: the panel gives the space back.
pub(super) static SHOW_ALL: Icon = Icon {
    name: "dashboard-show-all",
    view: 16.0,
    body: r#"<path d="M6 2.5V6H2.5M10 2.5V6H13.5M13.5 10H10V13.5M2.5 10H6V13.5" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// Hides everything beside the way from `node` to the element with the key `pane`, which so gets
/// all the room. `false`, and nothing hidden, if it is not there.
///
/// `Dock` can draw one panel alone, but then takes the others out of the tree and puts this one at
/// another place in it, and every list in every panel is back at its top. Hidden elements stay
/// where they are, so the scroll positions, the focus and a text being typed stay too.
pub(super) fn show_only(node: &mut El, pane: &str) -> bool {
    if node.key_ref() == Some(pane) {
        return true;
    }
    let way = node.children.iter_mut().position(|c| show_only(c, pane));
    let Some(way) = way else {
        return false;
    };
    for (at, child) in node.children.iter_mut().enumerate() {
        if at == way {
            child.set_grow(1.0);
        } else {
            child.set_hidden(true);
        }
    }
    true
}

/// What a control of one panel does: the panel, and what is said when it fills the dashboard and
/// when all are shown again.
pub(super) struct Maximize<S> {
    link: Link<S>,
    panel: Id,
    button: String,
    filled: String,
    all: String,
}

impl<S> Clone for Maximize<S> {
    fn clone(&self) -> Maximize<S> {
        Maximize {
            link: self.link.clone(),
            panel: self.panel.clone(),
            button: self.button.clone(),
            filled: self.filled.clone(),
            all: self.all.clone(),
        }
    }
}

impl<S: 'static> Maximize<S> {
    /// Maximizes the panel or shows all panels again. `false` if there is nothing to do.
    fn toggle(&self, s: &mut S, tx: &mut Tx) -> bool {
        // A drag of a finger may still wait for its end; it belongs to the layout.
        if (self.link.get)(s).preview.is_some() {
            self.link.release(s, tx);
        }
        let state = (self.link.get)(s);
        if !state.can_maximize() {
            return false;
        }
        let next = state.maximized().is_none().then(|| self.panel.clone());
        let said = if next.is_some() {
            &self.filled
        } else {
            &self.all
        };
        self.link.maximize(s, next, said, tx);
        true
    }

    /// *Alt+Enter*, from anywhere in the panel that does not use it itself.
    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        let other = mods.shift || mods.cmd || mods.ctrl || mods.logo;
        event.key == Key::Enter && mods.alt && !other && self.toggle(s, tx)
    }

    /// The same from the move handle, which a maximized panel does not show: the focus goes to the
    /// button that shows all panels again.
    pub(super) fn key_of_handle(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let done = self.key(s, event, tx);
        if done {
            tx.focus(self.button.clone(), true);
        }
        done
    }

    /// A double click on the header. The header takes no focus, so the button gets it, and
    /// *Escape* works at once.
    pub(super) fn double_click(&self, s: &mut S, tx: &mut Tx) {
        if self.toggle(s, tx) {
            tx.focus(self.button.clone(), false);
        }
    }
}

impl<S: 'static> Link<S> {
    fn maximize(&self, s: &mut S, next: Option<Id>, said: &str, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.maximized() == next.as_ref() || state.maximize(next.clone()).is_err() {
            return;
        }
        tx.announce(said.to_owned(), LiveRegion::Polite);
        self.send(s, DashboardEvent::MaximizedChanged(next), tx);
    }

    /// *Escape* shows all panels, unless a control inside the panel used the key.
    pub(super) fn escape(&self, s: &mut S, event: &KeyEvent, said: &str, tx: &mut Tx) -> bool {
        let mods = event.mods;
        let held = mods.shift || mods.cmd || mods.ctrl || mods.alt || mods.logo;
        if event.key != Key::Escape || held || (self.get)(s).maximized().is_none() {
            return false;
        }
        self.maximize(s, None, said, tx);
        true
    }
}

impl<S: 'static> Dashboard<'_, S> {
    pub(super) fn maximizer(&self, kit: &Kit, key: &str, panel: &Id) -> Maximize<S> {
        let messages = kit.ext::<Messages>();
        let title = self.title_of(panel);
        Maximize {
            link: self.link.clone(),
            panel: panel.clone(),
            button: format!("{key}/panel/{}/maximize", panel.key_part()),
            filled: fill(&messages.dashboard_maximized, &[("title", title)]),
            all: messages.dashboard_all_shown.clone(),
        }
    }

    /// The button beside the one that closes the panel.
    pub(super) fn maximize_button(&self, kit: &Kit, way: &Maximize<S>, filled: bool) -> El {
        let messages = kit.ext::<Messages>();
        let title = self.title_of(&way.panel);
        let (icon, name, hint) = if filled {
            let name = messages.dashboard_show_all.clone();
            (&SHOW_ALL, name, &messages.dashboard_show_all_hint)
        } else {
            let name = fill(&messages.dashboard_maximize, &[("title", title)]);
            (&glyphs::FIT, name, &messages.dashboard_maximize_hint)
        };
        let press = way.clone();
        header_button(icon)
            .help(hint)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                // A click alone gives a button no focus; with it, *Escape* works at once.
                if press.toggle(s, tx) {
                    tx.focus(press.button.clone(), tx.by_keys());
                }
            })
            .build(kit)
            .key(way.button.clone())
            .label(name)
    }
}
