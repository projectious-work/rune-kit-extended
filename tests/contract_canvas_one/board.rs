//! A window with a canvas, what a user does on it, and the elements the tests draw.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Attachment, Canvas, Card, Element, Form, Head, Look, Note, Object, Outline, Slot, Words,
};
use rune_kit_extended::rune::{
    Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, PhysicalInput, Runtime, col, el,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasEvent, CanvasState, CanvasTool, CanvasView};
use rune_kit_extended::view::messages::{
    CanvasCreateMessages, CanvasLibraryMessages, CanvasLookMessages, CanvasMessages,
    CanvasNoteMessages, CanvasSlidesMessages, DateStyle,
};

use crate::support::{press_with, settle};

pub struct App {
    pub board: CanvasState,
    pub events: Vec<CanvasEvent>,
    pub size: (f32, f32),
    pub dark: bool,
    pub touch: bool,
    pub toolbar: bool,
    pub german: bool,
    /// The order of a day, where it is not that of the language.
    pub dates: Option<DateStyle>,
    /// What the host's own view in a slot has got.
    pub pressed: u32,
    pub dragged: u32,
}

impl App {
    pub fn kit(&self) -> Kit {
        let mut kit = Kit::neutral(self.dark).with_touch_controls(self.touch);
        if let Some(dates) = self.dates {
            kit = kit.with_ext(dates);
        }
        if !self.german {
            return kit;
        }
        kit.with_ext(DateStyle::german())
            .with_ext(CanvasMessages::german())
            .with_ext(CanvasCreateMessages::german())
            .with_ext(CanvasLibraryMessages::german())
            .with_ext(CanvasLookMessages::german())
            .with_ext(CanvasNoteMessages::german())
            .with_ext(CanvasSlidesMessages::german())
    }
}

fn slot(_: &App, slot: &Slot, size: [f32; 2], _: &Kit) -> El {
    let view = el().key("host-view").size(size[0], size[1]);
    if slot.kind == "drag" {
        view.on_drag(|s: &mut App, _, _| s.dragged += 1)
    } else {
        view.on_press(|s: &mut App| s.pressed += 1)
    }
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let kit = s.kit();
    let mut layer = Vec::new();
    let get: fn(&App) -> &CanvasState = |s| &s.board;
    let mut view = CanvasView::new("board", "Drawing", get, |s| &mut s.board)
        .on_event(|s, event, _| s.events.push(event))
        .slots(slot);
    if !s.toolbar {
        view = view.without_toolbar();
    }
    let board = view.build_in(s, &kit, &mut layer);
    col().size(s.size.0, s.size.1).child(board).children(layer)
}

pub struct Desk {
    pub rt: Runtime<App>,
    /// Where the origin of the drawing stands in the window, and the points of the window for one of it.
    origin: [f32; 2],
    scale: f32,
}

pub const WINDOW: (f32, f32) = (1000.0, 700.0);

impl Desk {
    /// A window that shows nothing but the drawing.
    pub fn open(canvas: &Canvas) -> Self {
        Self::open_with(canvas, |_| {})
    }

    pub fn open_with(canvas: &Canvas, change: impl Fn(&mut App)) -> Self {
        let start = || {
            let mut board = CanvasState::new(canvas.clone());
            board.set_snaps(false);
            board.set_grid(false);
            let mut app = App {
                board,
                events: Vec::new(),
                size: WINDOW,
                dark: false,
                touch: false,
                toolbar: false,
                german: false,
                dates: None,
                pressed: 0,
                dragged: 0,
            };
            change(&mut app);
            let size = app.size;
            let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
            settle(&mut rt);
            if canvas.is_empty() {
                // Nothing says where an empty drawing begins, so the tests look at one part of it.
                rt.state.board.show([0.0, 0.0, 700.0, 500.0]);
                settle(&mut rt);
            }
            rt
        };
        // A second window with the same drawing tells where its points stand, so that the first is untouched.
        let mut twin = Self {
            rt: start(),
            origin: [0.0; 2],
            scale: 1.0,
        };
        twin.rt.state.board.set_read_only(false);
        let ([x, y], scale) = twin.measure();
        Self {
            rt: start(),
            origin: [x, y],
            scale,
        }
    }

    pub fn board(&mut self) -> &mut CanvasState {
        &mut self.rt.state.board
    }

    pub fn canvas(&self) -> Canvas {
        self.rt.state.board.canvas().clone()
    }

    pub fn get(&self, name: &str) -> Element {
        self.rt
            .state
            .board
            .canvas()
            .get(&id(name))
            .unwrap_or_else(|| panic!("no {name}"))
            .clone()
    }

