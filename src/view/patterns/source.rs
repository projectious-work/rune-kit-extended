//! `SourceEditor`: a source text with what can stand at the caret, a help and the place of a mistake
//! (`edit-beside`).

#[cfg(feature = "latex")]
pub(in crate::view) mod code;
mod draft;
pub(in crate::view) mod tools;

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{
    Align, El, Key, KeyEvent, LiveRegion, Side, Span, TextEdit, Tx, TxHandler, col, row,
    text as words,
};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Kit, PopupItem, PopupList, TextArea, TextAreaMetrics,
};

use super::signs;
use crate::model::base::effort::{brief, name};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};
use crate::view::messages::{SourceMessages, fill};
use crate::view::tokens::{caption, measures, text_roles};
pub use draft::SourceDraft;
use draft::{Choice, Suggest};
use tools::{Tool, head, line, status};

/// The size of the list at the caret, in points; it fits a phone.
const WIDTH: f32 = 260.0;
const HEIGHT: f32 = 280.0;
/// The key that Rune gives to the text within a field.
const INPUT: &str = "input";
/// Where that text is within a field that grows and has a scroll bar.
const INPUT_PATH: &str = "scroll-scroll-area/scroll/input";
/// The same beside the numbers of the lines.
const LINED_PATH: &str = "body/code-pane/input";
/// The width of a letter as a share of the size of a font for code.
const LETTER: f32 = 0.6;
/// How many letters a tab goes on at most.
const TAB: usize = 4;
/// The most buttons in the line of what can follow.
const MOST_NEXT: usize = 12;
/// The most bytes that can be typed unless the host says otherwise.
const MOST_BYTES: usize = 500_000;
/// How strong the color behind a mistake is.
const MARKED: f32 = 0.12;

type Reach<S> = Rc<dyn Fn(&mut S) -> Option<&mut SourceDraft>>;
type Changed<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

/// What the handlers of one build share.
struct Link<S> {
    draft: Reach<S>,
    changed: Changed<S>,
    suggest: Rc<Suggest>,
    /// The key of the field.
    field: String,
    /// Whether the field shows signs beside its lines, which come before the text.
    lined: bool,
    /// The width of a letter, to find a place within a line.
    letter: f32,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            draft: Rc::clone(&self.draft),
            changed: Rc::clone(&self.changed),
            suggest: Rc::clone(&self.suggest),
            field: self.field.clone(),
            lined: self.lined,
            letter: self.letter,
        }
    }
}

/// How many letters wide the text is in a font for code: a tab goes on to the next fourth letter,
/// and a sign of Chinese, Japanese or Korean is as wide as two.
fn columns(text: &str) -> usize {
    text.chars().fold(0, |at, sign| match sign {
        '\t' => at + TAB - at % TAB,
        '\u{1100}'..='\u{115f}'
        | '\u{2e80}'..='\u{a4cf}'
        | '\u{ac00}'..='\u{d7a3}'
        | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{fe6f}'
        | '\u{ff00}'..='\u{ff60}'
        | '\u{ffe0}'..='\u{ffe6}'
        | '\u{1f300}'..='\u{1f64f}'
        | '\u{1f680}'..='\u{1f6ff}'
        | '\u{1f900}'..='\u{1f9ff}'
        | '\u{20000}'..='\u{3fffd}' => at + 2,
        _ => at + 1,
    })
}

