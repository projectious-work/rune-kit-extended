//! `TabView`: tablature in lines that are as wide as the room.

use crate::view::tokens::Readable;
use rune::{El, col, row, text};
use rune_kit::Kit;

use super::{Look, shown, window};
use crate::model::base::effort::Room;
use crate::model::chords::{Tab, systems};
use crate::view::messages::{ChordMessages, fill};
use crate::view::render::{letters_of, sheet};
use crate::view::tokens::{caption, measures, text_roles};

/// A tablature and how it is shown. The host keeps it.
#[derive(Clone, Debug)]
pub struct TabState {
    key: String,
    title: String,
    tab: Tab,
    current: Option<usize>,
    width: f32,
}

impl TabState {
    /// A tablature with a title, which is also its accessible name. The key tells it from others in the
    /// window.
    pub fn new(key: impl Into<String>, title: impl Into<String>, tab: Tab) -> TabState {
        TabState {
            key: key.into(),
            title: title.into(),
            tab,
            current: None,
            width: 0.0,
        }
    }

    /// Shows another tablature. No beat is marked then.
    pub fn set_tab(&mut self, tab: Tab) {
        self.tab = tab;
        self.current = None;
    }

    /// Marks the beat that sounds now, as its place in [`Tab::beats`], or none.
    pub fn set_current(&mut self, beat: Option<usize>) {
        self.current = beat;
    }

    /// The beat that is marked.
    pub fn current(&self) -> Option<usize> {
        self.current
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// What it shows.
    pub fn tab(&self) -> &Tab {
        &self.tab
    }
}

/// The host's [`TabState`]: a line for each string, with the frets on them and signs for how they are
/// played. Bars go on in the next line where the room ends, also on a phone.
///
/// ```
/// use rune_kit_extended::model::chords::Tab;
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::chords::{TabState, TabView};
///
/// struct App {
///     riff: TabState,
/// }
/// let riff = Tab::parse("G|-0h2-2-|\nD|------0-|")?;
/// let app = App { riff: TabState::new("riff", "Riff", riff) };
/// let _view = TabView::new(|a: &App| &a.riff, |a: &mut App| &mut a.riff)
///     .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::chords::ChordError>(())
/// ```
#[must_use = "build gives the element"]
#[derive(Debug)]
pub struct TabView<S> {
    get: fn(&S) -> &TabState,
    get_mut: fn(&mut S) -> &mut TabState,
}

impl<S: 'static> TabView<S> {
    /// A tablature whose state `get` and `get_mut` find.
    pub fn new(get: fn(&S) -> &TabState, get_mut: fn(&mut S) -> &mut TabState) -> TabView<S> {
        TabView { get, get_mut }
    }

    /// The element, as wide as its parent and as high as it needs.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let get_mut = self.get_mut;
        let element = element((self.get)(s), kit);
        element.on_layout_tx(move |s: &mut S, [_, _, width, _], _| get_mut(s).width = width)
    }
}

/// The element, which does not learn its width by itself.
pub(super) fn element(state: &TabState, kit: &Kit) -> El {
    let layout = measures(kit);
    let room = Room::new();
    let roles = text_roles(kit);
    let title = Some(shown(&state.title, &room)).filter(|title| !title.is_empty());
    let title = title.map(|title| {
        text(title)
            .readable(kit)
            .key(format!("{}/title", state.key))
            .font(roles.style(roles.h5))
            .color(kit.c.text_base)
            .wrap()
            .self_stretch()
    });
    let wide = if state.width > 0.0 {
        state.width
    } else {
        // Before the first layout nothing is known but the window.
        window(kit)
    };
    let name = if state.title.trim().is_empty() {
        kit.ext::<ChordMessages>().tab.clone()
    } else {
        state.title.clone()
    };
    col()
        .key(state.key.clone())
        .self_stretch()
        .min_w(0.0)
        .gap(layout.space.related)
        .children(title)
        .child(lines(&state.tab, &name, state.current, wide, &room, kit))
}

/// The lines of a tablature. A voice reads them bar by bar.
pub(super) fn lines(
    tab: &Tab,
    name: &str,
    current: Option<usize>,
    width: f32,
    room: &Room,
    kit: &Kit,
) -> El {
    let look = Look::of(kit);
    let layout = measures(kit);
    // The words over the beats are texts of others, too.
    let tab = tab.with_words(|words| shown(words, room));
    let letters = letters_of(look.font);
    let drawn = systems(&tab, width, look.metrics, &letters, current);
    let said = say(&tab, current, kit);
    let count = said.len();
    let quiet = |words: String| {
        text(words)
            .readable(kit)
            .font(caption(kit))
            .color(look.quiet)
            .wrap()
            .self_stretch()
    };
    let mut whole = col()
        .role("list")
        .label(name.to_owned())
        .self_stretch()
        .min_w(0.0)
        .gap(layout.space.control);
    for system in drawn {
        if !system.heading.is_empty() {
            whole = whole.child(quiet(shown(&system.heading, room)));
        }
        let high = system.sheet.size[1];
        // Each bar is an item that lies over its part of the drawing.
        let bars = system.bars.into_iter().map(|(at, [x, wide])| {
            row()
                .role("listitem")
                .label(said[at].clone())
                .position_in_set(at + 1, count)
                .absolute(x, 0.0)
                .size(wide, high)
        });
        let bars: Vec<_> = bars.collect();
        whole = whole.child(sheet(system.sheet, look.font, look.color()).children(bars));
    }
    whole.children(tab.remarks().iter().map(|words| quiet(shown(words, room))))
}

/// What a voice says for each bar.
fn say(tab: &Tab, current: Option<usize>, kit: &Kit) -> Vec<String> {
    let words = kit.ext::<ChordMessages>();
    let number = |at: usize| fill(&words.bar, &[("number", &(at + 1).to_string())]);
    let mut said: Vec<Vec<String>> = (0..tab.bars()).map(|at| vec![number(at)]).collect();
    for (at, said) in said.iter_mut().enumerate() {
        if tab.repeats(at)[0] {
            said.push(words.repeat_begins.clone());
        }
    }
    for (count, (bar, beat)) in tab.beats().enumerate() {
        let notes = beat.notes().iter().map(|note| words.say_tab_note(note));
        let notes = notes.collect::<Vec<_>>().join(" ");
        let mut own = Vec::new();
        if current == Some(count) {
            own.push(words.current.clone());
        }
        if !beat.words().is_empty() {
            own.push(beat.words().to_owned());
        }
        own.push(if notes.is_empty() {
            words.rest.clone()
        } else {
            notes
        });
        said[bar].push(own.join(": "));
    }
    for (at, said) in said.iter_mut().enumerate() {
        if tab.repeats(at)[1] {
            said.push(words.repeat_ends.clone());
        }
    }
    said.into_iter().map(|said| said.join(", ")).collect()
}