    pub fn last(&self) -> Element {
        self.rt
            .state
            .board
            .canvas()
            .elements()
            .next_back()
            .unwrap()
            .clone()
    }

    pub fn chosen(&self) -> Vec<Id> {
        self.rt.state.board.chosen().to_vec()
    }

    pub fn choose(&mut self, names: &[&str]) {
        self.rt.state.board.choose(ids(names));
        settle(&mut self.rt);
    }

    pub fn take(&mut self, tool: CanvasTool) {
        self.rt.state.board.set_tool(tool);
        settle(&mut self.rt);
    }

    /// Draws a rectangle between two places of the window (`CNV-040`), reads where its corners stand in
    /// the drawing and takes it back. So nothing but the contract says how both belong together.
    pub fn measure(&mut self) -> ([f32; 2], f32) {
        let (w, h) = self.rt.state.size;
        let (from, to) = ((w * 0.4, h * 0.4), (w * 0.6, h * 0.55));
        self.measure_between(from, to)
    }

    pub fn measure_between(&mut self, from: (f32, f32), to: (f32, f32)) -> ([f32; 2], f32) {
        let before = self.canvas();
        self.take(CanvasTool::Rectangle);
        self.drag_window(from, to);
        let drawn = self.canvas();
        let new = drawn
            .elements()
            .find(|e| before.get(&e.id).is_none())
            .expect("a drawn rectangle");
        let scale = (to.0 - from.0) / new.area[2];
        let origin = [from.0 - new.area[0] * scale, from.1 - new.area[1] * scale];
        assert!(self.rt.state.board.undo(), "the drawn rectangle is a step");
        self.take(CanvasTool::Select);
        (origin, scale)
    }

    pub fn measure_again(&mut self) {
        (self.origin, self.scale) = self.measure();
    }

    pub fn view_scale(&self) -> f32 {
        self.scale
    }

    pub fn to_window(&self, [x, y]: [f32; 2]) -> (f32, f32) {
        (
            self.origin[0] + x * self.scale,
            self.origin[1] + y * self.scale,
        )
    }

    /// The window holds these places of the drawing.
    pub fn shows(&self, area: [f32; 4]) -> bool {
        let (left, top) = self.to_window([area[0], area[1]]);
        let (right, bottom) = self.to_window([area[0] + area[2], area[1] + area[3]]);
        let (w, h) = self.rt.state.size;
        left >= -0.5 && top >= -0.5 && right <= w + 0.5 && bottom <= h + 0.5
    }

    pub fn hold(&mut self, mods: Mods) {
        self.rt.physical_input(PhysicalInput::Modifiers(mods));
        self.step();
    }

    fn step(&mut self) {
        self.rt.invalidate();
        self.rt.frame(1.0 / 60.0);
    }

    pub fn down(&mut self, at: [f32; 2]) {
        let (x, y) = self.to_window(at);
        self.rt.pointer_move(x, y);
        self.step();
        self.rt.pointer_down(x, y);
        self.step();
    }

    /// Moves the pointer in ten steps.
    pub fn glide(&mut self, from: [f32; 2], to: [f32; 2]) {
        for step in 1..=10_u8 {
            let part = f32::from(step) / 10.0;
            let at = [
                from[0] + (to[0] - from[0]) * part,
                from[1] + (to[1] - from[1]) * part,
            ];
            let (x, y) = self.to_window(at);
            self.rt.pointer_move(x, y);
            self.step();
        }
    }

    pub fn up(&mut self, at: [f32; 2]) {
        let (x, y) = self.to_window(at);
        self.rt.pointer_up(x, y);
        settle(&mut self.rt);
    }

    pub fn drag(&mut self, from: [f32; 2], to: [f32; 2]) {
        self.down(from);
        self.glide(from, to);
        self.up(to);
    }

    pub fn drag_holding(&mut self, mods: Mods, from: [f32; 2], to: [f32; 2]) {
        self.hold(mods);
        self.drag(from, to);
        self.hold(Mods::NONE);
    }

    fn drag_window(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.rt.pointer_move(from.0, from.1);
        self.step();
        self.rt.pointer_down(from.0, from.1);
        self.step();
        for step in 1..=10_u8 {
            let part = f32::from(step) / 10.0;
            self.rt.pointer_move(
                from.0 + (to.0 - from.0) * part,
                from.1 + (to.1 - from.1) * part,
            );
            self.step();
        }
        self.rt.pointer_up(to.0, to.1);
        settle(&mut self.rt);
    }

    /// One press, far enough in time from the next for it to be no double click.
    pub fn press(&mut self, at: [f32; 2]) {
        self.down(at);
        self.up(at);
    }