impl<S: 'static> Link<S> {
    /// Goes to the text.
    fn focus(&self, tx: &mut Tx, ring: bool) {
        if self.lined {
            tx.focus_in(self.field.clone(), INPUT, ring);
        } else {
            tx.focus(self.field.clone(), ring);
        }
    }

    /// The text changed by typing.
    fn typed(&self, s: &mut S, tx: &mut Tx) {
        if let Some(draft) = (self.draft)(s)
            && draft.typed()
        {
            // The caret of the last key can be far away: a browser, a phone and an input method give
            // letters without one.
            draft.spot = None;
            draft.look(&*self.suggest, false);
            let word = draft.unplaced();
            (self.changed)(s, tx);
            if let Some(word) = word {
                self.place(word, true, tx);
            }
        }
    }

    /// Puts the open list at its word, which begins at the byte `word`. The line of a text that was
    /// not drawn since is only known with the next frame, so it is asked `again`.
    fn place(&self, word: usize, again: bool, tx: &mut Tx) {
        let link = self.clone();
        let path = if self.lined { LINED_PATH } else { INPUT_PATH };
        let text = format!("{}/{path}", self.field);
        tx.text_line(text, word, move |s: &mut S, line, tx: &mut Tx| {
            let Some(draft) = (link.draft)(s) else {
                return;
            };
            if let Some(line) = line {
                let before = draft.text().get(line.start..word).unwrap_or("");
                // A line that is not drawn yet is not the one that was found.
                let before = &before[before.rfind('\n').map_or(0, |at| at + 1)..];
                let [x, y, width, height] = line.rect;
                let wide = columns(before) as f32 * link.letter;
                let spot = [x + wide.min(width), y, 1.0, height];
                draft.put_list(word, spot);
            }
            if again {
                link.place(word, false, tx);
            }
        });
    }

    /// Does something with the draft that changes the text, and goes back to the field for someone
    /// with a pointer. With keys the focus stays on the button.
    fn act(&self, f: impl Fn(&mut SourceDraft) -> bool + 'static) -> TxHandler {
        let link = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            if (link.draft)(s).is_some_and(&f) {
                (link.changed)(s, tx);
            }
            if !tx.by_keys() {
                link.focus(tx, false);
            }
        })
    }

    /// Puts something into the text, where the user then goes on writing.
    fn put(&self, f: impl Fn(&mut SourceDraft) -> bool + 'static) -> TxHandler {
        let link = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            if (link.draft)(s).is_some_and(&f) {
                (link.changed)(s, tx);
            }
            link.focus(tx, tx.by_keys());
        })
    }

    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let Some(draft) = (self.draft)(s) else {
            return false;
        };
        if draft.edit.is_composing() {
            return false;
        }
        let mods = event.mods;
        let space = matches!(&event.key, Key::Text(t) if t == " ");
        if (mods.ctrl && space) || (mods.alt && event.key == Key::Down) {
            // The focus is in the field, whose text is an element of its own within it.
            draft.spot = tx.input_caret(INPUT);
            draft.look(&*self.suggest, true);
            self.announce(s, tx);
            return true;
        }
        if mods.ctrl || mods.cmd || mods.alt || mods.shift {
            return false;
        }
        let Some(choice) = draft.open_choice() else {
            return event.key == Key::Enter && self.end_line(s, tx);
        };
        let (count, active) = (choice.options.len(), choice.active);
        let to = match event.key {
            Key::Down => active.map_or(0, |at| (at + 1) % count),
            Key::Up => active.map_or(count - 1, |at| (at + count - 1) % count),
            // Without a choice Enter ends the line, and Tab takes the first one.
            Key::Enter if active.is_none() => {
                draft.choice = None;
                return self.end_line(s, tx);
            }
            Key::Enter | Key::Tab => {
                let taken = choice.option(active.unwrap_or(0));
                if taken.is_some_and(|(option, typed)| draft.take(&option, &typed)) {
                    (self.changed)(s, tx);
                }
                return true;
            }
            Key::Escape => {
                draft.choice = None;
                return true;
            }
            _ => return false,
        };
        if let Some(choice) = &mut draft.choice {
            choice.active = Some(to);
        }
        self.announce(s, tx);
        true
    }

    /// Begins a line as far in as the one before it.
    fn end_line(&self, s: &mut S, tx: &mut Tx) -> bool {
        let ended = (self.draft)(s).is_some_and(SourceDraft::new_line);
        if ended {
            self.typed(s, tx);
        }
        ended
    }

    /// Says which entry of the list is chosen.
    fn announce(&self, s: &mut S, tx: &mut Tx) {
        let choice = (self.draft)(s).and_then(|draft| draft.choice.as_ref());
        if let Some(option) = choice.and_then(|choice| choice.options.get(choice.active?)) {
            tx.announce(said(option), LiveRegion::Polite);
        }
    }
}

/// An option in words.
fn said(option: &SourceOption) -> String {
    let label = name(&option.label);
    if option.detail.is_empty() {
        label.into_owned()
    } else {
        format!("{label}: {}", name(&option.detail))
    }
}

