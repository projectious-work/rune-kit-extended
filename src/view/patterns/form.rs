//! `Form`: the fields of a [`FormState`] with their errors, and a button to submit
//! (`forms-and-validation`).

use crate::view::tokens::Readable;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::rc::Rc;

mod group;
pub(super) mod kinds;
mod pages;

use rune::{El, TextEdit, Tx, TxHandler, col, text};
use rune_kit::{
    Button, ButtonVariant, Checkbox, DateField, DateFieldState, Kit, RadioGroup, RadioItem, Select,
    SelectState, TextArea, TextInput,
};

use group::Act;
use kinds::Said;
use pages::Done;

use super::number_input::{describe_number, number_format};
use super::people::{self, with_presence};
use crate::model::base::effort::{self, Room};
use crate::model::base::{Id, Presence, Spot};
use crate::model::form::{
    ChoiceOption, FieldError, FieldKind, FieldState, FieldValue, FormEvent, FormLayout, FormState,
    NumberError, NumberFormat, Shown,
};
#[cfg(feature = "stories")]
use crate::model::form::{FieldSpec, GroupSpec, Rule};
use crate::view::messages::{InputMessages, Messages, fill};
use crate::view::tokens::{Labelled, caption, measures};

/// What the user is typing into each field, and which list or calendar is open. The host owns it
/// next to its [`FormState`]. Its debug output names the fields only.
#[derive(Clone, Default)]
pub struct FormEdits {
    texts: BTreeMap<Id, TextEdit>,
    dates: BTreeMap<Id, DateFieldState>,
    lists: BTreeMap<Id, SelectState>,
    /// The text that each date field has reported.
    told: BTreeMap<Id, String>,
    /// The numbers that the host set since they were written for the user.
    unwritten: BTreeSet<Id>,
    /// The page of a form with several.
    page: usize,
    presence: Presence,
}

with_presence!(FormEdits);

impl fmt::Debug for FormEdits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fields = self.texts.keys().chain(self.dates.keys());
        f.debug_set()
            .entries(fields.chain(self.lists.keys()))
            .finish()
    }
}

impl FormEdits {
    /// Where the user is, for the others: the field that they type in, or whose list or calendar is
    /// open.
    pub fn spot(&self) -> Option<Spot> {
        let text = self.texts.iter().find(|(_, edit)| edit.focused);
        let text = text.map(|(id, _)| id);
        let date = || {
            let open = |(_, date): &(&Id, &DateFieldState)| date.is_picker_open();
            self.dates.iter().find(open).map(|(id, _)| id)
        };
        let list = || {
            let mut lists = self.lists.iter();
            lists.find(|(_, list)| list.is_open()).map(|(id, _)| id)
        };
        let field = text.or_else(date).or_else(list)?;
        Some(Spot::at(field.clone()).writing(true))
    }

    /// Edits that show the values of the form.
    pub fn new(form: &FormState) -> FormEdits {
        let mut edits = FormEdits::default();
        edits.sync(form);
        edits
    }

    /// Shows the values of the form again, after the host called `set` or `reset`. A field whose
    /// text is already right keeps its cursor. What belongs to rows that are gone is forgotten.
    pub fn sync(&mut self, form: &FormState) {
        let known = |id: &Id| form.field(id.as_str()).is_some();
        self.texts.retain(|id, _| known(id));
        self.dates.retain(|id, _| known(id));
        self.lists.retain(|id, _| known(id));
        self.told.retain(|id, _| known(id));
        self.unwritten.retain(|id| known(id));
        for field in form.fields() {
            let FieldValue::Text(value) = field.value() else {
                continue;
            };
            let id = field.spec().id.clone();
            if field.spec().kind == FieldKind::Date {
                kinds::show_date(self.dates.entry(id.clone()).or_default(), value);
                self.told.insert(id, value.clone());
                continue;
            }
            if field.spec().kind == FieldKind::Number {
                if self.told.get(&id) != Some(value) {
                    // The same edit, so that the field keeps the focus.
                    let edit = self.texts.entry(id.clone()).or_default();
                    edit.replace_text(value.clone());
                    self.told.insert(id.clone(), value.clone());
                    self.unwritten.insert(id);
                }
                continue;
            }
            let edit = self.texts.entry(id).or_default();
            if edit.text != *value {
                edit.replace_text(value.clone());
            }
        }
    }

