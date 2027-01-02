//! The settings of what is chosen: a form of its own, whose values are proposed while the user types.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{El, Tx, col, text};

use super::link::{After, Link, Proposed, first_options};
use super::{Draw, Notice, words};
use crate::model::base::Id;
use crate::model::form::{
    ChoiceOption, Conditions, DESIGN_OPTIONS, DesignChange, DesignField, DesignKind, DesignNode,
    DesignOption, FieldKind, FieldSpec, FieldValue, FormDesign, FormEvent, FormPart, FormState,
    GroupSpec,
};
use crate::view::messages::{FormDesignerMessages, fill};
use crate::view::patterns::{ConditionEditor, ConditionEvent, Form, FormEdits};
use crate::view::tokens::{Readable, caption, measures, text_roles};

/// Which of the two forms. The value that a field starts with has one of its own, because its
/// options follow those that the user edits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Settings,
    Start,
}

/// What the settings are of, without what stands in it.
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant, reason = "a designer holds only one")]
enum Of {
    /// The form, by its name.
    Form(String),
    Node(DesignNode),
}

impl Of {
    fn chosen(design: &FormDesign, chosen: Option<&Id>) -> Of {
        let node = chosen.and_then(|id| design.node(id));
        node.map_or_else(|| Of::Form(design.title().to_owned()), Of::node)
    }

    fn node(mut node: DesignNode) -> Of {
        match &mut node {
            DesignNode::Page(page) => page.sections.clear(),
            DesignNode::Section(section) => section.parts.clear(),
            DesignNode::Group(group) => group.fields.clear(),
            DesignNode::Field(_) => {}
        }
        Of::Node(node)
    }

    /// Whether the other one is of the same page, section, group or field, of the same kind.
    fn is_same_part(&self, other: &Of) -> bool {
        match (self, other) {
            (Of::Form(_), Of::Form(_)) => true,
            (Of::Node(DesignNode::Field(a)), Of::Node(DesignNode::Field(b))) => {
                (&a.id, &a.kind) == (&b.id, &b.kind)
            }
            (Of::Node(a), Of::Node(b)) => a.id() == b.id(),
            _ => false,
        }
    }
}

/// The settings as the user types them.
#[derive(Clone, Debug)]
pub(super) struct Settings {
    of: Of,
    /// Whether a field stands in a section with two columns.
    columns: bool,
    /// One of the texts, to notice another language.
    language: String,
    forms: [Option<FormState>; 2],
    edits: [FormEdits; 2],
    /// The options that the rows are for.
    options: BTreeMap<u64, DesignOption>,
}

fn text_value(text: impl Into<String>) -> FieldValue {
    FieldValue::Text(text.into())
}

/// A field of the settings with its value.
fn setting(id: &str, label: &str, kind: FieldKind, value: FieldValue) -> FieldSpec {
    FieldSpec::new(id, label, kind).starts_with(value)
}

fn columns_around(design: &FormDesign, of: &Of) -> bool {
    let Of::Node(DesignNode::Field(field)) = of else {
        return false;
    };
    let mut sections = design.sections().filter(|section| section.two_columns);
    sections.any(|section| section.parts.iter().any(|part| *part.id() == field.id))
}