/// A text from which something is drawn, such as the rules of a grammar. It shows what can stand at the
/// caret, completes what is typed, and has a help that says how the text is written. A mistake is marked
/// in the text and said in words; the host keeps its last drawing then.
///
/// ```
/// # use rune_kit_extended::model::base::{SourceHint, SourceMistake, SourceOption};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::patterns::{SourceDraft, SourceEditor};
/// struct App {
///     color: SourceDraft,
///     shown: String,
/// }
/// let app = App { color: SourceDraft::new("red"), shown: "red".into() };
/// let known = ["red", "green", "blue"];
/// let (kit, mut layer) = (Kit::neutral(false), Vec::new());
/// let element = SourceEditor::new("color", "Color", &app.color)
///     .suggest(move |_, caret| {
///         known.map(|name| SourceOption::new(name, "a color", 0..caret, name)).into()
///     })
///     .guide(vec![SourceHint::new("red", "a color by its name")])
///     .on_change(|app: &mut App| Some(&mut app.color), move |app, _| {
///         let text = app.color.text().trim();
///         let good = known.contains(&text);
///         if good {
///             app.shown = text.into();
///         }
///         let mistake = || SourceMistake::anywhere("This color is not known.");
///         app.color.set_mistake((!good).then(mistake));
///     })
///     .build_in(&kit, &mut layer);
/// ```
#[must_use = "build_in gives the element"]
pub struct SourceEditor<'a, S> {
    key: String,
    label: String,
    draft: &'a SourceDraft,
    rows: (usize, usize),
    most: usize,
    guide: Vec<SourceHint>,
    suggest: Rc<Suggest>,
    wire: Option<(Reach<S>, Changed<S>)>,
    /// What a field with the numbers of its lines has besides.
    #[cfg(feature = "latex")]
    code: Option<code::Code<S>>,
}