    /// The page that shows, from 0, of a form with a [`FormLayout`].
    pub fn page(&self) -> usize {
        self.page
    }

    /// Shows another page, such as the first one after the values were submitted.
    pub fn set_page(&mut self, page: usize) {
        self.page = page;
    }

    fn edit_mut(&mut self, id: &Id) -> &mut TextEdit {
        self.texts.entry(id.clone()).or_default()
    }
}

/// Connects the controls to the host, whose type the form does not name.
trait Wire {
    fn text(&self, input: TextInput, id: &Id, done: Done) -> TextInput;
    fn flag(&self, boxed: Checkbox, id: &Id, next: bool) -> Checkbox;
    fn radio(&self, item: RadioItem, id: &Id, option: &Id) -> RadioItem;
    fn lines(&self, area: TextArea, id: &Id, done: Done) -> TextArea;
    fn list(&self, list: Select, id: &Id, options: &[ChoiceOption], state: &SelectState) -> Select;
    fn date(&self, field: DateField, id: &Id) -> DateField;
    fn number(&self, input: TextInput, id: &Id, format: NumberFormat, done: Done) -> TextInput;
    fn act(&self, act: Act) -> TxHandler;
    fn submit(&self, done: Done) -> TxHandler;
}

type Handler<S> = Rc<dyn Fn(&mut S, FormEvent, &mut Tx)>;

/// Finds the edits in the host.
type Edits<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut FormEdits>;

struct Host<S> {
    edits: Edits<S>,
    handler: Handler<S>,
}

impl<S: 'static> Wire for Host<S> {
    fn text(&self, input: TextInput, id: &Id, done: Done) -> TextInput {
        let (edits, values, ends) = (
            Rc::clone(&self.edits),
            Rc::clone(&self.edits),
            Rc::clone(&self.edits),
        );
        let (edit_id, change_id, left_id) = (id.clone(), id.clone(), id.clone());
        let change = Rc::clone(&self.handler);
        let submit = Rc::clone(&self.handler);
        let left = Rc::clone(&self.handler);
        input
            .on_edit(move |s: &mut S| edits(s).edit_mut(&edit_id))
            .on_change(move |s: &mut S, tx: &mut Tx| {
                let value = FieldValue::Text(values(s).edit_mut(&change_id).text.clone());
                change(s, FormEvent::Changed(change_id.clone(), value), tx);
            })
            .on_submit(move |s: &mut S, tx: &mut Tx| {
                done.carry_out(s, &submit, &ends, tx);
            })
            .on_focus_change(move |s: &mut S, focused, tx| {
                if !focused {
                    left(s, FormEvent::Left(left_id.clone()), tx);
                }
            })
    }

    fn flag(&self, boxed: Checkbox, id: &Id, next: bool) -> Checkbox {
        let handler = Rc::clone(&self.handler);
        let id = id.clone();
        boxed.on_toggle_tx(move |s: &mut S, tx| {
            let event = FormEvent::Changed(id.clone(), FieldValue::Flag(next));
            handler(s, event, tx);
        })
    }

    fn radio(&self, item: RadioItem, id: &Id, option: &Id) -> RadioItem {
        let handler = Rc::clone(&self.handler);
        let (id, option) = (id.clone(), option.clone());
        item.on_select_tx(move |s: &mut S, tx| {
            let value = FieldValue::Choice(Some(option.clone()));
            handler(s, FormEvent::Changed(id.clone(), value), tx);
        })
    }

    fn lines(&self, area: TextArea, id: &Id, done: Done) -> TextArea {
        self.wire_lines(area, id, done)
    }

    fn list(&self, list: Select, id: &Id, options: &[ChoiceOption], state: &SelectState) -> Select {
        self.wire_list(list, id, options, state)
    }

    fn date(&self, field: DateField, id: &Id) -> DateField {
        self.wire_date(field, id)
    }

    fn number(&self, input: TextInput, id: &Id, format: NumberFormat, done: Done) -> TextInput {
        self.wire_number(input, id, format, done)
    }

    fn act(&self, act: Act) -> TxHandler {
        self.act_on(act)
    }

    fn submit(&self, done: Done) -> TxHandler {
        let (handler, edits) = (Rc::clone(&self.handler), Rc::clone(&self.edits));
        TxHandler::new(move |s: &mut S, tx: &mut Tx| done.carry_out(s, &handler, &edits, tx))
    }
}

