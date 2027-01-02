//! `SongView`: a song with its chords, which the user can move to another key.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Icon, LiveRegion, Tx, TxHandler, col, row, text};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit, glyphs};

use super::lyrics::{Lines, copied};
use super::{ChordDiagram, shown, tab, window};
use crate::model::base::effort::Room;
use crate::model::chords::{Detail, Naming, Section, SectionKind, Song, SongLine, Tuning};
use crate::view::messages::{ChordMessages, fill};
use crate::view::tokens::{Design, caption, measures, text_roles};

/// The most half steps that the buttons move the chords, up and down.
const MOST: i32 = 11;
/// The most fingerings that stand above a song.
const PICTURES: usize = 40;

/// Below this width, in sizes of small text, the buttons stand under the title.
const NARROW: f32 = 36.0;

/// Strings with a finger on two of them.
static FINGERS: Icon = Icon {
    name: "chords-fingers",
    view: 16.0,
    body: r#"<path d="M3 2.5H13V13.5H3ZM8 2.5V13.5M3 8H13" stroke="currentColor" stroke-width="1.2" fill="none"/><circle cx="8" cy="5.2" r="1.7" fill="currentColor"/><circle cx="3" cy="10.8" r="1.7" fill="currentColor"/>"#,
};

/// What the user did. The state holds it already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SongEvent {
    /// The chords are so many half steps above those of the text, or below if negative.
    Moved(i32),
    /// The fingerings are shown, or no more.
    Fingerings(bool),
}

/// A song and how it is shown. The host keeps it.
#[derive(Clone, Debug)]
pub struct SongState {
    key: String,
    song: Song,
    /// The song as it is shown, in its key.
    moved: Song,
    steps: i32,
    naming: Naming,
    tuning: Tuning,
    fingerings: bool,
    width: f32,
}

impl SongState {
    /// A song as it is written, with the fingerings for a guitar. The key tells it from others in the
    /// window.
    pub fn new(key: impl Into<String>, song: Song) -> SongState {
        SongState {
            key: key.into(),
            moved: song.clone(),
            song,
            steps: 0,
            naming: Naming::default(),
            tuning: Tuning::guitar(),
            fingerings: true,
            width: 0.0,
        }
    }

    /// How its chords are called.
    #[must_use]
    pub fn naming(mut self, naming: Naming) -> SongState {
        self.naming = naming;
        self
    }

    /// The strings for which it shows fingerings.
    #[must_use]
    pub fn tuning(mut self, tuning: Tuning) -> SongState {
        self.tuning = tuning;
        self
    }

    /// Calls the chords in another way.
    pub fn set_naming(&mut self, naming: Naming) {
        self.naming = naming;
    }

    /// Shows fingerings for other strings.
    pub fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    /// Shows another song, moved as far as the one before.
    pub fn set_song(&mut self, song: Song) {
        self.moved = song.transposed(self.steps);
        self.song = song;
    }

    /// The song as it is written.
    pub fn song(&self) -> &Song {
        &self.song
    }

    /// The song as it is shown.
    pub fn shown(&self) -> &Song {
        &self.moved
    }

    /// How many half steps the chords are above those of the text.
    pub fn steps(&self) -> i32 {
        self.steps
    }

    /// Moves the chords to so many half steps above those of the text, from -11 to 11.
    pub fn move_to(&mut self, steps: i32) {
        self.steps = steps.clamp(-MOST, MOST);
        self.moved = self.song.transposed(self.steps);
    }

    /// Whether the fingerings are shown.
    pub fn shows_fingerings(&self) -> bool {
        self.fingerings
    }

    /// Shows the fingerings or hides them.
    pub fn show_fingerings(&mut self, on: bool) {
        self.fingerings = on;
    }

    /// How the notes are called.
    #[cfg(feature = "file-export")]
    pub(super) fn names(&self) -> Naming {
        self.naming
    }
}

type Emit<S> = Rc<dyn Fn(&mut S, SongEvent, &mut Tx)>;

/// The host's [`SongState`]: title, fingerings and sections, with the chords over their syllables and
/// buttons that move them to another key. Lines go on below where the room ends, also on a phone.
///
/// ```
/// use rune_kit_extended::model::chords::{Naming, Song};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::chords::{SongState, SongView};
///
/// struct App {
///     song: SongState,
/// }
/// let song = Song::parse("{title: Shenandoah}\nOh [C]Shenandoah", Naming::English)?;
/// let app = App { song: SongState::new("song", song) };
/// let _view = SongView::new(|a: &App| &a.song, |a: &mut App| &mut a.song)
///     .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::chords::ChordError>(())
/// ```
#[must_use = "build gives the element"]
pub struct SongView<S> {
    get: fn(&S) -> &SongState,
    get_mut: fn(&mut S) -> &mut SongState,
    emit: Option<Emit<S>>,
    toolbar: bool,
}

