//! The page `whiteboard`: a team looks back on two weeks and plans the next two, with notes, a board of
//! tasks, a table and a mind map on one canvas.

use rune::{El, Tx};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, Element, FieldKind, Form, Hatch, Hue, Layout, Look, Mind, MindFlow, Note,
    NoteReaction, Object, ReactionSign, RecordChoice, RecordField, RecordValue, Records, Table,
    TextAlign, Topic, Words, day_of,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasEvent, CanvasState, CanvasView};

use super::{Gallery, export, layout};

/// The side of a note.
const NOTE: f32 = 170.0;
/// The room between two things.
const GAP: f32 = 20.0;

/// A column of the look back: its heading, its color, and its notes with who agrees.
type Column = (&'static str, Hue, [(&'static str, u32); 4]);

const COLUMNS: [Column; 3] = [
    (
        "Went well",
        Hue::Green,
        [
            ("The new search is fast", 4),
            ("Pairing on hard parts", 2),
            ("Short meetings", 0),
            ("Fewer bugs than before", 1),
        ],
    ),
    (
        "Slowed us down",
        Hue::Red,
        [
            ("Tests take 20 minutes", 5),
            ("Unclear who decides", 2),
            ("Two people were ill", 0),
            ("Late feedback on texts", 1),
        ],
    ),
    (
        "We try next",
        Hue::Yellow,
        [
            ("Run tests side by side", 5),
            ("One owner for each task", 3),
            ("Show texts on Tuesday", 1),
            ("A day without meetings", 2),
        ],
    ),
];

/// The tasks: name, state, person and the last day in March 2026.
const TASKS: [(&str, &str, &str, u8); 7] = [
    ("Split the test run", "doing", "Mara Lind", 6),
    ("Name an owner per task", "done", "Jonas Weber", 3),
    ("Search in archived orders", "doing", "Aylin Kaya", 11),
    ("New texts for returns", "review", "Tom Berger", 5),
    ("Labels for parcels abroad", "open", "Mara Lind", 13),
    ("Shorter address form", "open", "Aylin Kaya", 12),
    ("Remove the old export", "open", "Jonas Weber", 13),
];

/// The day that the page takes as today.
fn today() -> Option<i64> {
    day_of(2026, 3, 5)
}

fn colored(mut element: Element, color: Hue) -> Element {
    element.look = Look {
        ink: CanvasColor::Named(Hue::Ink),
        fill: Some(CanvasColor::Named(color)),
        hatch: Hatch::Solid,
        ..Look::default()
    };
    element
}

fn heading(id: &str, area: [f32; 4], words: &str) -> Element {
    let words = Words {
        size: 28.0,
        align: TextAlign::Left,
        ..Words::new(words)
    };
    Element::new(Id::new(id), Form::Text(words), area)
}

/// The notes of the look back, under their headings.
fn notes() -> impl Iterator<Item = Element> {
    COLUMNS.iter().enumerate().flat_map(|(i, column)| {
        let (title, color, notes) = column;
        let left = i as f32 * (2.0 * NOTE + 3.0 * GAP);
        let head = heading(
            &format!("heading-{i}"),
            [left, 0.0, 2.0 * NOTE, 35.0],
            title,
        );
        let notes = notes.iter().enumerate().map(move |(n, (text, agree))| {
            let mut note = Note::new(*text);
            if *agree > 0 {
                note.reactions.push(NoteReaction {
                    sign: ReactionSign::Agree,
                    count: *agree,
                    mine: n == 0,
                });
            }
            let at = [
                left + (n % 2) as f32 * (NOTE + GAP),
                55.0 + (n / 2) as f32 * (NOTE + GAP),
            ];
            let form = Form::Object(Box::new(Object::Note(note)));
            let id = Id::new(format!("note-{i}-{n}"));
            colored(Element::new(id, form, [at[0], at[1], NOTE, NOTE]), *color)
        });
        std::iter::once(head).chain(notes)
    })
}

fn tasks() -> Result<Records, ModelError> {
    let states = vec![
        RecordChoice::new("open", "To do", Hue::Gray),
        RecordChoice::new("doing", "In progress", Hue::Blue),
        RecordChoice::new("review", "In review", Hue::Violet),
        RecordChoice::new("done", "Done", Hue::Green),
    ];
    let mut list = Records::new(
        "The next two weeks",
        vec![
            RecordField::new("task", "Task", FieldKind::Text),
            RecordField::new("state", "State", FieldKind::Choice(states)),
            RecordField::new("person", "Person", FieldKind::Person),
            RecordField::new("due", "Due", FieldKind::Date),
        ],
    )?;
    for (name, state, person, day) in TASKS {
        let task = list.add(name, None)?;
        let state = RecordValue::Choice(Id::new(state));
        list.set(&task, &Id::new("state"), Some(state))?;
        let person = RecordValue::Person(person.into());
        list.set(&task, &Id::new("person"), Some(person))?;
        let due = day_of(2026, 3, day).map(RecordValue::Date);
        list.set(&task, &Id::new("due"), due)?;
    }
    list.layout = Layout::Columns;
    Ok(list)
}

