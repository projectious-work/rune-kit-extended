//! `TagInput`: a list of short texts that the user adds and removes (`advanced-inputs`).

use crate::view::tokens::Readable;
use std::fmt;
use std::rc::Rc;

use rune::{
    ClipboardContent, El, Key, KeyEvent, LiveRegion, TextEdit, Tx, TxHandler, col, row, text,
};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit, TextInput};

use super::field_frame::{Frame, frame_setters};
use crate::model::form::{TagRefusal, TagRules, add_tags, separates_tags};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::measures;

/// The most suggestions that show.
const SUGGESTIONS: usize = 8;

/// What the user is typing into one tag field. The host keeps it. Its debug output does not
/// contain the text.
#[derive(Clone, Default)]
pub struct TagDraft {
    edit: TextEdit,
    active: Option<usize>,
    hidden: bool,
    refused: Vec<(String, TagRefusal)>,
}

impl fmt::Debug for TagDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TagDraft").finish_non_exhaustive()
    }
}

impl TagDraft {
    /// The text that is not a tag yet.
    pub fn text(&self) -> &str {
        &self.edit.text
    }

    /// Empties the field, after the host replaced the tags.
    pub fn clear(&mut self) {
        *self = TagDraft::default();
    }

    /// The parts that the last action did not add.
    pub fn refused(&self) -> &[(String, TagRefusal)] {
        &self.refused
    }

    fn set_text(&mut self, text: impl Into<String>) {
        self.edit.replace_text(text.into());
        self.active = None;
        self.hidden = false;
    }
}

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TagEvent {
    /// The text that is not a tag yet changed; the host may give suggestions for it.
    Typed(String),
    /// New tags. The host appends them; the field no longer holds them.
    Added {
        /// The new tags, in order.
        tags: Vec<String>,
        /// The parts of the same action that were not added.
        refused: Vec<(String, TagRefusal)>,
    },
    /// Take this tag away.
    Removed {
        /// Its place.
        index: usize,
        /// Its text.
        tag: String,
    },
}

type Handler<S> = Rc<dyn Fn(&mut S, TagEvent, &mut Tx)>;

struct Link<S> {
    draft: fn(&mut S) -> &mut TagDraft,
    handler: Handler<S>,
    /// The tags and suggestions of the frame that is shown.
    tags: Rc<[String]>,
    offered: Rc<[String]>,
    rules: TagRules,
    messages: Rc<Messages>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            handler: Rc::clone(&self.handler),
            tags: Rc::clone(&self.tags),
            offered: Rc::clone(&self.offered),
            messages: Rc::clone(&self.messages),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    /// Adds what `input` says and leaves `rest` in the field. If nothing can be added, `keep`
    /// stays there for the user to correct.
    fn add(&self, s: &mut S, input: &str, rest: String, keep: Option<String>, tx: &mut Tx) {
        let addition = add_tags(&self.tags, input, &self.rules);
        let draft = (self.draft)(s);
        draft.refused.clone_from(&addition.refused);
        for (part, refusal) in &addition.refused {
            tx.announce(
                refusal_text(&self.messages, part, *refusal),
                LiveRegion::Polite,
            );
        }
        if addition.added.is_empty() {
            if let Some(keep) = keep {
                draft.set_text(keep);
            } else if addition.refused.is_empty() {
                draft.set_text(rest);
            }
            return;
        }
        draft.set_text(rest);
        let added = addition.added.join(", ");
        let said = fill(&self.messages.tag_added, &[("tags", &added)]);
        tx.announce(said, LiveRegion::Polite);
        let event = TagEvent::Added {
            tags: addition.added,
            refused: addition.refused,
        };
        (self.handler)(s, event, tx);
    }

    fn remove(&self, s: &mut S, index: usize, tx: &mut Tx) {
        let Some(tag) = self.tags.get(index).cloned() else {
            return;
        };
        (self.draft)(s).refused.clear();
        let said = fill(&self.messages.tag_removed, &[("tag", &tag)]);
        tx.announce(said, LiveRegion::Polite);
        (self.handler)(s, TagEvent::Removed { index, tag }, tx);
    }