/// Enabled controls that report nothing, for the stories.
#[cfg(feature = "stories")]
struct Idle;

#[cfg(feature = "stories")]
impl Wire for Idle {
    fn text(&self, input: TextInput, _: &Id, _: Done) -> TextInput {
        input
    }

    fn flag(&self, boxed: Checkbox, _: &Id, _: bool) -> Checkbox {
        boxed
    }

    fn radio(&self, item: RadioItem, _: &Id, _: &Id) -> RadioItem {
        item
    }

    fn lines(&self, area: TextArea, _: &Id, _: Done) -> TextArea {
        area
    }

    fn list(&self, list: Select, _: &Id, _: &[ChoiceOption], _: &SelectState) -> Select {
        list
    }

    fn date(&self, field: DateField, _: &Id) -> DateField {
        field
    }

    fn number(&self, input: TextInput, _: &Id, _: NumberFormat, _: Done) -> TextInput {
        input
    }

    fn act(&self, _: Act) -> TxHandler {
        TxHandler::any(|_| {})
    }

    fn submit(&self, _: Done) -> TxHandler {
        TxHandler::any(|_| {})
    }
}

/// The visible fields of a form in order, and the submit button. The host owns the form and the
/// edits, and applies each [`FormEvent`] with [`FormState::apply`].
///
/// ```
/// # use rune_kit_extended::model::form::{FieldKind, FieldSpec, FormState, Rule};
/// # use rune_kit_extended::view::patterns::{Form, FormEdits};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     form: FormState,
///     edits: FormEdits,
/// }
/// let name = FieldSpec::new("name", "Name", FieldKind::Text).rule(Rule::Required);
/// let form = FormState::new(vec![name])?;
/// let edits = FormEdits::new(&form);
/// let app = App { form, edits };
/// let element = Form::new("signup", &app.form, &app.edits)
///     .on_event(
///         |app: &mut App| &mut app.edits,
///         |app, event, _| {
///             // Run the checks and send the values that the outputs ask for.
///             let _outputs = app.form.apply(event);
///         },
///     )
///     .build(&Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct Form<'a> {
    key: String,
    form: &'a FormState,
    edits: &'a FormEdits,
    submit: Option<String>,
    layout: Option<&'a FormLayout>,
    /// Whether it holds settings, which count at once and have little room.
    settings: bool,
    /// What the texts of others may cost together.
    room: Room,
    wire: Option<Box<dyn Wire>>,
}