impl Settings {
    fn new(of: Of, columns: bool, texts: &FormDesignerMessages) -> Settings {
        let parts = match &of {
            Of::Form(title) => vec![name(&texts.set_title, title)],
            Of::Node(DesignNode::Page(page)) => vec![name(&texts.set_title, &page.title)],
            Of::Node(DesignNode::Section(section)) => vec![
                name(&texts.set_title, &section.title),
                setting(
                    "columns",
                    &texts.set_columns,
                    FieldKind::Flag,
                    FieldValue::Flag(section.two_columns),
                )
                .into(),
            ],
            Of::Node(DesignNode::Group(group)) => {
                let rows = |id: &str, label: &str, count: usize| {
                    let value = text_value(count.to_string());
                    setting(id, label, FieldKind::Number, value).into()
                };
                vec![
                    name(&texts.set_label, &group.label),
                    setting(
                        "item",
                        &texts.set_item,
                        FieldKind::Text,
                        text_value(&group.item),
                    )
                    .into(),
                    rows("min", &texts.set_min, group.min),
                    rows("max", &texts.set_max, group.max),
                ]
            }
            Of::Node(DesignNode::Field(field)) => field_parts(field, columns, texts),
        };
        let mut form = FormState::with_parts(parts).ok();
        let mut options = BTreeMap::new();
        if let (Of::Node(DesignNode::Field(field)), Some(form)) = (&of, &mut form)
            && form.group("options").is_some()
        {
            let row = |option: &DesignOption| {
                let label = text_value(option.label.clone());
                vec![(Id::new("label"), label)]
            };
            // A design has no more options than the group has rows.
            let _ = form.set_rows("options", field.options.iter().map(row).collect());
            let rows = form.group("options").map_or(&[][..], |group| group.rows());
            options = rows.iter().copied().zip(field.options.clone()).collect();
        }
        let start = match &of {
            Of::Node(DesignNode::Field(field)) => start_form(field, texts),
            _ => None,
        };
        let forms = [form, start];
        Settings {
            edits: [0, 1].map(|at| forms[at].as_ref().map(FormEdits::new).unwrap_or_default()),
            of,
            columns,
            language: texts.settings_form.clone(),
            forms,
            options,
        }
    }

    /// The settings of a design that the host has changed. Where they are still of the same part, the
    /// field that the user types in keeps the focus.
    fn following(
        before: Option<&Settings>,
        of: Of,
        columns: bool,
        texts: &FormDesignerMessages,
    ) -> Settings {
        let mut now = Settings::new(of, columns, texts);
        let Some(before) = before.filter(|before| before.of.is_same_part(&now.of)) else {
            return now;
        };
        for ((edits, form), old) in now.edits.iter_mut().zip(&now.forms).zip(&before.edits) {
            if let Some(form) = form {
                *edits = old.clone();
                edits.sync(form);
            }
        }
        now
    }

    fn fits(&self, of: &Of, columns: bool, texts: &FormDesignerMessages) -> bool {
        self.columns == columns && self.language == texts.settings_form && self.of == *of
    }

    fn value(&self, part: Part, id: &str) -> Option<&FieldValue> {
        Some(self.forms[part as usize].as_ref()?.field(id)?.value())
    }

    fn text(&self, id: &str) -> Option<String> {
        match self.value(Part::Settings, id)? {
            FieldValue::Text(text) => Some(text.clone()),
            _ => None,
        }
    }

    fn flag(&self, id: &str) -> Option<bool> {
        match self.value(Part::Settings, id)? {
            FieldValue::Flag(set) => Some(*set),
            _ => None,
        }
    }

    /// A limit as the user has typed it; `None` while it cannot be read.
    fn limit(&self, id: &str, kind: &DesignKind) -> Option<String> {
        let text = self.text(id)?;
        (text.is_empty() || kind.can_read(&text)).then_some(text)
    }

    /// Writes the settings into the node. What the user has not finished stays as it was.
    fn write(&mut self, node: &mut DesignNode, design: &FormDesign, texts: &FormDesignerMessages) {
        let keep = |slot: &mut String, now: Option<String>| {
            if let Some(now) = now {
                *slot = now;
            }
        };
        match node {
            DesignNode::Page(page) => keep(&mut page.title, self.text("label")),
            DesignNode::Section(section) => {
                keep(&mut section.title, self.text("label"));
                section.two_columns = self.flag("columns").unwrap_or(section.two_columns);
            }
            DesignNode::Group(group) => {
                keep(&mut group.label, self.text("label"));
                keep(&mut group.item, self.text("item"));
                let rows = |id: &str| self.text(id)?.parse::<usize>().ok();
                group.min = rows("min").unwrap_or(group.min);
                group.max = rows("max").unwrap_or(group.max);
            }
            DesignNode::Field(field) => {
                keep(&mut field.label, self.text("label"));
                keep(&mut field.help, self.text("help"));
                field.required = self.flag("required").unwrap_or(field.required);
                field.wide = self.flag("wide").unwrap_or(field.wide);
                keep(&mut field.least, self.limit("least", &field.kind));
                keep(&mut field.most, self.limit("most", &field.kind));
                self.write_options(field, design);
                self.write_start(field, texts);
                let kind = match self.value(Part::Settings, "kind") {
                    Some(FieldValue::Choice(Some(kind))) => kind.as_str(),
                    _ => return,
                };
                let kind = DesignKind::ALL.into_iter().find(|k| k.name() == kind);
                if let Some(kind) = kind.filter(|kind| *kind != field.kind) {
                    turn_into(field, kind, design, texts);
                }
            }
        }
    }

