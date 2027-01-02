//! `PropertyInspector`: the settings of a [`PropertySheet`] in groups that fold
//! (`property-inspector`).

use crate::view::tokens::Readable;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::rc::Rc;

use rune::{El, GrowthSpec, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, Checkbox, ControlSize, FieldMetrics, Kit, RadioGroup, RadioItem,
    TextInput, glyphs,
};

use super::StatePanel;
use super::form::describe;
use super::people::{self, with_presence};
use crate::model::base::{Id, Presence, Spot};
use crate::model::form::{
    FieldError, FieldKind, FieldValue, Problem, PropertyChange, PropertySheet, Reading, Setting,
    SheetStamp,
};
#[cfg(feature = "stories")]
use crate::model::form::{PropertyGroup, PropertyObject, Rule};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{Measures, PatternTokens, caption, measures};

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PropertyInspectorEvent {
    /// Edited or reset settings. The host applies it with [`PropertySheet::apply`] or not at all,
    /// and keeps it to undo it with [`PropertyChange::inverse`].
    Changed(PropertyChange),
    /// Folded or unfolded a group.
    Folded {
        /// The group.
        group: Id,
        /// Whether it is folded now.
        folded: bool,
    },
    /// Searched for this text.
    Searched(String),
}

/// Text that the user is typing into one field.
struct Draft {
    edit: TextEdit,
    /// The text of the host when typing began, or what was proposed since.
    base: String,
    /// The selection that the text was typed for.
    selection: SheetStamp,
    error: Option<FieldError>,
    /// For the error of a choice: the value of the host that it was made at, with which it ends.
    of: Option<SheetStamp>,
    /// The objects had different texts, which the field shows as empty, and the user typed. Then
    /// also an empty text is typed text.
    mixed: bool,
    edited: bool,
}

impl Draft {
    fn new(current: String, selection: SheetStamp) -> Draft {
        Draft {
            edit: TextEdit::new(current.clone()),
            base: current,
            selection,
            error: None,
            of: None,
            mixed: false,
            edited: false,
        }
    }

    fn typed(&self) -> bool {
        self.edit.text != self.base || (self.mixed && self.edited)
    }

    /// Whether this text, not the host's, is what the field shows.
    fn holds(&self, current: &str, selection: &SheetStamp) -> bool {
        self.selection == *selection && (self.typed() || self.base == current)
    }

    /// Takes over a new value of the host unless the user has typed.
    fn follow(&mut self, current: String, mixed: bool, selection: SheetStamp) {
        if self.selection != selection {
            *self = Draft::new(current, selection);
            self.mixed = mixed;
        } else if !self.typed() {
            self.mixed = mixed;
            if self.base != current {
                self.edit.replace_text(current.clone());
                self.base = current;
            }
        }
    }
}

/// The rows of the last build, and what they were built from.
struct Cache {
    instance: SheetStamp,
    version: u64,
    rows: Rc<Vec<usize>>,
}

/// What the inspector remembers between frames: folded groups, the search and typed text. The
/// host keeps it. Its debug output leaves typed text out.
pub struct PropertyInspectorState {
    key: String,
    folded: BTreeSet<Id>,
    search: TextEdit,
    drafts: BTreeMap<Id, Draft>,
    /// Counts the changes of folding and search.
    version: u64,
    cache: RefCell<Option<Cache>>,
    presence: Presence,
}

with_presence!(PropertyInspectorState);

impl fmt::Debug for PropertyInspectorState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PropertyInspectorState")
            .field("key", &self.key)
            .field("folded", &self.folded)
            .field("query", &self.search.text)
            .field("typing", &self.drafts.keys())
            .finish_non_exhaustive()
    }
}

impl PropertyInspectorState {
    /// A state with every group open. `key` starts the keys of the inspector's elements.
    pub fn new(key: impl Into<String>) -> PropertyInspectorState {
        PropertyInspectorState {
            key: key.into(),
            folded: BTreeSet::new(),
            search: TextEdit::new(""),
            drafts: BTreeMap::new(),
            version: 0,
            cache: RefCell::new(None),
            presence: Presence::default(),
        }
    }