impl<'a> Form<'a> {
    /// A form. `key` starts the keys of its fields, `<key>/<field>`.
    pub fn new(key: impl Into<String>, form: &'a FormState, edits: &'a FormEdits) -> Form<'a> {
        Form {
            key: key.into(),
            form,
            edits,
            submit: None,
            layout: None,
            settings: false,
            room: Room::new(),
            wire: None,
        }
    }

    /// The text of the submit button instead of the supplied one.
    pub fn submit_label(mut self, label: impl Into<String>) -> Form<'a> {
        self.submit = Some(label.into());
        self
    }

    /// Reports what the user does; `edits` finds the [`FormEdits`] in the host. Without it every
    /// control is disabled.
    pub fn on_event<S: 'static>(
        self,
        edits: fn(&mut S) -> &mut FormEdits,
        handler: impl Fn(&mut S, FormEvent, &mut Tx) + 'static,
    ) -> Form<'a> {
        self.wired(Rc::new(edits), Rc::new(handler))
    }

    /// The same for a view of the library that holds the edits of its form.
    pub(super) fn wired<S: 'static>(mut self, edits: Edits<S>, handler: Handler<S>) -> Form<'a> {
        self.wire = Some(Box::new(Host { edits, handler }));
        self
    }

    /// Shows settings that count at once: without the button that submits, and with groups of one
    /// field on one line each.
    #[cfg(feature = "form-designer")]
    pub(super) fn for_settings(mut self) -> Form<'a> {
        self.settings = true;
        self
    }

    /// Arranges the fields in pages, sections and columns (`form-designer`). Fields that the
    /// arrangement does not name follow at the end of its last page. Each page but the last has a
    /// button to the next one in place of the one that submits.
    pub fn layout(mut self, layout: &'a FormLayout) -> Form<'a> {
        self.layout = Some(layout);
        self
    }

    /// Enabled controls that report nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> Form<'a> {
        self.wire = Some(Box::new(Idle));
        self
    }

    /// The element. An open list or calendar stands in it, so a part of the page that scrolls or
    /// clips may cut it off; [`Form::build_in`] avoids that.
    pub fn build(self, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let form = self.build_in(kit, &mut layer);
        form.children(layer)
    }

    /// The element, with an open list or calendar in `layer`, which the host puts over its window
    /// with `rune_kit::root`.
    pub fn build_in(self, kit: &Kit, layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<Messages>();
        if let Some(layout) = self.layout {
            return self.pages(kit, &messages, layout, layer);
        }
        let done = Done::submit(self.first_invalid(None));
        let mut root = self.root(kit, &messages);
        for part in self.form.layout() {
            root = root.children(self.part(kit, &messages, &part, &done, layer));
        }
        if self.settings {
            return root;
        }
        root.child(self.submit_button(kit, &messages, done))
    }

    fn root(&self, kit: &Kit, messages: &Messages) -> El {
        col()
            .key(self.key.clone())
            .role("form")
            .label(messages.form.clone())
            .gap(measures(kit).space.group)
            .w_full()
            .items_start()
    }

    /// What stands at a place of the form, if it is visible.
    fn part(
        &self,
        kit: &Kit,
        messages: &Messages,
        part: &Shown<'_>,
        done: &Done,
        layer: &mut Vec<El>,
    ) -> Option<El> {
        match part {
            Shown::Field(field) if field.visible() => {
                Some(self.field(kit, messages, field, done.clone(), layer))
            }
            Shown::Group(group) if group.visible() => {
                Some(self.group(kit, messages, group, done.clone(), layer))
            }
            _ => None,
        }
    }

    fn submit_button(&self, kit: &Kit, messages: &Messages, done: Done) -> El {
        let label = self.submit.as_ref().unwrap_or(&messages.form_submit);
        let button = Button::new(label.clone())
            .variant(ButtonVariant::Contrast)
            .press_on_return(true);
        let button = match &self.wire {
            Some(wire) => button.on_press(wire.submit(done)),
            None => button.disabled(true),
        };
        button.build(kit).key(format!("{}/submit", self.key))
    }

    fn field(
        &self,
        kit: &Kit,
        messages: &Messages,
        field: &FieldState,
        done: Done,
        layer: &mut Vec<El>,
    ) -> El {
        let spec = field.spec();
        let key = format!("{}/field/{}", self.key, spec.id.key_part());
        let error = self.form.shown_error(spec.id.as_str());
        let invalid = error.is_some();
        let label = self.room.text(spec.label.clone());
        let label = if spec.is_required() {
            fill(&messages.form_required_label, &[("label", &label)])
        } else {
            label
        };
        let label_of = |id: &Id| {
            let field = self.form.field(id.as_str());
            field.map(|f| effort::name(&f.spec().label).into_owned())
        };
        let wrapped = Labelled {
            label: (spec.kind != FieldKind::Flag && !self.is_line(field)).then(|| label.clone()),
            help: spec.help.clone().map(|help| self.room.text(help)),
            error: error.map(|e| describe(kit, messages, &e, label_of)),
        };
        let said = |label| Said {
            key: key.clone(),
            label,
            invalid,
        };
        let control = match &spec.kind {
            FieldKind::Text | FieldKind::Secret => self.input(kit, field, label, invalid, done),
            FieldKind::Flag => self.checkbox(kit, field, label),
            FieldKind::Choice(options) => self.radios(kit, field, options, label, invalid),
            FieldKind::List(options) => self.list(kit, field, options, said(label), layer),
            FieldKind::Lines => self.lines(kit, field, said(label), done),
            FieldKind::Date => self.date(kit, field, said(label), layer),
            FieldKind::Number => self.number(kit, field, said(label), done),
        };
        let wrapped = wrapped.around(kit, control.key(format!("{key}/input")));
        let mut out = col()
            .key(key)
            .gap(measures(kit).space.control)
            .w_full()
            .items_start()
            .child(wrapped);
        if field.is_checking() {
            let note = text(messages.form_checking.clone())
                .readable(kit)
                .key("checking")
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_muted);
            out = out.child(note);
        }
        out.children(people::around(kit, self.edits.presence.at(&spec.id)))
    }

    fn input(&self, kit: &Kit, field: &FieldState, label: String, invalid: bool, done: Done) -> El {
        let id = &field.spec().id;
        let empty = TextEdit::default();
        let edit = self.edits.texts.get(id).unwrap_or(&empty);
        let input = TextInput::new(edit)
            .label(label)
            .width(None)
            .invalid(invalid)
            .required(field.spec().is_required());
        let input = if field.spec().kind == FieldKind::Secret {
            input.secure()
        } else {
            input
        };
        match &self.wire {
            Some(wire) => wire.text(input, id, done).build(kit),
            None => input.disabled(true).build(kit),
        }
    }

    fn checkbox(&self, kit: &Kit, field: &FieldState, label: String) -> El {
        let set = *field.value() == FieldValue::Flag(true);
        let boxed = Checkbox::new(set).label(label);
        match &self.wire {
            Some(wire) => wire.flag(boxed, &field.spec().id, !set).build(kit),
            None => boxed.disabled(true).build(kit),
        }
    }

    fn radios(
        &self,
        kit: &Kit,
        field: &FieldState,
        options: &[ChoiceOption],
        label: String,
        invalid: bool,
    ) -> El {
        let id = &field.spec().id;
        let mut group = RadioGroup::new().label(label).hide_label().invalid(invalid);
        for option in options {
            let chosen = *field.value() == FieldValue::Choice(Some(option.id.clone()));
            let item = RadioItem::new(self.room.text(option.label.clone()), chosen).key(format!(
                "{}/field/{}/option/{}",
                self.key,
                id.key_part(),
                option.id.key_part()
            ));
            group = group.item(match &self.wire {
                Some(wire) => wire.radio(item, id, &option.id),
                None => item.disabled(true),
            });
        }
        group.build(kit)
    }
}

