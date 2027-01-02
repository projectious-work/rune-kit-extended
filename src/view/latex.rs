//! Module `view.latex`: an editor for the source of LaTeX (`latex-workbench`). The host keeps the files
//! and runs the program that sets the pages; the editor shows what that program found at its lines, and
//! a quick look at the formula or drawing at the caret without it.

mod paint;
mod panels;
mod state;

use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, col};
use rune_kit::Kit;

use crate::model::base::SourceMistake;
use crate::model::latex::{LATEX_SOURCE, LatexFault, LatexNoteKind, latex_hints, suggest_latex};
use crate::view::messages::{LatexMessages, NotationMessages};
use crate::view::patterns::SourceEditor;
use crate::view::patterns::source_code::{Code, LineNote};
use crate::view::tokens::measures;
pub use state::LatexState;

/// What the user wants of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LatexEvent {
    /// The source is another one: [`LatexState::text`].
    Changed,
    /// Set the pages. Answer with [`LatexState::set_notes`].
    Build,
    /// Show what this line of the open file made, such as with
    /// [`PageSync::place`](crate::model::latex::PageSync::place).
    ShowOnPage {
        /// The line, counted from one.
        line: usize,
    },
    /// Open another file, whose problem the user chose. Answer with [`LatexState::open`] and
    /// [`LatexState::go_to`].
    OpenFile {
        /// The file, as the log names it.
        file: String,
        /// The line of the problem, counted from one.
        line: Option<usize>,
    },
}

type Emit<S> = Rc<dyn Fn(&mut S, LatexEvent, &mut Tx)>;
type Draw = dyn Fn(&str, &Kit) -> Option<El>;
type Draws = Rc<Draw>;

struct Link<S> {
    /// Takes no input, for a story.
    still: bool,
    key: Rc<str>,
    get_mut: fn(&mut S) -> &mut LatexState,
    emit: Option<Emit<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            still: self.still,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    fn emit(&self, s: &mut S, event: LatexEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    fn build(&self, s: &mut S, tx: &mut Tx) {
        if (self.get_mut)(s).begin() {
            self.emit(s, LatexEvent::Build, tx);
        }
    }

    fn show(&self, s: &mut S, tx: &mut Tx) {
        let line = (self.get_mut)(s).line();
        self.emit(s, LatexEvent::ShowOnPage { line }, tx);
    }

    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        if event.key != Key::Enter || !(event.mods.cmd || event.mods.ctrl) || event.mods.alt {
            return false;
        }
        if event.mods.shift {
            self.show(s, tx);
        } else {
            self.build(s, tx);
        }
        true
    }
}

/// An editor for a source text of LaTeX: with the numbers of its lines, the problems of the last build
/// at their lines and in a list, help for what can stand at the caret, and a quick look at the formula
/// there. Brackets and environments that stay open show at once, without a build.
///
/// Cmd+Enter or Ctrl+Enter sets the pages; with Shift it shows the line of the caret on its page.
///
/// ```
/// # use rune_kit_extended::model::latex::{PageSync, read_latex_log};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::latex::{LatexEditor, LatexEvent, LatexState};
/// # use rune_kit_extended::view::viewers::PageViewState;
/// struct App {
///     letter: LatexState,
///     pages: PageViewState,
///     sync: PageSync,
/// }
/// # fn view(app: &App, kit: &Kit) {
/// let mut layer = Vec::new();
/// let editor = LatexEditor::new("letter", |app: &mut App| &mut app.letter)
///     .on_event(|app, event, _| match event {
///         LatexEvent::Build => {
///             // The application runs LaTeX here, and answers when it is done.
///             let log = "! Undefined control sequence.\nl.3 \\helo\n";
///             app.letter.set_notes(read_latex_log(log));
///         }
///         LatexEvent::ShowOnPage { line } => {
///             let sizes = [[595.0, 842.0]];
///             if let Some(place) = app.sync.place(app.letter.file(), line, &sizes) {
///                 app.pages.show_place(place.page, place.areas);
///             }
///         }
///         _ => {}
///     })
///     .build_in(&app.letter, kit, &mut layer);
/// # }
/// ```
#[must_use = "build_in gives the element"]
pub struct LatexEditor<S> {
    link: Link<S>,
    draws: Option<Draws>,
}