    /// Where the user is, for the others: the setting that they type in.
    pub fn spot(&self) -> Option<Spot> {
        let draft = self.drafts.iter().find(|(_, draft)| draft.edit.focused);
        draft.map(|(id, _)| Spot::at(id.clone()).writing(true))
    }

    /// The searched text.
    pub fn query(&self) -> &str {
        &self.search.text
    }

    /// Searches for `query`.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.search = TextEdit::new(query.into());
        self.version += 1;
    }

    /// Whether a group is folded.
    pub fn is_folded(&self, group: &str) -> bool {
        self.folded.contains(&Id::new(group))
    }

    /// Folds or unfolds a group.
    pub fn set_folded(&mut self, group: &str, folded: bool) {
        if folded {
            self.folded.insert(Id::new(group));
        } else {
            self.folded.remove(&Id::new(group));
        }
        self.version += 1;
    }

    /// The rows of the sheet to show, computed once for each change of folding or search.
    fn rows(&self, sheet: &PropertySheet) -> Rc<Vec<usize>> {
        let (instance, version) = (sheet.instance(), self.version);
        let mut cache = self.cache.borrow_mut();
        if let Some(cache) = cache.as_ref()
            && (&cache.instance, cache.version) == (&instance, version)
        {
            return Rc::clone(&cache.rows);
        }
        let rows = Rc::new(sheet.rows(&self.folded, self.query()));
        *cache = Some(Cache {
            instance,
            version,
            rows: Rc::clone(&rows),
        });
        rows
    }
}