/// The text of an error; `label` gives the label of another field that the error names.
pub(super) fn describe(
    kit: &Kit,
    messages: &Messages,
    error: &FieldError,
    label: impl Fn(&Id) -> Option<String>,
) -> String {
    let name = |id: &Id| label(id).unwrap_or_else(|| id.to_string());
    let number = |error| describe_number(messages, &number_format(kit), error);
    match error {
        FieldError::Required => messages.form_required.clone(),
        FieldError::TooShort { min } => {
            fill(&messages.form_too_short, &[("min", &min.to_string())])
        }
        FieldError::TooLong { max } => fill(&messages.form_too_long, &[("max", &max.to_string())]),
        FieldError::Email => messages.form_email.clone(),
        FieldError::Differs { other } => fill(&messages.form_differs, &[("label", &name(other))]),
        FieldError::Date => messages.form_date.clone(),
        FieldError::DateBefore { other } => {
            fill(&messages.form_date_before, &[("label", &name(other))])
        }
        FieldError::IncompleteDate => kit.ext::<InputMessages>().date_incomplete.clone(),
        FieldError::NotNumber => number(NumberError::Invalid),
        FieldError::TooSmall { min } => number(NumberError::BelowMin(*min)),
        FieldError::TooLarge { max } => number(NumberError::AboveMax(*max)),
        FieldError::TooEarly { first } => {
            let day = kinds::written_day(kit, first);
            fill(&kit.ext::<InputMessages>().date_early, &[("date", &day)])
        }
        FieldError::TooLate { last } => {
            let day = kinds::written_day(kit, last);
            fill(&kit.ext::<InputMessages>().date_late, &[("date", &day)])
        }
        FieldError::Custom(text) | FieldError::Rejected(text) => text.clone(),
        FieldError::CheckFailed(reason) => fill(&messages.form_check_failed, &[("reason", reason)]),
    }
}