    fn write_options(&mut self, field: &mut DesignField, design: &FormDesign) {
        let Some(form) = &self.forms[0] else {
            return;
        };
        let Some(group) = form.group("options") else {
            return;
        };
        let mut all = Vec::new();
        for row in group.rows() {
            let label = match form.row_fields("options", *row).first().map(|f| f.value()) {
                Some(FieldValue::Text(label)) => label.clone(),
                _ => String::new(),
            };
            if let Some(option) = self.options.get_mut(row) {
                option.label = label;
                all.push(option.clone());
            } else if !label.trim().is_empty() {
                // An option is one from when it has a name.
                let option = DesignOption::new(design.new_id("option").to_string(), label);
                self.options.insert(*row, option.clone());
                all.push(option);
            }
        }
        let before = std::mem::replace(&mut field.options, all);
        if let Some(FieldValue::Choice(Some(start))) = &field.start
            && before.iter().any(|option| option.id == *start)
            && !field.options.iter().any(|option| option.id == *start)
        {
            field.start = None;
        }
    }

    fn write_start(&self, field: &mut DesignField, texts: &FormDesignerMessages) {
        let Some(value) = self.value(Part::Start, "start") else {
            return;
        };
        // A value that cannot be shown stays until the user sets another one.
        let now = start_form(field, texts);
        let now = now.as_ref().and_then(|form| form.field("start"));
        if now.is_some_and(|now| now.value() == value) {
            return;
        }
        field.start = match value {
            FieldValue::Flag(set) => set.then_some(FieldValue::Flag(true)),
            FieldValue::Text(text) if text.is_empty() => None,
            FieldValue::Text(text) => {
                let whole = match field.kind {
                    DesignKind::Number | DesignKind::Date => field.kind.can_read(text),
                    _ => true,
                };
                if !whole {
                    return;
                }
                Some(text_value(text.clone()))
            }
            FieldValue::Choice(choice) => {
                let option = choice.as_ref().filter(|id| id.as_str() != NO_OPTION);
                let known = |id: &&Id| field.options.iter().any(|option| option.id == **id);
                option
                    .filter(known)
                    .map(|id| FieldValue::Choice(Some(id.clone())))
            }
        };
    }
}

/// Stands for no option to start with. An identity of a design that a user makes never has a slash.
const NO_OPTION: &str = "none/";

/// The name or heading, which every kind of settings begins with.
fn name(label: &str, value: &str) -> FormPart {
    setting("label", label, FieldKind::Text, text_value(value)).into()
}

fn field_parts(field: &DesignField, columns: bool, texts: &FormDesignerMessages) -> Vec<FormPart> {
    let mut parts = vec![name(&texts.set_label, &field.label)];
    let known = DesignKind::ALL.iter().map(|kind| ChoiceOption {
        id: Id::new(kind.name()),
        label: words::kind(texts, Some(kind)),
    });
    let mut kinds: Vec<ChoiceOption> = known.collect();
    let mut kind = Id::new(field.kind.name());
    if let DesignKind::Other(_) = field.kind {
        kind = Id::new("other/");
        kinds.push(ChoiceOption {
            id: kind.clone(),
            label: words::kind(texts, Some(&field.kind)),
        });
    }
    let flag = |id: &str, label: &str, set: bool| {
        setting(id, label, FieldKind::Flag, FieldValue::Flag(set)).into()
    };
    let kind = FieldValue::Choice(Some(kind));
    parts.push(setting("kind", &texts.set_kind, FieldKind::List(kinds), kind).into());
    if field.kind.has_options() {
        let label = FieldSpec::new("label", &texts.set_option, FieldKind::Text);
        let options = GroupSpec::new(
            "options",
            &texts.set_options,
            &texts.set_option,
            vec![label],
        );
        parts.push(options.rows(0, DESIGN_OPTIONS).into());
    }
    let help = text_value(&field.help);
    parts.push(setting("help", &texts.set_help, FieldKind::Text, help).into());
    parts.push(flag("required", &texts.set_required, field.required));
    let limits = match field.kind {
        DesignKind::Text | DesignKind::Lines => {
            Some((&texts.set_shortest, &texts.set_longest, FieldKind::Number))
        }
        DesignKind::Number => Some((&texts.set_least, &texts.set_most, FieldKind::Number)),
        DesignKind::Date => Some((&texts.set_first, &texts.set_last, FieldKind::Date)),
        _ => None,
    };
    if let Some((least, most, kind)) = limits {
        let value = |limit: &str| text_value(limit);
        parts.push(setting("least", least, kind.clone(), value(&field.least)).into());
        parts.push(setting("most", most, kind, value(&field.most)).into());
    }
    if columns {
        parts.push(flag("wide", &texts.set_wide, field.wide));
    }
    parts
}