impl<'a, S: 'static> SourceEditor<'a, S> {
    /// An editor with this name; `key` is unique in the window.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        draft: &'a SourceDraft,
    ) -> SourceEditor<'a, S> {
        SourceEditor {
            key: key.into(),
            label: label.into(),
            draft,
            rows: (6, 18),
            most: MOST_BYTES,
            guide: Vec::new(),
            suggest: Rc::new(|_, _| Vec::new()),
            wire: None,
            #[cfg(feature = "latex")]
            code: None,
        }
    }

    /// What is wrong with the text.
    fn wrong(&self) -> Option<&SourceMistake> {
        #[cfg(feature = "latex")]
        if let Some(code) = &self.code {
            return code.wrong.as_ref();
        }
        self.draft.mistake()
    }

    /// The line below the field: what is wrong, or that nothing is.
    fn state(&self, texts: &SourceMessages, kit: &Kit) -> El {
        #[cfg(feature = "latex")]
        if let Some(code) = &self.code {
            let words = self.mistake(texts).unwrap_or_else(|| code.fine.clone());
            return line(&self.key, words, code.wrong.is_some(), kit);
        }
        let drawn = self.wrong().is_some_and(|mistake| mistake.drawn);
        status(&self.key, self.mistake(texts), drawn, texts, kit)
    }

    /// The field, with the numbers of its lines if the host wants them.
    fn field(&self, link: Option<&Link<S>>, texts: &SourceMessages, kit: &Kit) -> El {
        #[cfg(feature = "latex")]
        if let Some(code) = &self.code {
            return self.numbered(code, link, texts, kit);
        }
        self.area(link, texts, kit)
    }

    /// How many lines the field shows, at least and at most. A longer text scrolls in it.
    pub fn rows(mut self, least: usize, most: usize) -> Self {
        self.rows = (least, most);
        self
    }

    /// The most bytes that can be typed; 500,000 if nothing is said.
    pub fn max_len(mut self, bytes: usize) -> Self {
        self.most = bytes;
        self
    }

    /// What can stand at the caret, from the text and the byte of the caret. The editor compares the
    /// options with the typed letters, so that all of them can be given.
    pub fn suggest(mut self, f: impl Fn(&str, usize) -> Vec<SourceOption> + 'static) -> Self {
        self.suggest = Rc::new(f);
        self
    }

    /// The lines of the help.
    pub fn guide(mut self, lines: Vec<SourceHint>) -> Self {
        self.guide = lines;
        self
    }

    /// Reports each change of the text; `draft` finds the [`SourceDraft`] in the host. Without it the
    /// text can only be read.
    pub fn on_change(
        mut self,
        draft: impl Fn(&mut S) -> Option<&mut SourceDraft> + 'static,
        handler: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> Self {
        self.wire = Some((Rc::new(draft), Rc::new(handler)));
        self
    }

    /// The key of the text field, for `Tx::focus`.
    pub fn field_key(&self) -> String {
        format!("{}/text", self.key)
    }

    /// The element, as wide as its parent. The list at the caret goes into `layer`, which the host
    /// draws last.
    pub fn build_in(mut self, kit: &Kit, layer: &mut Vec<El>) -> El {
        let field = self.field_key();
        let link = self.wire.take().map(|(draft, changed)| Link {
            draft,
            changed,
            suggest: Rc::clone(&self.suggest),
            field,
            #[cfg(feature = "latex")]
            lined: self.code.is_some(),
            #[cfg(not(feature = "latex"))]
            lined: false,
            letter: text_roles(kit).style(text_roles(kit).code).size * LETTER,
        });
        let texts = kit.ext::<SourceMessages>();
        if let (Some(link), Some(choice)) = (&link, self.draft.open_choice())
            && self.draft.edit.focused
        {
            self.list(link, choice, &texts, kit, layer);
        }
        let space = measures(kit).space;
        let mut out = col()
            .key(self.key.clone())
            .w_full()
            .gap(space.related)
            .child(self.head(link.as_ref(), &texts, kit))
            .child(self.field(link.as_ref(), &texts, kit));
        #[cfg(feature = "latex")]
        if self.code.is_some() {
            out = out.grow(1.0).min_h(0.0);
        }
        if let Some(link) = &link {
            out = out.child(self.next(link, &texts, kit));
        }
        out = out.child(if self.draft.is_refused() {
            line(&self.key, texts.refused.clone(), true, kit)
        } else if self.draft.is_slow() {
            line(&self.key, texts.shortened.clone(), false, kit)
        } else {
            self.state(&texts, kit)
        });
        if self.draft.help && !self.guide.is_empty() {
            let help = self.help(link.as_ref(), &texts, kit);
            // Beside a field that fills its place, the help has a part of it.
            #[cfg(feature = "latex")]
            let help = match &self.code {
                Some(_) => col()
                    .key(format!("{}/help-place", self.key))
                    .self_stretch()
                    .max_h(HEIGHT)
                    .shrink()
                    .scroll(rune::ScrollSpec::default())
                    .child(help),
                None => help,
            };
            out = out.child(help);
        }
        out
    }

    /// The name of the text and the buttons beside it.
    fn head(&self, link: Option<&Link<S>>, texts: &SourceMessages, kit: &Kit) -> El {
        let Some(link) = link else {
            return head(&self.key, &self.label, Vec::new(), texts, kit);
        };
        let tool = |id, sign, name: &String, press| Tool {
            id,
            sign,
            name: name.clone(),
            press,
            open: None,
        };
        let (back, forth) = self.draft.edit.history_len();
        let undo = (back > 0).then(|| link.act(SourceDraft::undo));
        let redo = (forth > 0).then(|| link.act(SourceDraft::redo));
        let changed = self.draft.is_changed();
        let reset = changed.then(|| {
            link.act(|draft| {
                draft.reset();
                true
            })
        });
        let (own, copied) = (Rc::clone(&link.draft), texts.copied.clone());
        let copy = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            if let Some(draft) = own(s) {
                tx.copy(draft.text().to_owned());
                tx.announce(copied.clone(), LiveRegion::Polite);
            }
        });
        let mut tools = vec![
            tool("undo", &signs::UNDO, &texts.undo, undo),
            tool("redo", &signs::REDO, &texts.redo, redo),
            tool("reset", &signs::RESET, &texts.reset, reset),
            tool("copy", kit.glyph.copy, &texts.copy, Some(copy)),
        ];
        if !self.guide.is_empty() {
            let own = Rc::clone(&link.draft);
            let turn = TxHandler::new(move |s: &mut S, _: &mut Tx| {
                if let Some(draft) = own(s) {
                    draft.help = !draft.help;
                }
            });
            tools.push(Tool {
                open: Some(self.draft.help),
                ..tool("help", &signs::HELP, &texts.help, Some(turn))
            });
        }
        head(&self.key, &self.label, tools, texts, kit)
    }

    fn area(&self, link: Option<&Link<S>>, texts: &SourceMessages, kit: &Kit) -> El {
        let roles = text_roles(kit);
        let mut own = kit.clone();
        own.metrics.text_area = Some(TextAreaMetrics {
            style: roles.style(roles.code),
            ..TextAreaMetrics::kit(kit)
        });
        let danger = kit.c.danger.fg;
        let marks = self.draft.marked(self.wrong()).map(|at| {
            Span::new(at.start, at.end)
                .color(danger)
                .bg(kit.alpha(danger, MARKED), 0.0)
                .underline(danger)
        });
        let open = self.draft.open_choice();
        let active = open.and_then(|choice| {
            let id = choice.active?;
            Some(format!("{}/choice-option-{id}", self.key))
        });
        let part = self.draft.is_slow().then(|| {
            let text = brief(self.draft.text().to_owned());
            TextEdit::new(text)
        });
        let marks = marks.filter(|_| part.is_none());
        let mut area = TextArea::new(part.as_ref().unwrap_or(&self.draft.edit))
            .label(self.label.clone())
            .width(None)
            .auto_grow(self.rows.0, self.rows.1)
            .scroll_bar(true)
            .return_inserts_newline(true)
            .indent_with_tab(false)
            .spellcheck(false)
            .smart_quotes(false)
            .smart_dashes(false)
            .text_replacement(false)
            .max_len(self.most)
            .active_descendant(active)
            .invalid(self.wrong().is_some())
            .spans(marks.into_iter().collect::<Vec<_>>());
        if let Some(mistake) = self.mistake(texts) {
            area = area.description(mistake);
        }
        let area = match link.filter(|_| !self.draft.is_slow()) {
            Some(link) => {
                let (edits, types, keys) = (link.clone(), link.clone(), link.clone());
                area.on_edit_opt(move |s: &mut S| (edits.draft)(s).map(|d| &mut d.edit))
                    .on_change(move |s: &mut S, tx: &mut Tx| types.typed(s, tx))
                    .on_key_preview(move |s: &mut S, event, tx| keys.key(s, event, tx))
            }
            None => area.read_only(true),
        };
        area.build(&own).self_stretch().key(self.field_key())
    }

    /// The mistake in words, with its place.
    fn mistake(&self, texts: &SourceMessages) -> Option<String> {
        let mistake = self.wrong()?;
        let words = brief(mistake.words.clone());
        Some(match self.draft.place(self.wrong()) {
            Some([line, column]) => fill(
                &texts.mistake,
                &[
                    ("line", &line.to_string()),
                    ("column", &column.to_string()),
                    ("words", &words),
                ],
            ),
            None => words,
        })
    }

    /// Buttons for what can stand at the caret, in a line that scrolls and keeps its height.
    fn next(&self, link: &Link<S>, texts: &SourceMessages, kit: &Kit) -> El {
        let layout = measures(kit);
        let mut options = self.draft.offered(&*self.suggest);
        options.truncate(MOST_NEXT);
        let quiet = |line: &str| {
            words(line.to_owned())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .single_line()
        };
        let height = layout.target.max(layout.size.row);
        let line = row()
            .key(format!("{}/next", self.key))
            .self_stretch()
            .min_w(0.0)
            .h(height + 2.0 * layout.ring())
            .items_center()
            .gap(layout.space.control);
        if options.is_empty() {
            return line.child(quiet(&texts.nothing));
        }
        let buttons = options.into_iter().enumerate().map(|(at, option)| {
            let (said, label) = (said(&option), name(&option.label).into_owned());
            let typed = option
                .typed(self.draft.text())
                .unwrap_or_default()
                .to_owned();
            let press = link.put(move |draft| draft.take(&option, &typed));
            Button::new(label)
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .on_press(press)
                .build(kit)
                .min_h(layout.target)
                .key(format!("{}/next/{at}", self.key))
                .label(said)
        });
        // A single button in what scrolls would be as wide as it.
        let buttons = row()
            .items_center()
            .gap(layout.space.related)
            .children(buttons.collect::<Vec<_>>());
        line.role("toolbar")
            .label(texts.next.clone())
            .focus_group()
            .scroll_x()
            .scroll_edge_fade(layout.space.group)
            // The focus rings need the room that the line takes beyond its column.
            .padding(layout.ring())
            .mx(-layout.ring())
            .child(row().child(buttons))
    }

    /// The lines of the help. A press puts what is written there at the caret.
    fn help(&self, link: Option<&Link<S>>, texts: &SourceMessages, kit: &Kit) -> El {
        let layout = measures(kit);
        let roles = text_roles(kit);
        let code = roles.style(roles.code);
        let lines = self.guide.iter().enumerate().map(|(at, hint)| {
            let line = col()
                .key(format!("{}/help/{at}", self.key))
                .self_stretch()
                .min_h(layout.target)
                .padding(layout.space.control)
                .radius(layout.shape.control)
                .child(
                    words(hint.write.clone())
                        .readable(kit)
                        .font(code)
                        .color(kit.c.text_strong)
                        .wrap(),
                )
                .child(
                    words(hint.means.clone())
                        .readable(kit)
                        .font(caption(kit))
                        .color(kit.c.text_muted)
                        .wrap(),
                );
            match (link, &hint.insert) {
                (Some(link), Some(insert)) => {
                    let insert = insert.clone();
                    line.role("button")
                        .label(format!("{}: {}", hint.write, hint.means))
                        .focusable(true)
                        .press_on_return()
                        .hover_fill(kit.c.layer_02)
                        .on_press(link.put(move |draft| draft.put(&insert)))
                }
                _ => line,
            }
        });
        let lines: Vec<El> = lines.collect();
        col()
            .key(format!("{}/help-lines", self.key))
            .role("group")
            .label(texts.help.clone())
            .self_stretch()
            .gap(layout.space.related)
            .padding(layout.space.related)
            .radius(layout.shape.control)
            .fill(kit.c.layer_01)
            .border(layout.shape.line, kit.c.border_muted)
            .children(lines)
            .child(
                words(texts.keys.clone())
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .wrap()
                    .padding(layout.space.control),
            )
    }

    /// Draws the open list at the caret into `layer`.
    fn list(
        &self,
        link: &Link<S>,
        choice: &Choice,
        texts: &SourceMessages,
        kit: &Kit,
        layer: &mut Vec<El>,
    ) {
        let layout = measures(kit);
        let height = layout.target.max(layout.size.row);
        let items = choice.options.iter().enumerate().map(|(at, option)| {
            let item = PopupItem::new(at.to_string(), name(&option.label));
            if option.detail.is_empty() {
                item.height(height)
            } else {
                item.description(name(&option.detail))
                    .height(height + layout.space.group)
            }
        });
        let (chooses, closes) = (link.clone(), link.clone());
        let mut list = PopupList::new(format!("{}/choice", self.key), link.field.clone())
            .items(items)
            .active(choice.active)
            .open(true)
            .width(WIDTH)
            .max_height(HEIGHT)
            .label(texts.options.clone())
            .non_blocking_dismiss(true)
            .on_choose(move |s: &mut S, id, tx: &mut Tx| {
                let Some(draft) = (chooses.draft)(s) else {
                    return;
                };
                let choice = draft.open_choice();
                let taken = choice.and_then(|c| c.option(id.parse().ok()?));
                if taken.is_some_and(|(option, typed)| draft.take(&option, &typed)) {
                    (chooses.changed)(s, tx);
                }
                chooses.focus(tx, false);
            })
            .on_close(move |s: &mut S| {
                if let Some(draft) = (closes.draft)(s) {
                    draft.choice = None;
                }
            });
        if let Some(spot) = choice.spot {
            list = list.anchored_rect(spot, Side::Bottom, Align::Start, layout.space.control);
        }
        list.build(kit, layer);
    }
}
