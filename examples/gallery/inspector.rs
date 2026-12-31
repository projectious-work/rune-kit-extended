//! The example "Property inspector" of the page `properties`: the settings of the parts of a made-up poster.
//! The gallery is the host: it applies each change and keeps it, so that the user can undo it.

use rune::{El, col, row};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::form::{
    ChoiceOption, FieldKind, FieldValue, PropertyChange, PropertyGroup, PropertyObject,
    PropertySheet, Rule, Setting,
};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::patterns::{
    PropertyInspector, PropertyInspectorEvent, PropertyInspectorState,
};

use super::patterns::{button, buttons, note, section, words};
use super::{Gallery, space};

/// The inspector scrolls within this height, as it does in a side panel.
const HEIGHT: f32 = 460.0;
const WIDTH: f32 = 520.0;
/// The parts a user can select: the key, the name and the places in [`Inspector::parts`].
const SELECTIONS: [(&str, &str, &[usize]); 4] = [
    ("title", "Title", &[0]),
    ("logo", "Logo", &[1]),
    ("both", "Both", &[0, 1]),
    ("none", "None", &[]),
];

/// The state of the section.
pub struct Inspector {
    /// Every part of the poster with its values.
    parts: Vec<PropertyObject>,
    selected: usize,
    /// The settings of the selected parts.
    sheet: PropertySheet,
    view: PropertyInspectorState,
    done: Vec<PropertyChange>,
    said: String,
}

fn text(value: &str) -> FieldValue {
    FieldValue::Text(value.into())
}

fn chosen(id: &str) -> FieldValue {
    FieldValue::Choice(Some(Id::new(id)))
}

fn settings() -> Result<PropertySheet, ModelError> {
    let option = |id: &str, label: &str| ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    };
    let sides = FieldKind::Choice(vec![
        option("left", "Left"),
        option("center", "Center"),
        option("right", "Right"),
    ]);
    let general = vec![
        Setting::new("name", "Name", FieldKind::Text)
            .rule(Rule::Required)
            .rule(Rule::MaxLength(12))
            .help("At most 12 characters.")
            .into(),
        Setting::new("visible", "Visible", FieldKind::Flag)
            .default(FieldValue::Flag(true))
            .into(),
    ];
    let size = vec![
        Setting::new("width", "Width", FieldKind::Text)
            .default(text("120"))
            .into(),
        Setting::new("height", "Height", FieldKind::Text)
            .default(text("40"))
            .into(),
        Setting::new("unit", "Unit", FieldKind::Text)
            .default(text("mm"))
            .read_only()
            .into(),
    ];
    let layout = vec![
        PropertyGroup::new("size", "Size", size).into(),
        Setting::new("align", "Alignment", sides)
            .default(chosen("left"))
            .into(),
    ];
    PropertySheet::new(vec![
        PropertyGroup::new("general", "General", general).into(),
        PropertyGroup::new("layout", "Layout", layout).into(),
    ])
}

impl Inspector {
    /// The section with both parts selected; without settings if those above contradict each other.
    pub fn new() -> Inspector {
        let parts = vec![
            PropertyObject::new("title")
                .value("name", text("Title"))
                .value("width", text("180"))
                .value("align", chosen("center")),
            PropertyObject::new("logo")
                .value("name", text("Logo"))
                .value("visible", FieldValue::Flag(false)),
        ];
        let mut out = Inspector {
            parts,
            selected: 0,
            sheet: settings().unwrap_or_default(),
            view: PropertyInspectorState::new("pat/inspector"),
            done: Vec::new(),
            said: "Nothing changed yet".into(),
        };
        out.select(2);
        out
    }

    fn select(&mut self, at: usize) {
        let Some((_, _, places)) = SELECTIONS.get(at) else {
            return;
        };
        let objects = places.iter().filter_map(|i| self.parts.get(*i)).cloned();
        if self.sheet.set_objects(objects.collect()).is_ok() {
            self.selected = at;
        }
    }

    /// Applies a change to the selected parts and to the poster.
    fn apply(&mut self, change: &PropertyChange) {
        self.sheet.apply(change);
        for object in self.sheet.objects() {
            if let Some(part) = self.parts.iter_mut().find(|p| p.id == object.id) {
                part.clone_from(object);
            }
        }
    }

    fn event(&mut self, event: PropertyInspectorEvent) {
        match event {
            PropertyInspectorEvent::Changed(change) => {
                self.apply(&change);
                self.said = format!("Values changed: {}", change.changes.len());
                self.done.push(change);
            }
            PropertyInspectorEvent::Folded { .. } | PropertyInspectorEvent::Searched(_) => {}
        }
    }

    /// Takes the last change back, also from parts that are not selected any more.
    fn undo(&mut self) {
        let Some(change) = self.done.pop() else {
            return;
        };
        let selected = self.selected;
        if self.sheet.set_objects(self.parts.clone()).is_ok() {
            self.apply(&change.inverse());
        }
        self.select(selected);
        self.said = "Last change undone".into();
    }
}

/// The section.
pub fn view(state: &Gallery, k: &Kit) -> El {
    let shown = &state.patterns.inspector;
    let titles = SELECTIONS.map(|s| s.1);
    let mut control = SegmentedControl::new(&titles, Some(shown.selected))
        .label("Selected parts")
        .key("pat/parts")
        .fit();
    for (i, (id, ..)) in SELECTIONS.iter().enumerate() {
        control = control.segment_key(i, format!("pat/parts/{id}"));
    }
    let control = control
        .on_pick(|s: &mut Gallery, i, _| s.patterns.inspector.select(i))
        .build(k);
    let control = row().max_w_full().child(control);
    let panel = PropertyInspector::new(
        |s: &Gallery| &s.patterns.inspector.view,
        |s: &mut Gallery| &mut s.patterns.inspector.view,
        |s: &Gallery| &s.patterns.inspector.sheet,
    )
    .on_event(|s: &mut Gallery, event, _| s.patterns.inspector.event(event))
    .build(state, k);
    let frame = col()
        .key("pat/inspector/box")
        .self_stretch()
        .max_w(WIDTH)
        .h(HEIGHT)
        .padding(space::of(k).panel)
        .radius(k.radius.lg)
        .border(1.0, k.c.border_base)
        .child(panel);
    let mut children = vec![
        words(
            k,
            "The parts of a made-up poster. A dot marks a value that is not the default.",
        ),
        control,
        frame,
    ];
    if !shown.done.is_empty() {
        children.push(buttons(
            k,
            [button(k, "pat/inspector-undo", "Undo last change", |s| {
                s.patterns.inspector.undo()
            })],
        ));
    }
    children.push(note(k, "pat/inspector-said", &shown.said));
    section(k, children)
}