/// The form for the value that a field starts with.
fn start_form(field: &DesignField, texts: &FormDesignerMessages) -> Option<FormState> {
    let (label, kind) = match field.kind {
        DesignKind::Text | DesignKind::Email => (&texts.set_start, FieldKind::Text),
        DesignKind::Lines => (&texts.set_start, FieldKind::Lines),
        DesignKind::Number => (&texts.set_start, FieldKind::Number),
        DesignKind::Date => (&texts.set_start, FieldKind::Date),
        DesignKind::Flag => (&texts.set_start_flag, FieldKind::Flag),
        DesignKind::Choice | DesignKind::List => {
            let none = ChoiceOption {
                id: Id::new(NO_OPTION),
                label: texts.start_none.clone(),
            };
            let options = field.options.iter().map(|option| ChoiceOption {
                id: option.id.clone(),
                label: option.label.clone(),
            });
            let all = std::iter::once(none).chain(options).collect();
            (&texts.set_start, FieldKind::List(all))
        }
        DesignKind::Other(_) => return None,
    };
    let value = match (&field.start, &kind) {
        (Some(start), _) if kind.takes(start) => start.clone(),
        (_, FieldKind::List(_)) => FieldValue::Choice(Some(Id::new(NO_OPTION))),
        (_, FieldKind::Flag) => FieldValue::Flag(false),
        _ => text_value(""),
    };
    FormState::new(vec![setting("start", label, kind, value)]).ok()
}

/// Gives a field another kind, without what only the old one knows.
fn turn_into(
    field: &mut DesignField,
    kind: DesignKind,
    design: &FormDesign,
    texts: &FormDesignerMessages,
) {
    let text = |kind: &DesignKind| matches!(kind, DesignKind::Text | DesignKind::Lines);
    let (texts_both, options_both) = (
        text(&field.kind) && text(&kind),
        field.kind.has_options() && kind.has_options(),
    );
    if !texts_both {
        (field.least, field.most) = (String::new(), String::new());
    }
    if !options_both {
        field.options = if kind.has_options() {
            first_options(texts, design)
        } else {
            Vec::new()
        };
    }
    if !texts_both && !options_both {
        field.start = None;
    }
    field.kind = kind;
}