impl<S: 'static> LatexEditor<S> {
    /// The editor of the state that `state` finds in the host; `key` is unique in the window.
    pub fn new(key: impl Into<String>, state: fn(&mut S) -> &mut LatexState) -> LatexEditor<S> {
        LatexEditor {
            link: Link {
                key: key.into().into(),
                still: false,
                get_mut: state,
                emit: None,
            },
            draws: None,
        }
    }

    /// Reports what the user wants.
    pub fn on_event(mut self, f: impl Fn(&mut S, LatexEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Draws the source of a drawing at the caret, such as of TikZ, for the quick look; `None` if it
    /// cannot. It runs each time that the editor is built, so the host keeps what takes long.
    pub fn drawing(mut self, f: impl Fn(&str, &Kit) -> Option<El> + 'static) -> Self {
        self.draws = Some(Rc::new(f));
        self
    }

    /// The element, which fills the place that its parent gives it. The list at the caret goes into
    /// `layer`, which the host draws last.
    pub fn build_in(self, state: &LatexState, kit: &Kit, layer: &mut Vec<El>) -> El {
        let texts = kit.ext::<LatexMessages>().into_owned();
        let link = &self.link;
        let source = source(link, state, &texts, kit, layer);
        col()
            .key(link.key.to_string())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(measures(kit).space.related)
            .child(panels::bar(link, state, &texts, kit))
            .child(source)
            .children(panels::preview(
                link,
                state,
                self.draws.as_deref(),
                &texts,
                kit,
            ))
            .child(panels::problems(link, state, &texts, kit))
    }
}

fn source<S: 'static>(
    link: &Link<S>,
    state: &LatexState,
    texts: &LatexMessages,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let (keys, moves, changes) = (link.clone(), link.clone(), link.clone());
    let get_mut = link.get_mut;
    let words = kit.ext::<NotationMessages>().into_owned();
    let guide = latex_hints(&|english| words.say(english));
    let wrong = |fault: &LatexFault| {
        let words = texts.fault(&fault.kind);
        SourceMistake::new(fault.at.clone(), words)
    };
    let mut notes: Vec<LineNote> = Vec::new();
    for (line, note) in state.own_notes() {
        let error = note.kind == LatexNoteKind::Error;
        match notes.iter_mut().find(|own| own.line == line) {
            Some(own) => {
                own.error |= error;
                if own.words.len() < 400 {
                    own.words.push('\n');
                    own.words.push_str(&note.words);
                }
            }
            None => notes.push(LineNote {
                line,
                error,
                words: note.words.clone(),
            }),
        }
    }
    notes.sort_by_key(|note| note.line);
    let editor = SourceEditor::new(format!("{}/source", link.key), state.file(), state.draft())
        .suggest(move |text, caret| suggest_latex(text, caret, &|english| words.say(english)))
        .guide(guide)
        .code(Code {
            notes,
            wrong: state.fault().map(wrong),
            fine: if state.text().len() > LATEX_SOURCE {
                texts.unchecked.clone()
            } else {
                texts.whole.clone()
            },
            paint: paint::colors,
            keys: Rc::new(move |s: &mut S, event, tx| keys.key(s, event, tx)),
            moved: Rc::new(move |s: &mut S, _| (moves.get_mut)(s).look()),
        });
    if link.still {
        return editor.build_in(kit, layer);
    }
    editor
        .on_change(
            move |s: &mut S| Some((get_mut)(s).draft_mut()),
            move |s: &mut S, tx| {
                (changes.get_mut)(s).read();
                changes.emit(s, LatexEvent::Changed, tx);
            },
        )
        .build_in(kit, layer)
}

/// The story: a source with a problem and a formula at the caret.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_editor(kit: &Kit) -> El {
    use crate::model::latex::LatexNote;

    const SOURCE: &str = "\\section{Offer} % first part\nThe price is $\\frac{a}{b}$ today.\nHere is \\helo a command.";
    let mut state = LatexState::new("offer.tex", SOURCE);
    let note = |kind, line, words: &str| LatexNote::new(kind, Some(line), words);
    state.set_notes(vec![
        note(LatexNoteKind::Error, 3, "Undefined control sequence."),
        note(LatexNoteKind::Warning, 9, "Reference `x' undefined.").in_file("end.tex"),
    ]);
    state.show_story(SOURCE.find("frac").unwrap_or(0));
    let mut layer = Vec::new();
    let mut editor = LatexEditor::new("story-latex", |state: &mut LatexState| state);
    editor.link.still = true;
    let editor = editor.build_in(&state, kit, &mut layer);
    col().size(520.0, 620.0).child(editor).children(layer)
}