/// The text that the host's value gives a text field; empty when mixed or unreadable.
fn shown_text(sheet: &PropertySheet, setting: &str) -> String {
    match sheet.value(setting) {
        Some(Reading::Same(FieldValue::Text(text))) => text.clone(),
        _ => String::new(),
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, PropertyInspectorEvent, &mut Tx)>;

/// The functions through which the handlers reach the host.
struct Link<S> {
    state: fn(&S) -> &PropertyInspectorState,
    state_mut: fn(&mut S) -> &mut PropertyInspectorState,
    sheet: fn(&S) -> &PropertySheet,
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            emit: self.emit.clone(),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    fn report(&self, s: &mut S, event: PropertyInspectorEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    fn choose(&self, s: &mut S, setting: &Id, value: FieldValue, tx: &mut Tx) {
        // A choice that fails a rule is not proposed; the host's value stays shown.
        match (self.sheet)(s).propose_edit(setting.as_str(), value) {
            Ok(proposal) => {
                (self.state_mut)(s).drafts.remove(setting);
                if let Some(change) = proposal {
                    self.report(s, PropertyInspectorEvent::Changed(change), tx);
                }
            }
            Err(error) => {
                let selection = (self.sheet)(s).selection();
                let mut draft = Draft::new(String::new(), selection);
                draft.error = Some(error);
                draft.of = Some((self.sheet)(s).value_stamp(setting.as_str()));
                (self.state_mut)(s).drafts.insert(setting.clone(), draft);
            }
        }
    }

    /// Proposes the typed text of a field, once the user is done with it.
    fn commit(&self, s: &mut S, setting: &Id, tx: &mut Tx) {
        let selection = (self.sheet)(s).selection();
        let Some(draft) = (self.state)(s).drafts.get(setting) else {
            return;
        };
        if draft.selection != selection {
            (self.state_mut)(s).drafts.remove(setting);
            return;
        }
        if !draft.typed() {
            return;
        }
        let typed = draft.edit.text.clone();
        let value = FieldValue::Text(typed.clone());
        let proposal = (self.sheet)(s).propose_edit(setting.as_str(), value);
        let drafts = &mut (self.state_mut)(s).drafts;
        match proposal {
            Ok(Some(change)) => {
                if let Some(draft) = drafts.get_mut(setting) {
                    draft.base = typed;
                    draft.error = None;
                    draft.mixed = false;
                }
                self.report(s, PropertyInspectorEvent::Changed(change), tx);
            }
            Ok(None) => {
                drafts.remove(setting);
            }
            Err(error) => {
                if let Some(draft) = drafts.get_mut(setting) {
                    draft.error = Some(error);
                }
            }
        }
    }

    /// Resets a setting or group and keeps the focus near the button that goes away.
    fn reset(&self, s: &mut S, id: &Id, focus: &str, tx: &mut Tx) {
        let Some(change) = (self.sheet)(s).propose_reset(id.as_str()) else {
            return;
        };
        let drafts = &mut (self.state_mut)(s).drafts;
        drafts.remove(id);
        for value in &change.changes {
            drafts.remove(&value.setting);
        }
        tx.focus(focus.to_string(), true);
        self.report(s, PropertyInspectorEvent::Changed(change), tx);
    }

    fn fold(&self, s: &mut S, group: &Id, folded: bool, tx: &mut Tx) {
        if (self.state)(s).folded.contains(group) == folded {
            return;
        }
        (self.state_mut)(s).set_folded(group.as_str(), folded);
        let group = group.clone();
        self.report(s, PropertyInspectorEvent::Folded { group, folded }, tx);
    }

    fn searched(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        state.version += 1;
        let query = state.query().to_string();
        let list = format!("{}/list", state.key);
        tx.scroll_to_instant(list, 0.0, 0.0);
        self.report(s, PropertyInspectorEvent::Searched(query), tx);
    }

    /// The keys of a text field; `true` keeps the key from the text.
    fn escape(&self, s: &mut S, setting: &Id, event: &KeyEvent) -> bool {
        // Escape without typed text goes to what is around, such as a dialog.
        let typed = |d: &Draft| d.typed() || d.error.is_some();
        if event.key != Key::Escape || !(self.state)(s).drafts.get(setting).is_some_and(typed) {
            return false;
        }
        (self.state_mut)(s).drafts.remove(setting);
        true
    }

    fn text_field(&self, input: TextInput, setting: &Id) -> TextInput {
        let (edits, changes, submits, leaves, keys) = (
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
        );
        let (of_edit, of_change, of_submit, of_leave, of_key) = (
            setting.clone(),
            setting.clone(),
            setting.clone(),
            setting.clone(),
            setting.clone(),
        );
        input
            .on_edit(move |s: &mut S| {
                let sheet = (edits.sheet)(s);
                let current = shown_text(sheet, of_edit.as_str());
                let mixed = sheet.value(of_edit.as_str()) == Some(&Reading::Mixed);
                let selection = sheet.selection();
                let drafts = &mut (edits.state_mut)(s).drafts;
                let draft = drafts
                    .entry(of_edit.clone())
                    .or_insert_with(|| Draft::new(current.clone(), selection.clone()));
                draft.follow(current, mixed, selection);
                &mut draft.edit
            })
            .on_change(move |s: &mut S, _: &mut Tx| {
                if let Some(draft) = (changes.state_mut)(s).drafts.get_mut(&of_change) {
                    draft.error = None;
                    draft.edited = true;
                }
            })
            .on_submit(move |s: &mut S, tx: &mut Tx| submits.commit(s, &of_submit, tx))
            .on_focus_change(move |s: &mut S, focused, tx| {
                if !focused {
                    leaves.commit(s, &of_leave, tx);
                }
            })
            .on_key_preview(move |s: &mut S, event, _| keys.escape(s, &of_key, event))
    }
}

/// Whether the setting is typed. A date is typed as `YYYY-MM-DD` here, and a list shows as radio
/// buttons: the inspector keeps the controls of its own specification.
fn is_text(kind: &FieldKind) -> bool {
    !matches!(
        kind,
        FieldKind::Flag | FieldKind::Choice(_) | FieldKind::List(_)
    )
}

/// The height of a text field of the kit.
fn field_height(kit: &Kit) -> f32 {
    let metrics = kit.metrics.field;
    metrics.unwrap_or_else(|| FieldMetrics::kit(kit)).height
}

/// What one build draws from.
struct Draw<'a, S> {
    sheet: &'a PropertySheet,
    state: &'a PropertyInspectorState,
    kit: &'a Kit,
    messages: &'a Messages,
    /// Where the handlers go; none for a story.
    link: Option<&'a Link<S>>,
    /// Whether the user can change values.
    enabled: bool,
}

/// What the control of one setting shows.
struct Shown<'a> {
    setting: &'a Setting,
    key: String,
    value: Option<&'a FieldValue>,
    mixed: bool,
    read_only: bool,
    error: Option<String>,
    description: String,
}