impl<S: 'static> Link<S> {
    /// The settings of what is chosen now.
    fn settings<'a>(&self, s: &'a mut S) -> &'a mut Settings {
        let (design, state) = ((self.design)(s), (self.get)(s));
        let of = Of::chosen(design, state.chosen.as_ref());
        let columns = columns_around(design, &of);
        let fits = state.settings.as_ref();
        let fits = fits.is_some_and(|now| now.fits(&of, columns, &self.texts));
        let state = (self.get_mut)(s);
        if !fits {
            // The host has changed the design, so the next step is one of its own.
            let now =
                Settings::following(state.settings.as_ref(), of.clone(), columns, &self.texts);
            (state.settings, state.typing) = (Some(now), None);
        }
        state
            .settings
            .get_or_insert_with(|| Settings::new(of, columns, &self.texts))
    }

    /// Takes what the user did in the settings, and proposes what it changes.
    fn set(&self, s: &mut S, part: Part, event: FormEvent, tx: &mut Tx) {
        let settings = self.settings(s);
        let typed = match &event {
            FormEvent::Changed(id, FieldValue::Text(_)) => Some(id.clone()),
            _ => None,
        };
        let passive = matches!(event, FormEvent::Left(_) | FormEvent::Submit);
        let rows = !passive && !matches!(event, FormEvent::Changed(..));
        if let Some(form) = &mut settings.forms[part as usize] {
            // No rule of the settings asks the host.
            let _ = form.apply(event);
            if rows {
                settings.edits[part as usize].sync(form);
            }
        }
        if passive {
            (self.get_mut)(s).typing = None;
            return;
        }
        let mut settings = settings.clone();
        let (design, state) = ((self.design)(s), (self.get)(s));
        let joins = typed.is_some() && state.typing == typed;
        let node = state.chosen.as_ref().and_then(|id| design.node(id));
        let (change, of) = if let Some(before) = node {
            let mut node = before.clone();
            settings.write(&mut node, design, &self.texts);
            if node == before {
                (self.get_mut)(s).settings = Some(settings);
                return;
            }
            (DesignChange::Edited(node.clone()), Of::node(node))
        } else {
            let title = settings.text("label").unwrap_or_default();
            (DesignChange::Titled(title.clone()), Of::Form(title))
        };
        let proposed = self.propose(s, change, joins, After::default(), tx);
        let state = (self.get_mut)(s);
        if proposed != Proposed::Sent {
            return;
        }
        state.typing = typed;
        if let (Of::Node(DesignNode::Field(before)), Of::Node(DesignNode::Field(now))) =
            (&settings.of, &of)
        {
            if before.kind != now.kind {
                // Another kind has other settings.
                state.settings = None;
                return;
            }
            if before.options != now.options {
                let start = start_form(now, &self.texts);
                settings.edits[1] = start.as_ref().map(FormEdits::new).unwrap_or_default();
                settings.forms[1] = start;
            }
        }
        settings.of = of;
        state.settings = Some(settings);
    }
}

/// The settings to show: those of the state where they still fit, or new ones.
fn shown<'a>(
    state: &'a super::FormDesignerState,
    of: Of,
    columns: bool,
    texts: &FormDesignerMessages,
) -> Cow<'a, Settings> {
    let before = state.settings.as_ref();
    match before.filter(|now| now.fits(&of, columns, texts)) {
        Some(now) => Cow::Borrowed(now),
        None => Cow::Owned(Settings::following(before, of, columns, texts)),
    }
}

pub(super) fn view<S: 'static>(link: &Link<S>, draw: &Draw<'_>, s: &S) -> El {
    let (kit, texts, state) = (&draw.kit, &draw.texts, draw.state);
    let layout = measures(kit);
    let of = Of::chosen(draw.design, draw.chosen.as_ref());
    let columns = columns_around(draw.design, &of);
    let settings = shown(state, of, columns, texts);
    let title = match &draw.chosen {
        Some(id) => {
            let name = words::title(draw.design, id, texts);
            fill(&texts.settings, &[("label", &draw.room.text(name))])
        }
        None => texts.settings_form.clone(),
    };
    let roles = text_roles(kit);
    let heading = text(title.clone())
        .readable(kit)
        .key("heading")
        .role("heading")
        .font(roles.style(roles.h5))
        .color(kit.c.text_base)
        .wrap();
    let mut root = col()
        .key(draw.key("settings-panel"))
        .role("group")
        .label(title)
        .w_full()
        .gap(layout.space.group)
        .padding(layout.space.panel)
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_base)
        .child(heading);
    let small = |words: String, color| {
        text(words)
            .readable(kit)
            .font(caption(kit))
            .color(color)
            .wrap()
            .self_stretch()
    };
    if let Some(id) = &draw.chosen {
        let answers = draw.answers_of(id);
        if answers > 0 {
            let count = answers.to_string();
            let words = fill(&texts.answers_mark, &[("count", &count)]);
            root = root.child(small(words, kit.c.text_muted).key("answers"));
        }
        let faults = draw.problems.iter().filter(|problem| problem.at == *id);
        for problem in faults {
            let words = words::fault(texts, problem.fault);
            let key = format!("fault/{:?}", problem.fault);
            root = root.child(small(words, kit.c.danger.fg).key(key).role("status"));
        }
    }
    if let Some(notice) = &state.notice {
        let words = match notice {
            Notice::Stricter(field) => draw.room.text(words::harm(texts, field)),
            Notice::Full => texts.full.clone(),
            Notice::Rows => texts.refused_rows.clone(),
        };
        let notice = small(words, kit.c.text_base)
            .key(draw.key("notice"))
            .role("alert");
        let notice = col()
            .w_full()
            .padding(layout.space.related)
            .radius(layout.shape.control)
            .fill(kit.c.warning.bg)
            .child(notice);
        root = root.child(notice);
    }
    for (part, end) in [(Part::Settings, "settings"), (Part::Start, "start")] {
        let at = part as usize;
        let Some(form) = &settings.forms[at] else {
            continue;
        };
        let (edits, sets) = (link.clone(), link.clone());
        let form = Form::new(draw.key(end), form, &settings.edits[at])
            .for_settings()
            .wired(
                Rc::new(move |s: &mut S| &mut edits.settings(s).edits[at]),
                Rc::new(move |s: &mut S, event, tx: &mut Tx| sets.set(s, part, event, tx)),
            )
            .build_in(kit, &mut draw.layer.borrow_mut());
        root = root.child(form);
    }
    root.children(
        draw.chosen
            .as_ref()
            .and_then(|id| condition(link, draw, s, id)),
    )
}

