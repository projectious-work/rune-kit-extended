//! `FormDesigner`: a form that a user puts together without code (`form-designer`).
//!
//! The host owns a [`FormDesign`] and what the designer shows of it, a [`FormDesignerState`]. Each
//! step of the user is a proposal, which the host applies with [`FormDesign::apply`] and keeps for
//! its undo.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{El, ScrollSpec, Tx, col, row};
use rune_kit::{Kit, SegmentedControl};

use crate::model::base::Id;
use crate::model::base::effort::{self, Room};
use crate::model::form::{
    AnsweredField, DesignChange, DesignKind, DesignPart, DesignPlace, DesignProblem, FormDesign,
};
use crate::view::messages::FormDesignerMessages;
use crate::view::patterns::ConditionEditorState;
use crate::view::tokens::{Measures, measures, segments};

mod canvas;
mod dialog;
mod link;
mod palette;
mod preview;
mod settings;
mod words;

use link::Link;
use preview::Preview;
use settings::Settings;

/// Below this width the settings stand under what is chosen, and the palette above the form.
const NARROW: f32 = 840.0;
/// The width of the palette beside the form.
const PALETTE: f32 = 184.0;
/// The width of the settings beside the form.
const SETTINGS: f32 = 304.0;

/// What the user did in a [`FormDesigner`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[allow(
    clippy::large_enum_variant,
    reason = "an event is handled at once and never stored"
)]
pub enum FormDesignerEvent {
    /// Proposes a change, which the host applies with [`FormDesign::apply`].
    #[non_exhaustive]
    Changed {
        /// The change.
        change: DesignChange,
        /// Whether it goes on with the change before it, as when the user types a name: one undo then
        /// takes back both. The host keeps the undo that it has.
        joins: bool,
        /// The fields with answers that it touches. Where answers lose their meaning, the user has
        /// said that they want it all the same.
        affected: Vec<AnsweredField>,
    },
    /// Chose something, or nothing.
    Chosen(Option<Id>),
    /// Turned the preview on or off.
    ShowsPreview(bool),
}

/// What the pointer carries.
#[derive(Clone, Debug, PartialEq)]
enum Held {
    /// A new field, or a new group without a kind.
    New(Option<DesignKind>),
    /// A field or group that is there.
    There(Id),
}

/// Where something that is carried would go.
#[derive(Clone, Debug, PartialEq)]
struct Aim {
    /// The key of the target that says so.
    by: String,
    /// The gap, counted with what is carried.
    to: DesignPlace,
}

/// What the designer says about the last step.
#[derive(Clone, Debug, PartialEq)]
enum Notice {
    /// Answers may break the new rule.
    Stricter(AnsweredField),
    /// There is no room for more.
    Full,
    /// The numbers of rows do not fit.
    Rows,
}

/// A change that waits for the user to confirm it.
#[derive(Clone, Debug)]
struct Pending {
    /// The design that the question is about. Once the host has another one, it is void.
    of: FormDesign,
    step: Step,
}

/// A change with what it does to answers and what comes after it.
#[derive(Clone, Debug)]
struct Step {
    change: DesignChange,
    affected: Vec<AnsweredField>,
    after: link::After,
}

/// What a [`FormDesigner`] shows of a design: what is chosen, what is open and what the user types.
/// The host owns it next to the [`FormDesign`].
#[derive(Debug)]
pub struct FormDesignerState {
    key: String,
    chosen: Option<Id>,
    held: Option<Held>,
    aim: Option<Aim>,
    /// The key of the open menu.
    menu: Option<String>,
    pending: Option<Pending>,
    notice: Option<Notice>,
    settings: Option<Settings>,
    /// What the user types in the condition of what is chosen.
    condition: ConditionEditorState,
    preview: Option<Preview>,
    shows_preview: bool,
    phone: bool,
    /// The setting that the user types in since the last change.
    typing: Option<Id>,
    /// The design as the last change leaves it, to notice changes of others.
    left: Option<FormDesign>,
}

impl FormDesignerState {
    /// The state of a designer whose elements have keys that begin with `key`.
    pub fn new(key: impl Into<String>) -> FormDesignerState {
        FormDesignerState {
            key: key.into(),
            chosen: None,
            held: None,
            aim: None,
            menu: None,
            pending: None,
            notice: None,
            settings: None,
            condition: ConditionEditorState::default(),
            preview: None,
            shows_preview: false,
            phone: false,
            typing: None,
            left: None,
        }
    }

    /// The page, section, group or field whose settings show; `None` is the form itself.
    pub fn chosen(&self) -> Option<&Id> {
        self.chosen.as_ref()
    }

    /// Shows the settings of something, or those of the form.
    pub fn choose(&mut self, chosen: Option<Id>) {
        if self.chosen != chosen {
            (self.chosen, self.notice, self.typing) = (chosen, None, None);
            self.condition = ConditionEditorState::default();
        }
    }

    /// Whether the preview shows in place of the design.
    pub fn shows_preview(&self) -> bool {
        self.shows_preview
    }