    /// The text changed by typing. A comma ends a tag.
    fn changed(&self, s: &mut S, tx: &mut Tx) {
        let draft = (self.draft)(s);
        draft.active = None;
        draft.hidden = false;
        draft.refused.clear();
        let current = draft.edit.text.clone();
        let Some(at) = current.rfind(separates_tags) else {
            (self.handler)(s, TagEvent::Typed(current), tx);
            return;
        };
        let (done, rest) = current.split_at(at);
        let rest = rest.chars().skip(1).collect();
        // A refused single tag stays without its comma.
        let keep =
            (current.len() == at + 1 && !done.contains(separates_tags)).then(|| done.to_string());
        self.add(s, done, rest, keep, tx);
    }

    /// A paste with separators adds all its parts. A one-line field drops line breaks, so the
    /// parts are taken from the clipboard. `true` keeps the paste from the field.
    fn paste(&self, s: &mut S, content: &ClipboardContent, tx: &mut Tx) -> bool {
        let pasted = content.text();
        if !pasted.contains(separates_tags) {
            return false;
        }
        let edit = &(self.draft)(s).edit;
        let (from, to) = (edit.anchor.min(edit.focus), edit.anchor.max(edit.focus));
        let before = edit.text.get(..from).unwrap_or(&edit.text);
        let after = edit.text.get(to..).unwrap_or_default();
        let whole = format!("{before}{pasted}{after}");
        self.add(s, &whole, String::new(), None, tx);
        true
    }

    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let draft = (self.draft)(s);
        let shown = if draft.hidden { 0 } else { self.offered.len() };
        let active = draft.active.filter(|&a| a < shown);
        match event.key {
            Key::Enter => {
                let chosen = active.and_then(|a| self.offered.get(a));
                let input = chosen.cloned().unwrap_or_else(|| draft.edit.text.clone());
                let keep = draft.edit.text.clone();
                if !input.trim().is_empty() {
                    self.add(s, &input, String::new(), Some(keep), tx);
                }
            }
            Key::Backspace if draft.edit.text.is_empty() => {
                if let Some(last) = self.tags.len().checked_sub(1) {
                    self.remove(s, last, tx);
                }
            }
            Key::Down if shown > 0 => {
                draft.active = Some(active.map_or(0, |a| (a + 1).min(shown - 1)));
            }
            Key::Up if active.is_some() => {
                draft.active = active.and_then(|a| a.checked_sub(1));
            }
            Key::Escape if shown > 0 => draft.hidden = true,
            _ => return false,
        }
        true
    }
}

/// Connects the field to the host, whose type the input does not name.
trait Wire {
    fn input(&self, input: TextInput, parts: &Parts) -> TextInput;
    fn remove(&self, button: IconButton, parts: &Parts, index: usize) -> IconButton;
    fn suggestion(&self, line: El, parts: &Parts, at: usize) -> El;
}

/// What the handlers need of the frame.
struct Parts {
    tags: Rc<[String]>,
    offered: Rc<[String]>,
    rules: TagRules,
    messages: Rc<Messages>,
}

struct Host<S> {
    draft: fn(&mut S) -> &mut TagDraft,
    handler: Handler<S>,
}

impl<S: 'static> Host<S> {
    fn link(&self, parts: &Parts) -> Link<S> {
        Link {
            draft: self.draft,
            handler: Rc::clone(&self.handler),
            tags: Rc::clone(&parts.tags),
            offered: Rc::clone(&parts.offered),
            rules: parts.rules,
            messages: Rc::clone(&parts.messages),
        }
    }
}

impl<S: 'static> Wire for Host<S> {
    fn input(&self, input: TextInput, parts: &Parts) -> TextInput {
        let draft = self.draft;
        let (changes, keys, pastes) = (self.link(parts), self.link(parts), self.link(parts));
        input
            .on_edit(move |s: &mut S| &mut draft(s).edit)
            .on_change(move |s: &mut S, tx: &mut Tx| changes.changed(s, tx))
            .on_key_preview(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .on_input_paste(move |s: &mut S, content, tx| pastes.paste(s, content, tx))
    }

    fn remove(&self, button: IconButton, parts: &Parts, index: usize) -> IconButton {
        let link = self.link(parts);
        button.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            link.remove(s, index, tx);
        }))
    }

    fn suggestion(&self, line: El, parts: &Parts, at: usize) -> El {
        let link = self.link(parts);
        line.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            if let Some(tag) = link.offered.get(at) {
                link.add(s, tag, String::new(), None, tx);
            }
        }))
    }
}