/// Stands for the condition among the settings that the user types in.
const CONDITION: &str = "condition/";

fn condition_of(node: &mut DesignNode) -> Option<&mut Conditions> {
    match node {
        DesignNode::Field(field) => Some(&mut field.shown_if),
        DesignNode::Group(group) => Some(&mut group.shown_if),
        DesignNode::Page(_) | DesignNode::Section(_) => None,
    }
}

impl<S: 'static> Link<S> {
    fn set_condition(&self, s: &mut S, conditions: Conditions, joins: bool, tx: &mut Tx) {
        let state = (self.get)(s);
        let node = state
            .chosen
            .as_ref()
            .and_then(|id| (self.design)(s).node(id));
        let Some(mut node) = node else {
            return;
        };
        let Some(slot) = condition_of(&mut node) else {
            return;
        };
        *slot = conditions;
        let this = Some(Id::new(CONDITION));
        let joins = joins && state.typing == this;
        // What the user typed in the other settings stays.
        self.settings(s);
        let of = Of::node(node.clone());
        let change = DesignChange::Edited(node);
        if self.propose(s, change, joins, After::default(), tx) == Proposed::Sent {
            let state = (self.get_mut)(s);
            state.typing = this;
            if let Some(settings) = &mut state.settings {
                settings.of = of;
            }
        }
    }
}

/// The condition under which a field or group is shown.
fn condition<S: 'static>(link: &Link<S>, draw: &Draw<'_>, s: &S, id: &Id) -> Option<El> {
    let (kit, texts) = (&draw.kit, &draw.texts);
    let mut node = draw.design.node(id)?;
    let none = condition_of(&mut node)?.is_empty();
    let fields = draw.design.facts_for(id);
    let heading = text(texts.set_condition.clone())
        .readable(kit)
        .key("heading")
        .font(kit.ty.ui_medium)
        .color(kit.c.text_base)
        .wrap();
    let inside = if fields.is_empty() && none {
        text(texts.condition_first.clone())
            .readable(kit)
            .key("first")
            .font(caption(kit))
            .color(kit.c.text_muted)
            .wrap()
    } else {
        let (reads, drafts, edits, sets) = (link.clone(), link.clone(), link.clone(), link.clone());
        ConditionEditor::new(
            draw.key("condition"),
            move |s: &S| {
                let chosen = (reads.get)(s).chosen.as_ref();
                let mut node = chosen.and_then(|id| (reads.design)(s).node(id));
                let conditions = node.as_mut().and_then(condition_of);
                conditions.cloned().unwrap_or_default()
            },
            move |s: &S| &(drafts.get)(s).condition,
            move |s: &mut S| &mut (edits.get_mut)(s).condition,
        )
        .label(texts.set_condition.clone())
        .fields(fields)
        .on_event(move |s: &mut S, event, tx| {
            let ConditionEvent::Changed { conditions, joins } = event;
            sets.set_condition(s, conditions, joins, tx);
        })
        .build(s, kit, &mut draw.layer.borrow_mut())
    };
    // What stands above comes and goes; with a key the field that the user types in stays.
    let out = col()
        .key(draw.key("condition-panel"))
        .w_full()
        .gap(measures(kit).space.related);
    Some(out.child(heading).child(inside))
}