impl<S: 'static> Draw<'_, S> {
    fn line(&self, node: usize) -> El {
        match self.sheet.setting_at(node) {
            Some(setting) => self.setting(node, setting),
            None => self.group(node),
        }
    }

    fn row(&self, id: &Id, depth: usize, layout: &Measures) -> El {
        let half = layout.space.related / 2.0;
        row()
            .key(format!("{}/row/{}", self.state.key, id.key_part()))
            .w_full()
            .gap(layout.space.related)
            .py(half)
            // The list clips; the focus ring of a control at its edge needs this room.
            .pl(layout.ring() + depth as f32 * layout.space.group)
            .pr(layout.ring())
    }

    fn reset_button(&self, id: &Id, label: &str, focus: String) -> El {
        let name = fill(&self.messages.property_reset_of, &[("label", label)]);
        let mut button = Button::new(self.messages.property_reset.clone())
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .press_on_return(true);
        if let Some(link) = self.link {
            let (link, id) = (link.clone(), id.clone());
            button = button.on_press(rune::TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                link.reset(s, &id, &focus, tx);
            }));
        }
        button
            .build(self.kit)
            .key(format!("{}/reset/{}", self.state.key, id.key_part()))
            .label(name)
    }

    fn group(&self, node: usize) -> El {
        let layout = measures(self.kit);
        let entry = &self.sheet.nodes()[node];
        let id = entry.id();
        let label = self.sheet.label(id.as_str()).unwrap_or_default();
        let key = format!("{}/group/{}", self.state.key, id.key_part());
        let searching = !self.state.query().trim().is_empty();
        let heading = if searching {
            // A search shows its matches, so the group cannot fold.
            text(label.to_string())
                .readable(self.kit)
                .key(key.clone())
                .role("heading")
                .font(self.kit.ty.ui_medium)
                .color(self.kit.ext::<PatternTokens>().section_label)
        } else {
            self.fold_button(id, label, key.clone())
        };
        let mut line = self.row(id, entry.depth(), &layout).items_center();
        line = line.child(heading).child(el().grow(1.0));
        let count = self.sheet.changed_count(id.as_str());
        if count > 0 {
            let count = count.to_string();
            let note = fill(&self.messages.property_changed_count, &[("count", &count)]);
            line =
                line.child(self.note(note, format!("{}/count/{}", self.state.key, id.key_part())));
            if self.enabled && self.sheet.resettable(id.as_str()) {
                line = line.child(self.reset_button(id, label, key));
            }
        }
        line
    }

    fn fold_button(&self, id: &Id, label: &str, key: String) -> El {
        let open = !self.state.folded.contains(id);
        let chevron = if open {
            &glyphs::CHEVRON_DOWN
        } else {
            &glyphs::CHEVRON_RIGHT
        };
        let mut button = Button::new(label.to_string())
            .variant(ButtonVariant::Ghost)
            .icon(chevron)
            .press_on_return(true);
        if let Some(link) = self.link {
            let (link, id) = (link.clone(), id.clone());
            button = button.on_press(rune::TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                link.fold(s, &id, open, tx);
            }));
        }
        // Said on the element: `Button::expanded` would also fill every open group like a menu.
        let mut button = button.build(self.kit).key(key).expanded(open);
        if let Some(link) = self.link {
            let (link, id) = (link.clone(), id.clone());
            button = button.on_key(move |s: &mut S, event, tx| {
                let folded = match event.key {
                    Key::Left => true,
                    Key::Right => false,
                    _ => return false,
                };
                link.fold(s, &id, folded, tx);
                true
            });
        }
        button
    }

    fn note(&self, note: String, key: String) -> El {
        text(note)
            .key(key)
            .font(caption(self.kit))
            .color(self.kit.c.text_muted)
            .selectable(true)
            .selection_color(self.kit.selection())
    }

    fn shown<'b>(&'b self, setting: &'b Setting) -> Shown<'b> {
        let id = &setting.spec().id;
        let reading = self.sheet.value(id.as_str());
        let mixed = reading == Some(&Reading::Mixed);
        let draft = self.state.drafts.get(id);
        let draft = draft.filter(|d| d.selection == self.sheet.selection());
        let label_of = |other: &Id| self.sheet.label(other.as_str()).map(str::to_string);
        let typed = draft
            .filter(|d| {
                let stamp = || self.sheet.value_stamp(id.as_str());
                d.of.as_ref().is_none_or(|of| *of == stamp())
            })
            .and_then(|d| d.error.as_ref());
        let error = match (typed, self.sheet.problem(id.as_str())) {
            (Some(error), _) | (None, Some(Problem::Invalid(error))) => {
                Some(describe(self.kit, self.messages, error, label_of))
            }
            (None, Some(Problem::Unreadable)) => Some(self.messages.property_invalid.clone()),
            (None, None) => None,
        };
        let read_only = setting.is_read_only() || !self.enabled;
        let states = [
            self.sheet
                .changed(id.as_str())
                .then_some(&self.messages.property_changed),
            mixed.then_some(&self.messages.property_mixed),
            setting
                .is_read_only()
                .then_some(&self.messages.property_read_only),
            setting.spec().help.as_ref(),
            error.as_ref(),
        ];
        let description: Vec<&str> = states.into_iter().flatten().map(String::as_str).collect();
        Shown {
            setting,
            key: format!("{}/input/{}", self.state.key, id.key_part()),
            value: match reading {
                Some(Reading::Same(value)) => Some(value),
                _ => None,
            },
            mixed,
            read_only,
            description: description.join(". "),
            error,
        }
    }

    fn setting(&self, node: usize, setting: &Setting) -> El {
        let layout = measures(self.kit);
        let shown = self.shown(setting);
        let depth = self.sheet.nodes()[node].depth();
        let id = &setting.spec().id;
        let head = self.head(&shown, depth, &layout);
        let mut body = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .items_start()
            .gap(layout.space.control)
            .child(self.control(&shown));
        let note = |part: &str| format!("{}/{part}/{}", self.state.key, id.key_part());
        let text_kind = is_text(&setting.spec().kind);
        // A text field says it in its placeholder.
        if shown.mixed && !text_kind {
            body = body.child(self.note(self.messages.property_mixed.clone(), note("mixed")));
        }
        if setting.is_read_only() {
            let read_only = self.messages.property_read_only.clone();
            body = body.child(self.note(read_only, note("read-only")));
        }
        if let Some(help) = &setting.spec().help {
            body = body.child(self.note(help.clone(), note("help")).wrap().w_full());
        }
        if let Some(error) = shown.error {
            let line = text(error)
                .key(note("error"))
                .role("status")
                .font(caption(self.kit))
                .color(self.kit.c.danger.fg)
                .selectable(true)
                .selection_color(self.kit.selection())
                .wrap()
                .w_full();
            body = body.child(line);
        }
        let row = self.row(id, depth, &layout).items_start();
        let row = match people::inline(self.kit, self.state.presence.at(id)) {
            Some((_, edge)) => row
                .radius(layout.shape.control)
                .border(layout.shape.line_strong, edge),
            None => row,
        };
        row.child(head).child(body)
    }

    /// The label column: the mark of a changed value, the label and the reset button.
    fn head(&self, shown: &Shown<'_>, depth: usize, layout: &Measures) -> El {
        let id = &shown.setting.spec().id;
        let label = &shown.setting.spec().label;
        let changed = self.sheet.changed(id.as_str());
        let width = self.kit.ext::<PatternTokens>().label_width;
        // The controls of all depths start at one place.
        let width = (width - depth as f32 * layout.space.group).max(width / 2.0);
        let mut mark = el().size(layout.space.related, layout.space.related);
        if changed {
            mark = mark
                .key(format!("{}/mark/{}", self.state.key, id.key_part()))
                .radius(layout.shape.full)
                .fill(self.kit.c.icon_accent);
        }
        let font = if changed {
            self.kit.ty.ui_medium
        } else {
            self.kit.ty.ui
        };
        let name = text(label.clone())
            .readable(self.kit)
            .font(font)
            .color(self.kit.c.text_base)
            .wrap()
            .shrink()
            .min_w(0.0);
        let name = row()
            .items_center()
            .gap(layout.space.related)
            .max_w(width)
            .key(format!("{}/label/{}", self.state.key, id.key_part()))
            .child(mark.a11y_hidden())
            .child(name);
        let who = || self.state.presence.at(id);
        let others = people::inline(self.kit, who()).map(|(signs, _)| {
            let said = people::said(self.kit, who()).unwrap_or_default();
            row().role("img").label(said).child(signs)
        });
        // A longer word for the button goes below the label.
        let mut head = row()
            .w(width)
            .min_h(field_height(self.kit).max(layout.target))
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(layout.space.related)
            .child(name)
            .children(others);
        let resettable = changed && !shown.read_only;
        if resettable {
            head = head.child(self.reset_button(id, label, self.focus_after_reset(shown)));
        }
        head
    }

    fn focus_after_reset(&self, shown: &Shown<'_>) -> String {
        match (&shown.setting.spec().kind, shown.setting.default_value()) {
            (FieldKind::Choice(_) | FieldKind::List(_), FieldValue::Choice(Some(option))) => {
                format!("{}/{}", shown.key, option.key_part())
            }
            (FieldKind::Choice(options) | FieldKind::List(options), _) => {
                options.first().map_or_else(
                    || shown.key.clone(),
                    |o| format!("{}/{}", shown.key, o.id.key_part()),
                )
            }
            _ => shown.key.clone(),
        }
    }

    fn control(&self, shown: &Shown<'_>) -> El {
        let control = match &shown.setting.spec().kind {
            FieldKind::Text
            | FieldKind::Secret
            | FieldKind::Lines
            | FieldKind::Date
            | FieldKind::Number => self.input(shown),
            FieldKind::Flag => self.checkbox(shown),
            FieldKind::Choice(_) | FieldKind::List(_) => self.radios(shown),
        };
        control.key(shown.key.clone())
    }

    fn input(&self, shown: &Shown<'_>) -> El {
        let spec = shown.setting.spec();
        let current = shown_text(self.sheet, spec.id.as_str());
        let selection = self.sheet.selection();
        let draft = self.state.drafts.get(&spec.id);
        let of_host;
        let edit = if let Some(draft) = draft.filter(|d| d.holds(&current, &selection)) {
            &draft.edit
        } else {
            of_host = TextEdit::new(current);
            &of_host
        };
        let mut input = TextInput::new(edit)
            .label(spec.label.clone())
            .description(shown.description.clone())
            .width(None)
            .invalid(shown.error.is_some())
            .required(spec.is_required())
            .read_only(shown.read_only);
        if shown.mixed {
            input = input.placeholder(self.messages.property_mixed.clone());
        }
        if spec.kind == FieldKind::Secret {
            input = input.secure();
        }
        // A read-only field is wired too: without an accessor Rune gives it no focus.
        match self.link {
            Some(link) => link.text_field(input, &spec.id).build(self.kit),
            None => input.build(self.kit),
        }
    }

    fn checkbox(&self, shown: &Shown<'_>) -> El {
        let spec = shown.setting.spec();
        let set = shown.value == Some(&FieldValue::Flag(true));
        let unknown = shown.mixed || !matches!(shown.value, Some(FieldValue::Flag(_)));
        let mut boxed = Checkbox::new(set)
            .label(spec.label.clone())
            .hide_label()
            .description(shown.description.clone())
            .hide_description()
            .indeterminate(unknown && self.sheet.value(spec.id.as_str()).is_some())
            .aria_disabled(shown.read_only);
        if let Some(link) = self.link.filter(|_| !shown.read_only) {
            let (link, id) = (link.clone(), spec.id.clone());
            boxed = boxed.on_toggle_tx(move |s: &mut S, tx| {
                link.choose(s, &id, FieldValue::Flag(!set), tx);
            });
        }
        // As high as a text field, so that it stands on the line of its label.
        row()
            .min_h(field_height(self.kit))
            .items_center()
            .child(boxed.build(self.kit).key("check"))
    }

    fn radios(&self, shown: &Shown<'_>) -> El {
        let spec = shown.setting.spec();
        let (FieldKind::Choice(options) | FieldKind::List(options)) = &spec.kind else {
            return col();
        };
        let mut group = RadioGroup::new()
            .label(spec.label.clone())
            .hide_label()
            .description(shown.description.clone())
            .hide_description()
            .aria_disabled(shown.read_only)
            .gap(measures(self.kit).space.control)
            .invalid(shown.error.is_some());
        for option in options {
            let chosen = shown.value == Some(&FieldValue::Choice(Some(option.id.clone())));
            let mut item = RadioItem::new(option.label.clone(), chosen)
                .key(format!("{}/{}", shown.key, option.id.key_part()))
                .aria_disabled(shown.read_only);
            if let Some(link) = self.link.filter(|_| !shown.read_only) {
                let (link, id, option) = (link.clone(), spec.id.clone(), option.id.clone());
                item = item.on_select_tx(move |s: &mut S, tx| {
                    let value = FieldValue::Choice(Some(option.clone()));
                    link.choose(s, &id, value, tx);
                });
            }
            group = group.item(item);
        }
        group.build(self.kit)
    }
}