impl<S: 'static> SongView<S> {
    /// A song whose state `get` and `get_mut` find.
    pub fn new(get: fn(&S) -> &SongState, get_mut: fn(&mut S) -> &mut SongState) -> SongView<S> {
        SongView {
            get,
            get_mut,
            emit: None,
            toolbar: true,
        }
    }

    /// Reports what the user did.
    pub fn on_event(mut self, f: impl Fn(&mut S, SongEvent, &mut Tx) + 'static) -> Self {
        self.emit = Some(Rc::new(f));
        self
    }

    /// Whether it has its buttons; on unless turned off.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.toolbar = on;
        self
    }

    /// The element, as wide as its parent and as high as it needs.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let get_mut = self.get_mut;
        let element = self.element((self.get)(s), kit, true);
        element.on_layout_tx(move |s: &mut S, [_, _, width, _], _| get_mut(s).width = width)
    }

    /// The element, which does not learn its width by itself. Without `live` its buttons do nothing.
    pub(super) fn element(&self, state: &SongState, kit: &Kit, live: bool) -> El {
        let room = Room::new();
        let words = kit.ext::<ChordMessages>();
        let layout = measures(kit);
        let page = Page {
            state,
            kit,
            lines: Lines::new(kit, &room, &words, state.naming),
        };
        let mut root = col()
            .key(state.key.clone())
            .role("group")
            .label(page.name())
            .self_stretch()
            .min_w(0.0)
            .gap(layout.space.group)
            // A drag goes on from line to line, and a copy has the chords where they belong.
            .selection_group(true)
            .selection_copy(copied)
            .child(self.head(&page, live));
        if state.fingerings {
            root = root.children(page.fingerings());
        }
        let sections = state.moved.sections().iter().enumerate();
        root = root.children(sections.map(|(at, section)| page.section(at, section)));
        root.children(page.foot())
    }

    fn head(&self, page: &Page<'_>, live: bool) -> El {
        let layout = measures(page.kit);
        if self.toolbar && page.wide() < NARROW * caption(page.kit).size {
            return col()
                .self_stretch()
                .gap(layout.space.control)
                .child(page.title().self_stretch())
                .child(row().child(self.tools(page, live)));
        }
        let mut line = row()
            .self_stretch()
            .items_start()
            .gap(layout.space.related)
            .child(page.title().grow(1.0).flex_basis(0.0).min_w(0.0));
        if self.toolbar {
            line = line.child(self.tools(page, live));
        }
        line
    }

    fn tools(&self, page: &Page<'_>, live: bool) -> El {
        let (kit, state, words) = (page.kit, page.state, page.lines.words);
        let layout = measures(kit);
        let (get, get_mut) = (self.get, self.get_mut);
        let button = |icon: &'static Icon, name: &str, part: &str, press: TxHandler| {
            let press = if live { press } else { TxHandler::any(|_| {}) };
            let button = IconButton::new(icon)
                .variant(IconButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .help(name.to_owned())
                .press_on_return(true)
                .on_press(press);
            (button, name.to_owned(), format!("{}/{part}", state.key))
        };
        let done = |(button, name, key): (IconButton, String, String)| {
            button.build(kit).key(key).label(name)
        };
        let step = |by: i32| {
            let (emit, moved) = (self.emit.clone(), words.moved.clone());
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let steps = get(s).steps + by;
                get_mut(s).move_to(steps);
                let steps = get(s).steps;
                let said = fill(&moved, &[("steps", &signed(steps))]);
                tx.announce(said, LiveRegion::Polite);
                if let Some(emit) = &emit {
                    emit(s, SongEvent::Moved(steps), tx);
                }
            })
        };
        let emit = self.emit.clone();
        let turn = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            let state = get_mut(s);
            state.fingerings = !state.fingerings;
            let on = state.fingerings;
            if let Some(emit) = &emit {
                emit(s, SongEvent::Fingerings(on), tx);
            }
        });
        let steps = text(signed(state.steps))
            .readable(kit)
            .key(format!("{}/steps", state.key))
            .label(fill(&words.moved, &[("steps", &signed(state.steps))]))
            .font(caption(kit))
            .color(kit.ext::<Design>().state.text_quiet)
            .single_line()
            .font_features([(*b"tnum", 1)]);
        // As wide as the longest number, so that the buttons keep their places.
        let steps = row()
            .min_w(caption(kit).size * 2.0)
            .justify_center()
            .child(steps);
        let (fingers, name, key) = button(&FINGERS, &words.fingers, "fingers", turn);
        row()
            .key(format!("{}/toolbar", state.key))
            .role("toolbar")
            .label(words.toolbar.clone())
            .shrink_by(0.0)
            .items_center()
            .gap(layout.space.related)
            .child(done(button(
                &glyphs::MINUS,
                &words.lower,
                "lower",
                step(-1),
            )))
            .child(steps)
            .child(done(button(
                &glyphs::PLUS,
                &words.higher,
                "higher",
                step(1),
            )))
            .child(done((fingers.pressed(state.fingerings), name, key)))
    }
}