    pub fn double(&mut self, at: [f32; 2]) {
        let (x, y) = self.to_window(at);
        self.rt.pointer_move(x, y);
        self.step();
        for _ in 0..2 {
            self.rt.pointer_down(x, y);
            self.step();
            self.rt.pointer_up(x, y);
            self.step();
        }
        settle(&mut self.rt);
    }

    /// Gives the keys to the drawing by a press on the empty ground at its edge.
    pub fn focus(&mut self) {
        self.take(CanvasTool::Select);
        self.press_ground();
    }

    /// A press beside everything that stands on the canvas.
    pub fn press_ground(&mut self) {
        let (x, y) = (12.0, self.rt.state.size.1 - 12.0);
        self.rt.pointer_move(x, y);
        self.step();
        self.rt.pointer_down(x, y);
        self.step();
        self.rt.pointer_up(x, y);
        settle(&mut self.rt);
    }

    pub fn key(&mut self, key: Key) {
        press_with(&mut self.rt, key, Mods::NONE);
    }

    pub fn key_with(&mut self, key: Key, mods: Mods) {
        press_with(&mut self.rt, key, mods);
    }

    /// Ctrl (on a Mac the command key) with a letter.
    pub fn command(&mut self, letter: char) {
        press_with(&mut self.rt, Key::Command(letter), CTRL);
    }

    pub fn letter(&mut self, letter: &str) {
        self.rt.key(KeyEvent {
            key: Key::Text(letter.to_owned()),
            mods: Mods::NONE,
        });
        settle(&mut self.rt);
    }

    /// Everything on the screen whose name or text holds these words.
    pub fn with_words(&self, words: &str) -> Vec<ElementInfo> {
        let holds = |text: &Option<String>| text.as_deref().is_some_and(|t| t.contains(words));
        let all = self.rt.elements().into_iter();
        all.filter(|e| holds(&e.accessible_name) || holds(&e.label) || holds(&e.text))
            .collect()
    }

    pub fn press_control(&mut self, words: &str) {
        let all = self.with_words(words);
        let exact = all
            .iter()
            .find(|e| is_control(e) && e.accessible_name.as_deref() == Some(words));
        let found = exact
            .or_else(|| all.iter().find(|e| is_control(e)))
            .unwrap_or_else(|| {
                let seen: Vec<_> = all.iter().map(|e| (e.role, e.rect)).collect();
                panic!("no control {words:?}, only {seen:?}")
            });
        let (x, y) = middle(found.rect);
        self.rt.pointer_move(x, y);
        self.step();
        self.rt.pointer_down(x, y);
        self.step();
        self.rt.pointer_up(x, y);
        settle(&mut self.rt);
    }
}

/// Ctrl, which the system reports as the main modifier too.
pub const CTRL: Mods = Mods {
    shift: false,
    cmd: true,
    alt: false,
    ctrl: true,
    logo: false,
};

pub fn is_control(e: &ElementInfo) -> bool {
    let roles = [
        "button",
        "option",
        "menuitem",
        "tab",
        "row",
        "listitem",
        "treeitem",
        "radio",
        "gridcell",
        "link",
        "checkbox",
        "switch",
        "menuitemradio",
        "menuitemcheckbox",
        "cell",
    ];
    roles.contains(&e.role) && !e.disabled
}

pub fn middle([x, y, w, h]: [f32; 4]) -> (f32, f32) {
    (x + w / 2.0, y + h / 2.0)
}

pub fn id(name: &str) -> Id {
    Id::new(name)
}

pub fn ids(names: &[&str]) -> Vec<Id> {
    names.iter().map(|n| id(n)).collect()
}

pub fn shape(name: &str, area: [f32; 4]) -> Element {
    Element::new(id(name), Form::Rectangle, area)
}

/// A shape with an area, which a press anywhere within hits.
pub fn full(name: &str, area: [f32; 4]) -> Element {
    let mut shape = shape(name, area);
    shape.look.fill = Some(rune_kit_extended::model::canvas::CanvasColor::default());
    shape
}

pub fn labelled(name: &str, area: [f32; 4], text: &str) -> Element {
    let mut shape = full(name, area);
    shape.label = Some(Words::new(text));
    shape
}

pub fn outlined(name: &str, outline: Outline, area: [f32; 4]) -> Element {
    Element::new(id(name), Form::Shape(outline), area)
}

pub fn text(name: &str, area: [f32; 4], words: &str) -> Element {
    Element::new(id(name), Form::Text(Words::new(words)), area)
}

pub fn frame(name: &str, area: [f32; 4]) -> Element {
    Element::new(id(name), Form::Frame(name.to_owned()), area)
}