/// The settings of the host's [`PropertySheet`] with a search field above them. The host owns the
/// sheet and the state, and applies or ignores each [`PropertyInspectorEvent`].
///
/// The inspector takes the height that its container gives it and builds only the rows in view.
///
/// ```
/// # use rune_kit_extended::model::form::PropertySheet;
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::patterns::{
/// #     PropertyInspector, PropertyInspectorEvent, PropertyInspectorState,
/// # };
/// struct App {
///     sheet: PropertySheet,
///     inspector: PropertyInspectorState,
/// }
/// let app = App {
///     sheet: PropertySheet::new(Vec::new())?,
///     inspector: PropertyInspectorState::new("properties"),
/// };
/// let element = PropertyInspector::new(
///     |app: &App| &app.inspector,
///     |app: &mut App| &mut app.inspector,
///     |app: &App| &app.sheet,
/// )
/// .on_event(|app, event, _| {
///     if let PropertyInspectorEvent::Changed(change) = event {
///         app.sheet.apply(&change);
///     }
/// })
/// .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct PropertyInspector<S> {
    link: Link<S>,
}

impl<S: 'static> PropertyInspector<S> {
    /// An inspector of the host's sheet with the state that the host keeps.
    pub fn new(
        state: fn(&S) -> &PropertyInspectorState,
        state_mut: fn(&mut S) -> &mut PropertyInspectorState,
        sheet: fn(&S) -> &PropertySheet,
    ) -> PropertyInspector<S> {
        PropertyInspector {
            link: Link {
                state,
                state_mut,
                sheet,
                emit: None,
            },
        }
    }

    /// Reports what the user did, once for each completed action. Without it every setting is
    /// read-only.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, PropertyInspectorEvent, &mut Tx) + 'static,
    ) -> PropertyInspector<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.state)(s);
        let sheet = (self.link.sheet)(s);
        let messages = kit.ext::<Messages>();
        let key = &state.key;
        if sheet.objects().is_empty() {
            let panel = StatePanel::empty(format!("{key}/empty"));
            let panel = panel.detail(messages.property_no_selection.clone());
            return root(kit, key, &messages, [panel.build(kit)]);
        }
        let search = self.search(kit, state, &messages);
        let rows = state.rows(sheet);
        let body = if rows.is_empty() {
            StatePanel::no_results(format!("{key}/no-results")).build(kit)
        } else {
            self.list(kit, sheet, state, &messages, rows)
        };
        root(kit, key, &messages, [search, body])
    }

    fn search(&self, kit: &Kit, state: &PropertyInspectorState, messages: &Messages) -> El {
        let (changes, keys, state_mut) =
            (self.link.clone(), self.link.clone(), self.link.state_mut);
        TextInput::new(&state.search)
            .width(None)
            .leading_icon(kit.glyph.search)
            .label(messages.property_search.clone())
            .placeholder(messages.property_search.clone())
            .on_edit(move |s: &mut S| &mut state_mut(s).search)
            .on_change(move |s: &mut S, tx: &mut Tx| changes.searched(s, tx))
            .on_key_preview(move |s: &mut S, event, tx| {
                if event.key != Key::Escape || (keys.state)(s).query().is_empty() {
                    return false;
                }
                (keys.state_mut)(s).set_query("");
                keys.searched(s, tx);
                true
            })
            .build(kit)
            .key(format!("{}/search", state.key))
    }

    /// The list, of which only the rows in view are built.
    fn list(
        &self,
        kit: &Kit,
        sheet: &PropertySheet,
        state: &PropertyInspectorState,
        messages: &Messages,
        rows: Rc<Vec<usize>>,
    ) -> El {
        let layout = measures(kit);
        let estimate = field_height(kit).max(layout.size.row) + layout.space.related;
        let (link, keys) = (self.link.clone(), Rc::clone(&rows));
        let (kit_of_rows, texts) = (kit.clone(), messages.clone());
        let (of_keys, of_link) = (state.key.clone(), self.link.clone());
        let list = col()
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows(
                rows.len(),
                estimate,
                move |s: &S, i| {
                    let sheet = (of_link.sheet)(s);
                    let node = keys.get(i).and_then(|&at| sheet.nodes().get(at));
                    match node {
                        Some(node) => format!("{of_keys}/row/{}", node.id().key_part()).into(),
                        None => format!("{of_keys}/gone/{i}").into(),
                    }
                },
                move |s: &S, i| {
                    let sheet = (link.sheet)(s);
                    let node = rows.get(i).copied();
                    let Some(node) = node.filter(|&n| n < sheet.nodes().len()) else {
                        return col();
                    };
                    let draw = Draw {
                        sheet,
                        state: (link.state)(s),
                        kit: &kit_of_rows,
                        messages: &texts,
                        link: Some(&link),
                        enabled: link.emit.is_some(),
                    };
                    draw.line(node)
                },
            )
            .virtual_rows_version((sheet.instance(), state.version));
        col()
            .key(format!("{}/list", state.key))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(list)
    }
}