/// A field for tags. Enter or a comma adds the typed one, a paste adds several, Backspace in the
/// empty field or the button of a tag removes it.
///
/// ```
/// # use rune_kit_extended::view::patterns::{TagDraft, TagEvent, TagInput};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     tags: Vec<String>,
///     draft: TagDraft,
/// }
/// let app = App { tags: vec!["urgent".into()], draft: TagDraft::default() };
/// let element = TagInput::new("labels", "Labels", &app.tags, &app.draft)
///     .on_event(
///         |app: &mut App| &mut app.draft,
///         |app, event, _| match event {
///             TagEvent::Added { tags, .. } => app.tags.extend(tags),
///             TagEvent::Removed { index, .. } => drop(app.tags.remove(index)),
///             TagEvent::Typed(_) => {}
///             _ => {}
///         },
///     )
///     .build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct TagInput<'a> {
    frame: Frame,
    tags: &'a [String],
    draft: &'a TagDraft,
    suggestions: &'a [String],
    rules: TagRules,
    wire: Option<Box<dyn Wire>>,
}

impl<'a> TagInput<'a> {
    /// A field with this label for the tags of the host.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        tags: &'a [String],
        draft: &'a TagDraft,
    ) -> TagInput<'a> {
        TagInput {
            frame: Frame::new(key, label),
            tags,
            draft,
            suggestions: &[],
            rules: TagRules::default(),
            wire: None,
        }
    }

    frame_setters!();

    /// The limits.
    pub fn rules(mut self, rules: TagRules) -> Self {
        self.rules = rules;
        self
    }

    /// Suggestions of the host for the typed text; those that are tags already do not show.
    pub fn suggestions(mut self, suggestions: &'a [String]) -> Self {
        self.suggestions = suggestions;
        self
    }

    /// Reports what the user does; `draft` finds the [`TagDraft`] in the host. Without it the
    /// field is disabled.
    pub fn on_event<S: 'static>(
        mut self,
        draft: fn(&mut S) -> &mut TagDraft,
        handler: impl Fn(&mut S, TagEvent, &mut Tx) + 'static,
    ) -> Self {
        self.wire = Some(Box::new(Host {
            draft,
            handler: Rc::new(handler),
        }));
        self
    }

    /// The element.
    pub fn build(mut self, kit: &Kit) -> El {
        let messages = Rc::new(kit.ext::<Messages>().into_owned());
        let wire = self.wire.take().filter(|_| !self.frame.disabled);
        let parts = Parts {
            tags: self.tags.into(),
            offered: self.offered(),
            rules: self.rules,
            messages: Rc::clone(&messages),
        };
        let own = self.draft.refused.iter();
        let own: Vec<_> = own
            .map(|(part, refusal)| refusal_text(&messages, part, *refusal))
            .collect();
        let own = (!own.is_empty()).then(|| own.join("\n"));
        let control = self.control(kit, &parts, wire.as_deref(), own.is_some());
        self.frame.wrap(kit, &messages, own, control)
    }

    /// The first suggestions that are no tags yet.
    fn offered(&self) -> Rc<[String]> {
        let draft = self.draft;
        let open = draft.edit.focused && !draft.hidden && !self.frame.disabled;
        let taken = |s: &String| {
            let lower = s.to_lowercase();
            self.tags.iter().any(|t| t.to_lowercase() == lower)
        };
        let offered = self.suggestions.iter().filter(|s| open && !taken(s));
        offered.take(SUGGESTIONS).cloned().collect()
    }

    /// The tags, the field and the suggestions.
    fn control(&self, kit: &Kit, parts: &Parts, wire: Option<&dyn Wire>, refused: bool) -> El {
        let space = measures(kit).space;
        let key = &self.frame.key;
        let mut out = col().w_full().gap(space.control).items_start();
        if !self.tags.is_empty() {
            let chips = self.tags.iter().enumerate();
            out = out.child(
                row()
                    .key(format!("{key}/tags"))
                    .role("list")
                    .label(self.frame.label.clone())
                    .w_full()
                    .flex_wrap()
                    .gap(space.control)
                    .children(chips.map(|(i, tag)| self.chip(kit, parts, wire, i, tag))),
            );
        }
        let chosen = self.draft.active.filter(|&a| a < parts.offered.len());
        let input = TextInput::new(&self.draft.edit)
            .label(self.frame.shown_label(&parts.messages))
            .width(None)
            .invalid(refused || self.frame.error.is_some())
            .required(self.frame.required)
            .active_descendant(chosen.map(|a| format!("{key}/suggestion/{a}")));
        let input = match wire {
            Some(wire) => wire.input(input, parts),
            None => input.disabled(true),
        };
        out = out.child(input.build(kit).key(format!("{key}/input")));
        if parts.offered.is_empty() {
            return out;
        }
        out.child(self.list(kit, parts, wire, chosen))
    }

    fn chip(
        &self,
        kit: &Kit,
        parts: &Parts,
        wire: Option<&dyn Wire>,
        index: usize,
        tag: &str,
    ) -> El {
        let layout = measures(kit);
        let name = fill(&parts.messages.tag_remove, &[("tag", tag)]);
        let button = IconButton::new(kit.glyph.close)
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .help(name)
            .press_on_return(true);
        let button = match wire {
            Some(wire) => wire.remove(button, parts, index),
            None => button.disabled(true),
        };
        let key = &self.frame.key;
        row()
            .key(format!("{key}/tag/{index}"))
            .role("listitem")
            .label(tag.to_string())
            .items_center()
            .gap(layout.space.hairline)
            .px(layout.space.related)
            .py(layout.space.hairline)
            .radius(layout.shape.control)
            .border(layout.shape.line, kit.c.border_base)
            .child(
                text(tag.to_string())
                    .readable(kit)
                    .font(kit.ty.body)
                    .color(kit.c.text_base),
            )
            .child(button.build(kit).key(format!("{key}/remove/{index}")))
    }

    fn list(&self, kit: &Kit, parts: &Parts, wire: Option<&dyn Wire>, chosen: Option<usize>) -> El {
        let layout = measures(kit);
        let key = &self.frame.key;
        let lines = parts.offered.iter().enumerate().map(|(at, tag)| {
            let mut line = row()
                .key(format!("{key}/suggestion/{at}"))
                .role("option")
                .label(tag.clone())
                .checked(chosen == Some(at))
                .w_full()
                .min_h(layout.size.row)
                .items_center()
                .px(layout.space.related)
                .radius(layout.shape.control)
                .focusable(false)
                .preserve_focus_on_press(true)
                .child(
                    text(tag.clone())
                        .readable(kit)
                        .font(kit.ty.body)
                        .color(kit.c.text_base),
                );
            if chosen == Some(at) {
                line = line
                    .fill(kit.c.hover)
                    .border(layout.shape.line, kit.c.icon_accent);
            }
            match wire {
                Some(wire) => wire.suggestion(line, parts, at),
                None => line,
            }
        });
        col()
            .key(format!("{key}/suggestions"))
            .role("listbox")
            .label(parts.messages.tag_suggestions.clone())
            .w_full()
            .padding(layout.space.hairline)
            .radius(layout.shape.panel)
            .border(layout.shape.line, kit.c.border_base)
            .children(lines)
    }
}

fn refusal_text(messages: &Messages, part: &str, refusal: TagRefusal) -> String {
    let with_max =
        |template: &str, max: usize| fill(template, &[("tag", part), ("max", &max.to_string())]);
    match refusal {
        TagRefusal::Duplicate => fill(&messages.tag_duplicate, &[("tag", part)]),
        TagRefusal::TooLong(max) => with_max(&messages.tag_too_long, max),
        TagRefusal::TooMany(max) => with_max(&messages.tag_too_many, max),
        TagRefusal::TextTooLong => messages.tag_text_too_long.clone(),
    }
}

/// The story: tags, and a part that was refused.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_tags(kit: &Kit) -> El {
    let tags: Vec<String> = ["urgent", "invoice"].map(String::from).into();
    let draft = TagDraft {
        refused: vec![("urgent".into(), TagRefusal::Duplicate)],
        ..TagDraft::default()
    };
    TagInput::new("tags", "Labels", &tags, &draft)
        .hint("Enter or a comma adds one.")
        .on_event(|s: &mut TagDraft| s, |_, _, _| {})
        .build(kit)
        .inert()
}