/// A number with its sign, and a true minus.
fn signed(steps: i32) -> String {
    match steps {
        0 => "0".to_owned(),
        1.. => format!("+{steps}"),
        _ => format!("−{}", steps.abs()),
    }
}

struct Page<'a> {
    state: &'a SongState,
    kit: &'a Kit,
    lines: Lines<'a>,
}

impl Page<'_> {
    fn wide(&self) -> f32 {
        if self.state.width > 0.0 {
            self.state.width
        } else {
            window(self.kit)
        }
    }

    fn name(&self) -> String {
        let title = self.state.song.detail(Detail::Title);
        title.map_or_else(|| self.lines.words.song.clone(), str::to_owned)
    }

    /// Quiet text on lines of its own.
    fn quiet(&self, words: &str) -> El {
        text(shown(words, self.lines.room))
            .readable(self.kit)
            .font(caption(self.kit))
            .color(self.kit.ext::<Design>().state.text_quiet)
            .wrap()
            .self_stretch()
    }

    /// Title, artist and how it is played.
    fn title(&self) -> El {
        let song = &self.state.moved;
        let words = self.lines.words;
        let roles = text_roles(self.kit);
        let title = text(shown(&self.name(), self.lines.room))
            .readable(self.kit)
            .role("heading")
            .font(roles.style(roles.h4))
            .color(self.kit.c.text_strong)
            .wrap()
            .self_stretch();
        let second = song.all(Detail::Subtitle).chain(song.all(Detail::Artist));
        let second = second.collect::<Vec<_>>().join(" · ");
        let of = |detail: Detail| song.detail(detail);
        let named = |text: &str, place: &str, value: &str| fill(text, &[(place, value)]);
        let key = song.key().map(|key| key.name(self.state.naming));
        let key = key.or_else(|| of(Detail::Key).map(str::to_owned));
        let tempo = of(Detail::Tempo).map(|tempo| {
            if tempo.parse::<f32>().is_ok() {
                named(&words.tempo, "beats", tempo)
            } else {
                tempo.to_owned()
            }
        });
        let facts = [
            key.map(|key| named(&words.key, "key", &key)),
            of(Detail::Capo).map(|fret| named(&words.capo, "fret", fret)),
            of(Detail::Time).map(str::to_owned),
            tempo,
        ];
        let facts = facts.into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let lines = [second, facts].into_iter().filter(|line| !line.is_empty());
        col()
            .gap(measures(self.kit).space.control)
            .child(title)
            .children(lines.map(|line| self.quiet(&line)))
    }

    /// A picture for each chord that has a fingering.
    fn fingerings(&self) -> Option<El> {
        let song = &self.state.moved;
        let chords = song.chords().into_iter();
        let found =
            chords.filter_map(|chord| Some((chord, song.fingering(chord, &self.state.tuning)?)));
        let pictures = found
            .take(PICTURES)
            .enumerate()
            .map(|(at, (chord, fingering))| {
                ChordDiagram::new(&fingering)
                    .chord(chord)
                    .naming(self.state.naming)
                    .build(format!("{}/fingering/{at}", self.state.key), self.kit)
            });
        let pictures: Vec<_> = pictures.collect();
        let layout = measures(self.kit);
        (!pictures.is_empty()).then(|| {
            row()
                .key(format!("{}/fingerings", self.state.key))
                .role("group")
                .label(self.lines.words.fingerings.clone())
                .self_stretch()
                .flex_wrap()
                .gap(layout.space.related)
                .children(pictures)
        })
    }

    fn section(&self, at: usize, section: &Section) -> El {
        let layout = measures(self.kit);
        let words = self.lines.words;
        let own = Some(section.label.trim()).filter(|label| !label.is_empty());
        let seen = own
            .map(str::to_owned)
            .or_else(|| words.section(&section.kind));
        let name = seen.clone().unwrap_or_else(|| match section.kind {
            SectionKind::Verse => words.verse.clone(),
            SectionKind::Tab => words.tab.clone(),
            SectionKind::Grid => words.grid.clone(),
            _ => words.lines.clone(),
        });
        let roles = text_roles(self.kit);
        let label = seen.map(|label| {
            text(shown(&label, self.lines.room))
                .readable(self.kit)
                .font(roles.style(roles.overline))
                .color(self.kit.ext::<Design>().state.text_quiet)
                .wrap()
                .self_stretch()
                .a11y_hidden()
        });
        let is_chorus = section.kind == SectionKind::Chorus;
        // The chorus steps in, with a fine line that shows how far it goes.
        let inset = if is_chorus {
            layout.space.group + layout.shape.line_strong
        } else {
            0.0
        };
        let wide = self.wide();
        let beat = section.lines.iter().flat_map(|line| match line {
            SongLine::Grid(cells) => cells.as_slice(),
            _ => &[],
        });
        let beat = self.lines.beat(beat);
        let lines = section.lines.iter();
        let mut lines: Vec<_> = lines
            .map(|line| self.line(line, wide - inset, beat, &name))
            .collect();
        if self.state.steps != 0 && section.lines.iter().any(|l| matches!(l, SongLine::Tab(_))) {
            lines.push(self.quiet(&words.tab_stays));
        }
        // A tablature is a list by itself.
        let is_list = !section.lines.iter().all(|l| matches!(l, SongLine::Tab(_)));
        let mut body = col();
        if is_list {
            body = body.role("list").label(name.clone());
        }
        let body = body
            .self_stretch()
            .grow(1.0)
            .min_w(0.0)
            .gap(layout.space.control)
            .children(lines);
        let body = if is_chorus {
            let line = col()
                .w(layout.shape.line_strong)
                .shrink_by(0.0)
                .self_stretch()
                .fill(self.kit.c.border_strong);
            row()
                .self_stretch()
                .min_w(0.0)
                .gap(layout.space.group)
                .child(line)
                .child(body.flex_basis(0.0))
        } else {
            // In a column it only has to be as wide as the others.
            body.grow(0.0)
        };
        col()
            .key(format!("{}/section/{at}", self.state.key))
            .self_stretch()
            .min_w(0.0)
            .gap(layout.space.control)
            .children(label)
            .child(body)
    }

    fn line(&self, line: &SongLine, wide: f32, beat: f32, name: &str) -> El {
        let item = |said: String, element: El| {
            col()
                .role("listitem")
                .label(said)
                .self_stretch()
                .min_w(0.0)
                .child(element)
        };
        match line {
            SongLine::Lyrics(pieces) if pieces.is_empty() => {
                col().h(measures(self.kit).space.related).a11y_hidden()
            }
            SongLine::Lyrics(pieces) => item(
                self.lines.said(pieces),
                self.lines.lyrics(pieces).a11y_hidden(),
            ),
            SongLine::Comment(words) => {
                let roles = text_roles(self.kit);
                let words = shown(words, self.lines.room);
                let said = words.clone();
                let seen = text(words)
                    .readable(self.kit)
                    .font(rune::TextStyle {
                        italic: true,
                        ..roles.style(roles.body)
                    })
                    .color(self.kit.ext::<Design>().state.text_quiet)
                    .wrap()
                    .self_stretch();
                item(said, seen.a11y_hidden())
            }
            SongLine::Tab(tab) => tab::lines(tab, name, None, wide, self.lines.room, self.kit),
            SongLine::Grid(cells) => {
                item(self.lines.said_grid(cells), self.lines.grid(cells, beat))
            }
            SongLine::AsWritten(line) => {
                let seen = self.lines.as_written(line);
                row().self_stretch().min_w(0.0).scroll_x().child(seen)
            }
        }
    }

    /// Who wrote it and who holds the rights.
    fn foot(&self) -> Option<El> {
        let (song, words) = (&self.state.song, self.lines.words);
        let mut lines = Vec::new();
        for (detail, template) in [
            (Detail::Lyricist, &words.words),
            (Detail::Composer, &words.music),
            (Detail::Arranger, &words.arranged),
        ] {
            let names = song.all(detail).collect::<Vec<_>>().join(", ");
            if !names.is_empty() {
                lines.push(fill(template, &[("name", &names)]));
            }
        }
        lines.extend(song.all(Detail::Copyright).map(str::to_owned));
        (!lines.is_empty()).then(|| {
            col()
                .self_stretch()
                .children(lines.iter().map(|line| self.quiet(line)))
        })
    }
}