/// The frame of the inspector around its list or what stands in its place.
fn root(kit: &Kit, key: &str, messages: &Messages, body: impl IntoIterator<Item = El>) -> El {
    col()
        .key(key.to_string())
        .role("group")
        .label(messages.property_inspector.clone())
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .gap(measures(kit).space.related)
        .children(body)
}

/// The inspector of the story: every row, built without a host. It is here because
/// `view.stories` may not use `model.form`.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_inspector(kit: &Kit) -> El {
    let Some(sheet) = story_sheet() else {
        return col();
    };
    let state = PropertyInspectorState::new("properties");
    let messages = kit.ext::<Messages>();
    let draw: Draw<'_, ()> = Draw {
        sheet: &sheet,
        state: &state,
        kit,
        messages: &messages,
        link: None,
        enabled: true,
    };
    let rows = state.rows(&sheet);
    let list = col()
        .w_full()
        .children(rows.iter().map(|&at| draw.line(at)));
    root(kit, &state.key, &messages, [list])
}

#[cfg(feature = "stories")]
fn story_sheet() -> Option<PropertySheet> {
    let value = |text: &str| FieldValue::Text(text.into());
    let name = Setting::new("name", "Name", FieldKind::Text).rule(Rule::Required);
    let visible = Setting::new("visible", "Visible", FieldKind::Flag);
    let width = Setting::new("width", "Width", FieldKind::Text).default(value("120"));
    let unit = Setting::new("unit", "Unit", FieldKind::Text)
        .default(value("pt"))
        .read_only();
    let size = PropertyGroup::new("size", "Size", vec![width.into(), unit.into()]);
    let general = PropertyGroup::new(
        "general",
        "General",
        vec![name.into(), visible.into(), size.into()],
    );
    let mut sheet = PropertySheet::new(vec![general.into()]).ok()?;
    let first = PropertyObject::new("a").value("name", value("Header"));
    let second = PropertyObject::new("b")
        .value("name", value("Footer"))
        .value("width", value("240"));
    sheet.set_objects(vec![first, second]).ok()?;
    Some(sheet)
}