pub fn line(name: &str, points: &[[f32; 2]]) -> Element {
    Element::line(id(name), points, [Head::None, Head::None])
}

pub fn arrow(name: &str, points: &[[f32; 2]], from: Option<&str>, to: Option<&str>) -> Element {
    let mut arrow = Element::line(id(name), points, [Head::None, Head::Arrow]);
    connector(&mut arrow).ends = [from, to].map(|name| name.map(|n| hold(n, [0.5, 0.5], 4.0)));
    arrow
}

pub fn connector(e: &mut Element) -> &mut rune_kit_extended::model::canvas::Connector {
    match &mut e.form {
        Form::Line(line) => line,
        other => panic!("no line but {other:?}"),
    }
}

pub fn line_of(e: &Element) -> rune_kit_extended::model::canvas::Connector {
    connector(&mut e.clone()).clone()
}

pub fn hold(name: &str, at: [f32; 2], gap: f32) -> Attachment {
    Attachment {
        to: id(name),
        at,
        gap,
    }
}

pub fn object(name: &str, area: [f32; 4], object: Object) -> Element {
    Element::new(id(name), Form::Object(Box::new(object)), area)
}

pub fn note(name: &str, area: [f32; 4], words: &str) -> Element {
    object(name, area, Object::Note(Note::new(words)))
}

pub fn card(name: &str, area: [f32; 4], title: &str) -> Element {
    object(
        name,
        area,
        Object::Card(Card {
            title: title.to_owned(),
            ..Card::default()
        }),
    )
}

pub fn host_slot(name: &str, area: [f32; 4], kind: &str) -> Element {
    let slot = Slot {
        kind: kind.to_owned(),
        name: "Sales".to_owned(),
        data: String::new(),
    };
    object(name, area, Object::Slot(slot))
}

pub fn note_of(e: &Element) -> Note {
    match &e.form {
        Form::Object(object) => match object.as_ref() {
            Object::Note(note) => note.clone(),
            other => panic!("no note but {other:?}"),
        },
        other => panic!("no note but {other:?}"),
    }
}

pub fn card_of(e: &Element) -> Card {
    match &e.form {
        Form::Object(object) => match object.as_ref() {
            Object::Card(card) => card.clone(),
            other => panic!("no card but {other:?}"),
        },
        other => panic!("no card but {other:?}"),
    }
}

pub fn drawing(elements: impl IntoIterator<Item = Element>) -> Canvas {
    let mut canvas = Canvas::new();
    canvas.add_all(elements).unwrap();
    canvas
}

/// The words of an element, whatever it is.
pub fn words(e: &Element) -> String {
    match &e.form {
        Form::Object(object) => match object.as_ref() {
            Object::Note(note) => note.text.clone(),
            Object::Card(card) => format!("{}\n{}", card.title, card.text),
            other => format!("{other:?}"),
        },
        _ => e.words().map(|w| w.text.clone()).unwrap_or_default(),
    }
}

pub fn plain_look() -> Look {
    Look {
        hand: rune_kit_extended::model::canvas::Hand::Ruler,
        round: false,
        ..Look::default()
    }
}

pub fn near(a: f32, b: f32, by: f32) -> bool {
    (a - b).abs() <= by
}

#[track_caller]
pub fn assert_near(a: &[f32], b: &[f32], by: f32) {
    let same = a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(*a, *b, by));
    assert!(same, "{a:?} is not {b:?}");
}

#[track_caller]
pub fn assert_points(a: &[[f32; 2]], b: &[[f32; 2]], by: f32) {
    assert_near(a.as_flattened(), b.as_flattened(), by);
}

/// Whether a text is what a message with places in braces makes of its values.
pub fn fits(pattern: &str, text: &str) -> bool {
    let mut rest = text;
    for (at, part) in pattern.split('{').enumerate() {
        let fixed = if at == 0 {
            part
        } else {
            part.split_once('}').map_or(part, |(_, fixed)| fixed)
        };
        match rest.find(fixed) {
            Some(place) if at > 0 || place == 0 => rest = &rest[place + fixed.len()..],
            _ => return false,
        }
    }
    true
}

/// The way of a line in places of the drawing.
pub fn way_of(e: &Element) -> Vec<[f32; 2]> {
    let line = line_of(e);
    let (own, there) = (line.points[0], e.points()[0]);
    let by = [there[0] - own[0], there[1] - own[1]];
    let way = rune_kit_extended::model::canvas::way(&line);
    way.into_iter()
        .map(|[x, y]| [x + by[0], y + by[1]])
        .collect()
}