/// The form of the story. It is built here because `view.stories` may not use `model.form`.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_form(kit: &Kit) -> El {
    let option = |id: &str, label: &str| ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    };
    let account = FieldKind::Choice(vec![
        option("private", "Private"),
        option("company", "Company"),
    ]);
    let specs = vec![
        FieldSpec::new("email", "Email", FieldKind::Text)
            .rule(Rule::Required)
            .help("We send the receipt to this address."),
        FieldSpec::new("account", "Account", account).rule(Rule::Required),
        FieldSpec::new("terms", "Accept the terms", FieldKind::Flag).rule(Rule::Required),
    ];
    let Ok(mut state) = FormState::new(specs) else {
        return col();
    };
    let _ = state.apply(FormEvent::Submit);
    let edits = FormEdits::new(&state);
    Form::new("form", &state, &edits).idle().build(kit)
}

/// The story of the fields for a day, a list and several lines.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_fields(kit: &Kit) -> El {
    let option = |id: &str, label: &str| ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    };
    let ways = FieldKind::List(vec![
        option("pickup", "Pick up in the shop"),
        option("courier", "Send by courier"),
    ]);
    let specs = vec![
        FieldSpec::new("day", "Delivery day", FieldKind::Date).rule(Rule::Required),
        FieldSpec::new("way", "Delivery", ways).rule(Rule::Required),
        FieldSpec::new("note", "Note", FieldKind::Lines),
    ];
    let Ok(mut state) = FormState::new(specs) else {
        return col();
    };
    let _ = state.set("day", FieldValue::Text("2026-12-29".into()));
    let _ = state.set(
        "note",
        FieldValue::Text("Ring twice.\nLeave it inside.".into()),
    );
    let _ = state.apply(FormEvent::Submit);
    let edits = FormEdits::new(&state);
    Form::new("form", &state, &edits).idle().build(kit)
}

/// The story of a group of fields that repeats.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_groups(kit: &Kit) -> El {
    let lines = GroupSpec::new(
        "lines",
        "Invoice lines",
        "Line",
        vec![
            FieldSpec::new("what", "Description", FieldKind::Text).rule(Rule::Required),
            FieldSpec::new("price", "Price", FieldKind::Text).rule(Rule::Required),
        ],
    );
    let Ok(mut state) = FormState::with_parts(vec![lines.rows(1, 20).into()]) else {
        return col();
    };
    let row = |what: &str, price: &str| {
        let text = |value: &str| FieldValue::Text(value.into());
        vec![
            (Id::new("what"), text(what)),
            (Id::new("price"), text(price)),
        ]
    };
    let _ = state.set_rows(
        "lines",
        vec![row("Bolts, M8", "12.40"), row("Nuts, M8", "")],
    );
    let _ = state.apply(FormEvent::Submit);
    let edits = FormEdits::new(&state);
    Form::new("form", &state, &edits).idle().build(kit)
}
