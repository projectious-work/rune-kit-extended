//! Short messages in the corner of the window. Every example uses them to show that a press did something.

use rune::{Color, El, Tx, row};
use rune_kit_extended::rune_kit::*;

use rune_kit_extended::view::theme_projectious::rune_theme_projectious::icons as t;

use super::super::G;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Plain,
    Saved,
    Saving,
    Download,
    Unsaved,
}

struct Note {
    key: &'static str,
    title: String,
    about: String,
    kind: Kind,
    /// The time it goes by itself, on the window's clock. `None` waits for an answer.
    until: Option<f64>,
}

/// The messages on screen, newest last.
#[derive(Default)]
pub struct Notes(Vec<Note>);

const MOST: usize = 3;
const SHORT: f64 = 4.0;
const WORK: f64 = 2.5;

impl Notes {
    /// Says what a special copy put on the clipboard.
    pub fn copied(&mut self, title: &str, about: &str, tx: &mut Tx) {
        self.show("copy", title, about, Kind::Saved, Some(SHORT), tx);
    }

    /// A message with the same key takes the place of the one before.
    fn show(&mut self, key: &'static str, title: &str, about: &str, kind: Kind, seconds: Option<f64>, tx: &mut Tx) {
        self.0.retain(|note| note.key != key);
        if self.0.len() == MOST {
            self.0.remove(0);
        }
        let until = seconds.map(|seconds| tx.clock() + seconds);
        if let Some(until) = until {
            tx.wake_at(until);
        }
        self.0.push(Note { key, title: title.into(), about: about.into(), kind, until });
    }

    /// A plain message that goes by itself.
    pub fn tell(&mut self, title: &str, about: &str, tx: &mut Tx) {
        self.show("press", title, about, Kind::Plain, Some(SHORT), tx);
    }

    /// Takes away what had its time. Saving ends with a message that it is done.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let due = |note: &Note| note.until.is_some_and(|until| until <= now + 1e-6);
        if !self.0.iter().any(due) {
            return false;
        }
        let saved = self.0.iter().any(|note| note.kind == Kind::Saving && due(note));
        self.0.retain(|note| !due(note));
        if saved {
            self.show("save", "Changes saved", "Everyone in the project sees them now.", Kind::Saved, Some(SHORT), tx);
        }
        true
    }

    fn close(&mut self, key: &str) {
        self.0.retain(|note| note.key != key);
    }

}

/// For links: says where one leads, and opens nothing.
pub fn link(s: &mut G, url: &str, tx: &mut Tx) {
    s.notes.tell("The link leads elsewhere", url, tx);
}

/// For buttons whose real work an example cannot do.
pub fn pressed(name: &'static str) -> impl Fn(&mut G, &mut Tx) + 'static {
    move |s: &mut G, tx: &mut Tx| {
        let about = "This is an example, so nothing else happens.";
        s.notes.show("press", &format!("{name} was pressed"), about, Kind::Plain, Some(SHORT), tx);
    }
}

pub fn show(kind: Kind) -> impl Fn(&mut G, &mut Tx) + 'static {
    move |s: &mut G, tx: &mut Tx| {
        let (key, title, about, seconds) = match kind {
            Kind::Plain => ("press", "Hello", "", Some(SHORT)),
            Kind::Saved => ("save", "Changes saved", "Everyone in the project sees them now.", Some(SHORT)),
            Kind::Saving => ("save", "Saving changes…", "This takes a moment.", Some(WORK)),
            Kind::Download => ("download", "Download started", "23% · 2 min left", None),
            Kind::Unsaved => ("unsaved", "Unsaved changes", "Save them before you leave this page?", None),
        };
        s.notes.show(key, title, about, kind, seconds, tx);
    }
}

pub fn layer(s: &G, k: &Kit, layer: &mut Vec<El>) {
    if s.notes.0.is_empty() {
        return;
    }
    let mut region = ToastRegion::new();
    for note in &s.notes.0 {
        let key = note.key;
        let mark = |icon, colour: Color| row().center().child(rune::icon(icon, 18.0).color(colour));
        let mut toast = Toast::new(format!("note-{key}"), note.title.clone())
            .description(note.about.clone())
            .on_close(move |s: &mut G| s.notes.close(key));
        toast = match note.kind {
            Kind::Plain => toast.lead(mark(&t::HAND_CLICK, k.c.icon_muted)),
            Kind::Saved => toast.lead(mark(&t::CIRCLE_CHECK, k.c.success.icon)),
            Kind::Saving => toast.lead(Loader::new().build(k)),
            Kind::Download => toast
                .lead(mark(&t::DOWNLOAD, k.c.icon_muted))
                .progress(0.23)
                .action(k, "Run in background", true, |s: &mut G, _: &mut Tx| s.notes.close("download"))
                .action(k, "Cancel", false, |s: &mut G, _: &mut Tx| s.notes.close("download")),
            Kind::Unsaved => toast
                .lead(mark(&t::ALERT_TRIANGLE, k.c.warning.icon))
                .action(k, "Save", true, |s: &mut G, tx: &mut Tx| {
                    s.notes.close("unsaved");
                    show(Kind::Saving)(s, tx);
                })
                .action(k, "Discard", false, |s: &mut G, _: &mut Tx| s.notes.close("unsaved")),
        };
        region = region.toast(toast.build(k));
    }
    layer.push(region.build(k));
}