    /// Shows the preview or the design.
    pub fn show_preview(&mut self, on: bool) {
        self.shows_preview = on;
        self.menu = None;
    }

    fn key(&self, part: &str) -> String {
        format!("{}/{part}", self.key)
    }
}

/// A form to put together: a palette of fields, the form as an outline, the settings of what is
/// chosen, and the real form as a preview. Everything works by pointer and by keyboard.
///
/// Give it a height: its parts scroll in it. Without one it is as high as the form.
///
/// ```
/// # use rune_kit_extended::model::form::{DesignChange, FormDesign};
/// # use rune_kit_extended::view::patterns::{
/// #     FormDesigner, FormDesignerEvent, FormDesignerState,
/// # };
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     design: FormDesign,
///     designer: FormDesignerState,
///     undo: Vec<DesignChange>,
/// }
/// let app = App {
///     design: FormDesign::empty("Registration"),
///     designer: FormDesignerState::new("designer"),
///     undo: Vec::new(),
/// };
/// let element = FormDesigner::new(
///     |app: &App| &app.designer,
///     |app: &mut App| &mut app.designer,
///     |app: &App| &app.design,
/// )
/// .on_event(|app, event, _| {
///     if let FormDesignerEvent::Changed { change, joins, .. } = event
///         && let Ok(undo) = app.design.apply(change)
///         && !joins
///     {
///         app.undo.push(undo);
///     }
/// })
/// .build(&app, &Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct FormDesigner<S> {
    get: Rc<dyn Fn(&S) -> &FormDesignerState>,
    get_mut: Rc<dyn Fn(&mut S) -> &mut FormDesignerState>,
    design: Rc<dyn Fn(&S) -> &FormDesign>,
    answers: Option<link::Answers<S>>,
    emit: Option<link::Emit<S>>,
}

/// What building the designer needs.
struct Draw<'a> {
    state: &'a FormDesignerState,
    design: &'a FormDesign,
    answers: Option<&'a BTreeMap<Id, usize>>,
    problems: Vec<DesignProblem>,
    /// How many fields each group has, because every line asks.
    groups: BTreeMap<&'a Id, usize>,
    /// Shared with what draws a field that the pointer carries.
    kit: Rc<Kit>,
    texts: Rc<FormDesignerMessages>,
    room: Room,
    /// What is chosen, if it is still there.
    chosen: Option<Id>,
    narrow: bool,
    /// The settings, until they are put in their place.
    settings: RefCell<Option<El>>,
    layer: RefCell<Vec<El>>,
}

impl Draw<'_> {
    fn key(&self, part: &str) -> String {
        self.state.key(part)
    }

    /// A name to show, or what stands for a missing one.
    fn name(&self, label: &str, missing: &str) -> String {
        if label.trim().is_empty() {
            return missing.to_owned();
        }
        self.room.text(effort::name(label).into_owned())
    }

    /// How many parts a section or group holds.
    fn held_by(&self, id: &Id) -> usize {
        self.groups.get(id).copied().unwrap_or_else(|| {
            let section = self.design.sections().find(|section| section.id == *id);
            section.map_or(0, |section| section.parts.len())
        })
    }

    fn answers_of(&self, id: &Id) -> usize {
        let count = self.answers.and_then(|all| all.get(id));
        count.copied().unwrap_or(0)
    }
}

impl<S: 'static> FormDesigner<S> {
    /// The designer whose state and design these functions find.
    pub fn new(
        get: impl Fn(&S) -> &FormDesignerState + 'static,
        get_mut: impl Fn(&mut S) -> &mut FormDesignerState + 'static,
        design: impl Fn(&S) -> &FormDesign + 'static,
    ) -> FormDesigner<S> {
        FormDesigner {
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            design: Rc::new(design),
            answers: None,
            emit: None,
        }
    }

    /// Says how many answers each field has already, by its identity. The designer then warns before
    /// a change that costs answers.
    pub fn answers(mut self, answers: impl Fn(&S) -> &BTreeMap<Id, usize> + 'static) -> Self {
        self.answers = Some(Rc::new(answers));
        self
    }

    /// Reports what the user does.
    pub fn on_event(
        mut self,
        handler: impl Fn(&mut S, FormDesignerEvent, &mut Tx) + 'static,
    ) -> Self {
        self.emit = Some(Rc::new(handler));
        self
    }

    /// The element. Menus, lists and questions stand in it, so a part of the page that scrolls or
    /// clips may cut them off; [`FormDesigner::build_in`] avoids that.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let designer = self.build_in(s, kit, &mut layer);
        designer.children(layer)
    }

    /// The element, with menus, lists and questions in `layer`, which the host puts over its window
    /// with `rune_kit::root`.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let texts = Rc::new(kit.ext::<FormDesignerMessages>().into_owned());
        let link = Link {
            get: self.get,
            get_mut: self.get_mut,
            design: self.design,
            answers: self.answers,
            emit: self.emit,
            texts: Rc::clone(&texts),
            touch: kit.touch_controls(),
        };
        let (state, design) = ((link.get)(s), (link.design)(s));
        let width = rune::memo::layout_size(&state.key).map_or(0.0, |[width, _]| width);
        let chosen = state
            .chosen
            .clone()
            .filter(|id| design.place_of(id).is_some());
        let draw = Draw {
            state,
            design,
            answers: link.answers.as_ref().map(|answers| answers(s)),
            problems: design.problems(),
            groups: design
                .parts()
                .filter_map(|part| match part {
                    DesignPart::Group(group) => Some((&group.id, group.fields.len())),
                    DesignPart::Field(_) => None,
                })
                .collect(),
            kit: Rc::new(kit.clone()),
            texts,
            room: Room::new(),
            chosen,
            narrow: width > 0.0 && width < NARROW,
            settings: RefCell::default(),
            layer: RefCell::default(),
        };
        if !state.shows_preview {
            let settings = settings::view(&link, &draw, s);
            draw.settings.replace(Some(settings));
        }
        let space = measures(kit).space;
        let mut root = col()
            .key(state.key.clone())
            .role("group")
            .label(draw.texts.name.clone())
            .w_full()
            .h_full()
            .min_h(0.0)
            .gap(space.group)
            .child(modes(&link, &draw));
        root = if state.shows_preview {
            root.child(preview::view(&link, &draw))
        } else if draw.narrow {
            root.child(stacked(&link, &draw))
        } else {
            root.child(beside(&link, &draw))
        };
        dialog::ask(&link, &draw);
        layer.append(&mut draw.layer.take());
        root
    }
}