/// Ways to faster tests, compared.
fn choices() -> Result<Table, ModelError> {
    let rows = [
        ["Way to faster tests", "Gain", "Effort"],
        ["Run them side by side", "14 min", "2 days"],
        ["Only what changed", "11 min", "5 days"],
        ["A larger computer", "6 min", "1 day"],
    ];
    Table::of_texts(rows)
}

fn ideas() -> Mind {
    let topic = |text: &str, below: &[&str]| Topic {
        topics: below.iter().map(|text| Topic::new(*text)).collect(),
        ..Topic::new(text)
    };
    let root = Topic {
        topics: vec![
            topic("Tests", &["Side by side", "Fewer slow ones"]),
            topic("Texts", &["Review on Tuesday", "One word list"]),
            topic("Meetings", &["None on Thursday"]),
        ],
        ..Topic::new("Work with less waiting")
    };
    Mind {
        flow: MindFlow::Right,
        ..Mind::new(root)
    }
}

fn drawing() -> Result<Canvas, ModelError> {
    let object = |id: &str, object: Object, area: [f32; 4]| {
        Element::new(Id::new(id), Form::Object(Box::new(object)), area)
    };
    let mut canvas = Canvas::new();
    let frame = |id: &str, title: &str, area: [f32; 4]| {
        Element::new(Id::new(id), Form::Frame(title.into()), area)
    };
    canvas.add_all([
        frame("back", "Looking back", [-40.0, -40.0, 1_240.0, 510.0]),
        frame("ahead", "Looking ahead", [-40.0, 540.0, 1_240.0, 540.0]),
        frame("how", "How we get there", [1_260.0, -40.0, 720.0, 1_120.0]),
    ])?;
    let notes: Vec<Element> = notes().collect();
    let held: Vec<Id> = notes.iter().map(|note| note.id.clone()).collect();
    canvas.add_all(notes)?;
    canvas.change(&held, |element| element.frame = Some(Id::new("back")));
    let table = choices()?;
    let [wide, high] = table.extent();
    canvas.add_all([
        object(
            "tasks",
            Object::Records(tasks()?),
            [0.0, 580.0, 1_160.0, 460.0],
        ),
        heading("ideas-title", [1_300.0, 0.0, 400.0, 35.0], "Ideas"),
        object(
            "ideas",
            Object::Mind(ideas()),
            [1_300.0, 60.0, 640.0, 420.0],
        ),
        heading(
            "ways-title",
            [1_300.0, 580.0, 400.0, 35.0],
            "What helps most",
        ),
        object("ways", Object::Table(table), [1_300.0, 640.0, wide, high]),
    ])?;
    canvas.change(&[Id::new("tasks")], |element| {
        element.frame = Some(Id::new("ahead"));
    });
    let side = ["ideas-title", "ideas", "ways-title", "ways"].map(Id::new);
    canvas.change(&side, |element| element.frame = Some(Id::new("how")));
    Ok(canvas)
}

/// The state of the page.
pub struct Whiteboard {
    state: CanvasState,
}

impl Whiteboard {
    /// The page as it is first shown.
    pub fn new() -> Whiteboard {
        Whiteboard {
            state: CanvasState::new(drawing().unwrap_or_default()),
        }
    }

    #[allow(dead_code)] // Used by the tests.
    pub(super) fn state_mut(&mut self) -> &mut CanvasState {
        &mut self.state
    }
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let view = CanvasView::new(
        "whiteboard",
        "Looking back and ahead",
        |s: &Gallery| &s.whiteboard.state,
        |s: &mut Gallery| &mut s.whiteboard.state,
    )
    .today(today())
    // An application saves after a change, and gives it to the others.
    .on_event(|_: &mut Gallery, _: CanvasEvent, _: &mut Tx| {});
    let view = view.build_in(state, k, &mut state.standard.layers.borrow_mut());
    let view = export::on(state, k, "whiteboard", |g| &g.whiteboard.state, view);
    layout::work(k, None, layout::panel(k, view), None)
}