/// The choice between the design and the preview, and of the width of the preview.
fn modes<S: 'static>(link: &Link<S>, draw: &Draw<'_>) -> El {
    let (kit, texts, state) = (&draw.kit, &draw.texts, draw.state);
    let shows = link.clone();
    let mode = SegmentedControl::new(
        &[&texts.design, &texts.preview],
        Some(usize::from(state.shows_preview)),
    )
    .key(draw.key("mode"))
    .label(texts.mode.clone())
    .on_pick(move |s: &mut S, at, tx| {
        (shows.get_mut)(s).show_preview(at == 1);
        shows.send(s, FormDesignerEvent::ShowsPreview(at == 1), tx);
    });
    let bar = row()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(measures(kit).space.related)
        .child(mode.build(&segments(kit)));
    if !state.shows_preview {
        return bar;
    }
    let sizes = link.clone();
    let width = SegmentedControl::new(
        &[&texts.width_full, &texts.width_phone],
        Some(usize::from(state.phone)),
    )
    .key(draw.key("width"))
    .label(texts.width.clone())
    .on_pick(move |s: &mut S, at, _| (sizes.get_mut)(s).phone = at == 1);
    bar.child(width.build(&segments(kit)))
}

/// The palette, the form and the settings beside each other.
fn beside<S: 'static>(link: &Link<S>, draw: &Draw<'_>) -> El {
    let (space, ring) = (measures(&draw.kit).space, measures(&draw.kit).ring());
    // A pane clips, so the edges of what it holds need room in it.
    let pane = |part: &str, inside: El| {
        col()
            .key(draw.key(part))
            .h_full()
            .min_h(0.0)
            .mx(-ring)
            .px(ring)
            .scroll(ScrollSpec::default())
            .child(col().w_full().py(ring).child(inside.w_full()))
    };
    row()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .items_start()
        .gap(space.group)
        .child(pane("palette-pane", palette::view(link, draw)).w(PALETTE + 2.0 * ring))
        .child(pane("form-pane", canvas::view(link, draw)).w(0.0).grow(1.0))
        .children(
            draw.settings
                .take()
                .map(|settings| pane("settings-pane", settings).w(SETTINGS + 2.0 * ring)),
        )
}

/// The same under each other, where there is no room beside.
fn stacked<S: 'static>(link: &Link<S>, draw: &Draw<'_>) -> El {
    let (space, ring) = (measures(&draw.kit).space, measures(&draw.kit).ring());
    let all = col()
        .w_full()
        .gap(space.group)
        .child(palette::view(link, draw));
    col()
        .key(draw.key("form-pane"))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(Measures::reach_out(
            all.child(canvas::view(link, draw)).py(ring),
            ring,
        ))
}

#[cfg(feature = "stories")]
pub(in crate::view) fn story_designer(kit: &Kit) -> El {
    use crate::model::form::{DesignField, DesignPage, DesignSection};

    struct Page(FormDesign, FormDesignerState);
    let who = DesignSection::new(
        "who",
        "About you",
        vec![
            DesignField::new("name", "Your name", DesignKind::Text)
                .required()
                .into(),
            DesignField::new("day", "Arrival", DesignKind::Date).into(),
        ],
    );
    let pages = vec![DesignPage::new("first", "", vec![who])];
    let Ok(design) = FormDesign::new("Registration", pages) else {
        return col();
    };
    let mut state = FormDesignerState::new("story-designer");
    state.choose(Some(Id::new("name")));
    let page = Page(design, state);
    FormDesigner::new(|p: &Page| &p.1, |p: &mut Page| &mut p.1, |p: &Page| &p.0)
        .build(&page, kit)
        .inert()
}
