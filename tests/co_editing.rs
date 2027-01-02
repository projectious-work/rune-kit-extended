//! Working together (`co-editing`): each component shows who else is where, by sight and in words.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "data-grid",
    feature = "node-editor",
    feature = "scheduling",
    feature = "viewers",
    feature = "workbench"
))]

#[path = "support/window.rs"]
mod window;

use rune_kit_extended::model::base::{Id, Loadable, People, Person, Presence, Spot};
use rune_kit_extended::model::form::{
    FieldKind, FieldSpec, FormState, PropertyGroup, PropertyObject, PropertySheet, Setting,
};
use rune_kit_extended::model::graph::{
    Flow, FlowHistory, FlowKind, FlowLink, FlowNode, FlowPort, PortRef,
};
use rune_kit_extended::model::grid::{
    CellValue, ColumnSpec, Editor, PivotAggregate, PivotLayout, PivotPlace, RowSource,
};
use rune_kit_extended::model::plan::{Plan, Task};
use rune_kit_extended::model::schedule::{Appointment, Bookable, Schedule, When};
use rune_kit_extended::model::time::{Date, Instant, Zone};
use rune_kit_extended::model::viewers::FileEntry;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col, row, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::files::{FileManager, FileManagerState};
use rune_kit_extended::view::graph::{NodeEditorState, NodeEditorView};
use rune_kit_extended::view::grid::{DataGrid, DataGridState, PivotFields, PivotState};
use rune_kit_extended::view::patterns::{
    Board, BoardCard, BoardColumn, BoardState, Crumb, Form, FormEdits, KanbanBoard, PeopleBar,
    PeopleEvent, PropertyInspector, PropertyInspectorState, attended,
};
use rune_kit_extended::view::planning::{GanttState, GanttView};
use rune_kit_extended::view::schedule::{BookingState, BookingView, ScheduleState, ScheduleView};
use rune_kit_extended::view::workbench::{Dashboard, DashboardLayout, DashboardState};
use window::{click, has, names, nodes, press, save, settle};

const SIZE: (f32, f32) = (960.0, 560.0);

fn id(text: &str) -> Id {
    Id::new(text)
}

struct Rows(Vec<(Id, [CellValue; 3])>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = ["city", "count", "note"]
            .iter()
            .position(|c| *c == column.as_str());
        self.0[row].1[at.unwrap()].clone()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Scene {
    Board,
    Grid,
    Form,
    Inspector,
    Gantt,
    Calendar,
    Bookings,
    Nodes,
    Dashboard,
    Files,
    Pivot,
    Other,
}

const SCENES: [Scene; 12] = [
    Scene::Board,
    Scene::Grid,
    Scene::Form,
    Scene::Inspector,
    Scene::Gantt,
    Scene::Calendar,
    Scene::Bookings,
    Scene::Nodes,
    Scene::Dashboard,
    Scene::Files,
    Scene::Pivot,
    Scene::Other,
];

struct App {
    scene: Scene,
    kit: Kit,
    size: (f32, f32),
    open: bool,
    chosen: Option<Id>,
    presence: Presence,
    board: BoardState,
    rows: Rows,
    grid: DataGridState,
    form: FormState,
    edits: FormEdits,
    sheet: PropertySheet,
    inspector: PropertyInspectorState,
    gantt: GanttState,
    calendar: ScheduleState,
    bookings: BookingState,
    nodes: NodeEditorState,
    dashboard: DashboardState,
    files: FileManagerState,
    pivot: PivotState,
}

impl App {
    /// The presence of what shows.
    fn at(&mut self) -> &mut Presence {
        match self.scene {
            Scene::Board => self.board.presence_mut(),
            Scene::Grid => self.grid.presence_mut(),
            Scene::Form => self.edits.presence_mut(),
            Scene::Inspector => self.inspector.presence_mut(),
            Scene::Gantt => self.gantt.presence_mut(),
            Scene::Calendar => self.calendar.presence_mut(),
            Scene::Bookings => self.bookings.presence_mut(),
            Scene::Nodes => self.nodes.presence_mut(),
            Scene::Dashboard => self.dashboard.presence_mut(),
            Scene::Files => self.files.presence_mut(),
            Scene::Pivot => self.pivot.presence_mut(),
            Scene::Other => &mut self.presence,
        }
    }

    fn shown(&self) -> &Presence {
        match self.scene {
            Scene::Board => self.board.presence(),
            Scene::Grid => self.grid.presence(),
            Scene::Form => self.edits.presence(),
            Scene::Inspector => self.inspector.presence(),
            Scene::Gantt => self.gantt.presence(),
            Scene::Calendar => self.calendar.presence(),
            Scene::Bookings => self.bookings.presence(),
            Scene::Nodes => self.nodes.presence(),
            Scene::Dashboard => self.dashboard.presence(),
            Scene::Files => self.files.presence(),
            Scene::Pivot => self.pivot.presence(),
            Scene::Other => &self.presence,
        }
    }
}

/// The user, one with an account and two who chose a name.
fn people() -> People {
    let all = [
        ("mira", "Mira Vale"),
        ("ann", "Ann Berg"),
        ("heron", "Blue Heron"),
        ("theo", "Theo Brandt"),
    ];
    // The host gives out the colors, so that no two look the same.
    let all = all.into_iter().enumerate();
    let all = all.map(|(at, (key, name))| Person::new(id(key), name).tinted(at));
    People::new(id("mira"), all.collect()).unwrap()
}

/// Ann changes the first one, the heron looks at it too, and Theo is at the second.
fn spots(scene: Scene) -> [Spot; 3] {
    let two = |a: &str, b: &str| [Spot::at(id(a)), Spot::at(id(a)), Spot::at(id(b))];
    let [ann, heron, theo] = match scene {
        Scene::Board => two("guide", "login"),
        Scene::Grid => {
            let [a, b, c] = two("r1", "r3");
            [
                a.in_part(id("city")),
                b.in_part(id("city")),
                c.in_part(id("count")),
            ]
        }
        Scene::Form => two("name", "mail"),
        Scene::Inspector => two("title", "width"),
        Scene::Gantt => two("draft", "build"),
        Scene::Calendar | Scene::Bookings => two("review", "call"),
        Scene::Nodes => two("orders", "open"),
        Scene::Dashboard => two("chart", "plan"),
        Scene::Files => two("offer", "plans"),
        Scene::Pivot => two("city", "note"),
        Scene::Other => two("logo", "logo"),
    };
    [ann.writing(true), heron, theo]
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = &app.kit;
    let mut layer = Vec::new();
    let bar = PeopleBar::new("people", app.shown())
        .open(app.open)
        .narrow(app.size.0 < 500.0)
        .on_event(|a: &mut App, event, _| match event {
            PeopleEvent::Opened(open) => a.open = open,
            PeopleEvent::Hidden(hidden) => a.at().set_hidden(hidden),
            PeopleEvent::Chosen(person) => a.chosen = Some(person),
            _ => {}
        })
        .build(kit, &mut layer);
    let element = match app.scene {
        Scene::Board => KanbanBoard::new(|a: &App| &a.board, |a: &mut App| &mut a.board)
            .editable(true)
            .build(app, kit),
        Scene::Grid => DataGrid::new(
            "Orders",
            |a: &App| &a.grid,
            |a: &mut App| &mut a.grid,
            |a: &App| &a.rows,
        )
        .cards(app.size.0 < 500.0)
        .build(app, kit),
        Scene::Form => Form::new("form", &app.form, &app.edits)
            .on_event(
                |a: &mut App| &mut a.edits,
                |a, event, _| {
                    let _ = a.form.apply(event);
                },
            )
            .build(kit),
        Scene::Inspector => PropertyInspector::new(
            |a: &App| &a.inspector,
            |a: &mut App| &mut a.inspector,
            |a: &App| &a.sheet,
        )
        .build(app, kit),
        Scene::Gantt => GanttView::new("Plan", |a: &App| &a.gantt, |a: &mut App| &mut a.gantt)
            .editable(true)
            .build(app, kit),
        Scene::Calendar => ScheduleView::new(
            "Calendar",
            |a: &App| &a.calendar,
            |a: &mut App| &mut a.calendar,
        )
        .editable(true)
        .build(app, kit),
        Scene::Bookings => BookingView::new(
            "Rooms",
            |a: &App| &a.bookings,
            |a: &mut App| &mut a.bookings,
        )
        .editable(true)
        .build(app, kit),
        Scene::Nodes => {
            NodeEditorView::new("Report", |a: &App| &a.nodes, |a: &mut App| &mut a.nodes)
                .build(app, kit)
        }
        Scene::Dashboard => Dashboard::new(
            "Sales",
            |a: &App| &a.dashboard,
            |a: &mut App| &mut a.dashboard,
            |panel, _| text(format!("Content of {panel}")),
        )
        .build(app, kit),
        Scene::Files => FileManager::new(
            "files",
            "Files",
            |a: &App| &a.files,
            |a: &mut App| &mut a.files,
        )
        .build(app, kit, &mut layer),
        Scene::Pivot => PivotFields::new(
            |a: &App| &a.pivot,
            |a: &mut App| &mut a.pivot,
            |a: &App| &a.rows,
        )
        .build(app, kit),
        Scene::Other => attended(
            text("A logo of the host").color(kit.c.text_base),
            &app.presence,
            &id("logo"),
            kit,
        ),
    };
    let head = row()
        .self_stretch()
        .items_center()
        .justify_between()
        .child(text(format!("{:?}", app.scene)).color(kit.c.text_base))
        .child(bar);
    let page = col()
        .size(app.size.0, app.size.1)
        .fill(kit.c.page)
        .padding(16.0)
        .gap(12.0)
        .child(head)
        .child(col().w_full().grow(1.0).min_h(0.0).child(element));
    page.children(layer)
}

fn when(day: i8, from: i64, to: i64) -> When {
    let start = Date::new(2026, 3, day).unwrap().day_number() * 86_400_000;
    let at = |minute: i64| Instant::from_millis(start + minute * 60_000).unwrap();
    When::Times {
        start: at(from),
        end: at(to),
    }
}

fn schedule() -> Schedule {
    Schedule::new(vec![
        Appointment::new("review", "Design review", when(2, 540, 660)).resources(["elbe"]),
        Appointment::new("call", "Call", when(2, 780, 840))
            .color(1)
            .resources(["alster"]),
        Appointment::new("lunch", "Lunch", when(4, 720, 780))
            .color(2)
            .resources(["elbe"]),
    ])
    .unwrap()
}

fn plan() -> Plan {
    let day = |day| Date::new(2026, 3, day).unwrap();
    let task = |key: &str, title: &str, a, b| Task::days(id(key), title, day(a), day(b));
    Plan::new(
        vec![
            task("draft", "Draft the concept", 2, 5),
            task("build", "Build the first part", 5, 12),
            task("test", "Test it", 12, 14),
        ],
        Vec::new(),
    )
    .unwrap()
}

fn nodes_state() -> NodeEditorState {
    let kinds = vec![
        FlowKind::new("file", "File", vec![FlowPort::output("rows", "Rows")]),
        FlowKind::new(
            "filter",
            "Filter",
            vec![
                FlowPort::input("in", "Rows"),
                FlowPort::output("out", "Rows"),
            ],
        ),
    ];
    let mut flow = Flow::new(kinds).unwrap();
    let nodes = vec![
        FlowNode::new("orders", "file", "Orders", [0.0, 0.0]),
        FlowNode::new("open", "filter", "Open orders", [330.0, 60.0]),
    ];
    let link = FlowLink::new(
        "1",
        PortRef::new("orders", "rows"),
        PortRef::new("open", "in"),
    );
    flow.apply(&rune_kit_extended::model::graph::FlowChange::Add {
        nodes,
        links: vec![link],
    })
    .unwrap();
    let mut state = NodeEditorState::new("nodes");
    state.show(&FlowHistory::new(flow));
    state
}

fn app(scene: Scene) -> App {
    let columns = ["todo", "doing", "done"].map(|c| BoardColumn::new(c, c));
    let cards = vec![
        BoardCard::new("guide", "todo", "Write the guide").assignee("Sam"),
        BoardCard::new("login", "todo", "Fix the login"),
        BoardCard::new("search", "doing", "Search"),
    ];
    let mut board = BoardState::new("board");
    board.set_board(Board::new(columns.to_vec(), cards).unwrap());
    let rows = [("Hamburg", 12), ("Bremen", 7), ("Kiel", 30), ("Husum", 4)];
    let rows = rows.iter().enumerate().map(|(at, (city, count))| {
        let cells = [
            CellValue::Text((*city).into()),
            CellValue::Integer(*count),
            CellValue::Text("from the web".into()),
        ];
        (id(&format!("r{at}")), cells)
    });
    let rows = Rows(rows.collect());
    let specs = [("city", "City"), ("count", "Count"), ("note", "Note")];
    let specs = specs.map(|(key, title)| ColumnSpec {
        id: id(key),
        title: title.into(),
        width: 140.0,
        editor: Some(Editor::Text),
        aggregate: None,
    });
    let mut grid = DataGridState::new("grid", specs.to_vec());
    grid.refresh(&rows).unwrap();
    let mut pivot = PivotState::new("pivot", specs.to_vec());
    let mut layout = PivotLayout::default();
    assert!(layout.place(&id("city"), PivotPlace::Rows, None, PivotAggregate::Count));
    assert!(layout.place(&id("count"), PivotPlace::Values, None, PivotAggregate::Sum));
    pivot.set_layout(layout, &rows).unwrap();
    let field = |key: &str, name: &str| FieldSpec::new(key, name, FieldKind::Text);
    let form = FormState::new(vec![
        field("name", "Name"),
        field("mail", "Mail address"),
        field("note", "Note"),
    ])
    .unwrap();
    let setting = |key: &str, name: &str| Setting::new(key, name, FieldKind::Text).into();
    let settings = vec![setting("title", "Title"), setting("width", "Width")];
    let general = PropertyGroup::new("general", "General", settings);
    let bookable = |key: &str, name: &str| Bookable::new(key, name);
    let resources = vec![
        bookable("elbe", "Room Elbe"),
        bookable("alster", "Room Alster"),
    ];
    let panels = ["chart", "plan", "table"].map(id);
    let layout = DashboardLayout::main_and_side(id("chart"), [id("plan"), id("table")]);
    let root = Crumb {
        id: id("root"),
        label: "Project".into(),
    };
    let entries = vec![
        FileEntry::folder("plans", "Plans"),
        FileEntry::file("offer", "Offer.pdf", 48_000),
    ];
    let mut sheet = PropertySheet::new(vec![general.into()]).unwrap();
    sheet
        .set_objects(vec![PropertyObject::new("logo")])
        .unwrap();
    let mut app = App {
        scene,
        kit: Kit::neutral(false),
        size: SIZE,
        open: false,
        chosen: None,
        presence: Presence::default(),
        board,
        rows,
        grid,
        edits: FormEdits::new(&form),
        form,
        sheet,
        inspector: PropertyInspectorState::new("inspector"),
        gantt: GanttState::new("gantt", plan(), Zone::utc()),
        calendar: ScheduleState::new("calendar", schedule(), Zone::utc()),
        bookings: BookingState::new("bookings", schedule(), resources, Zone::utc()),
        nodes: nodes_state(),
        dashboard: DashboardState::new("dash", panels, layout).unwrap(),
        pivot,
        files: FileManagerState::new(root, Loadable::Ready(entries)).unwrap(),
    };
    app.at().set_people(people());
    app
}

fn come(app: &mut App) {
    let spots = spots(app.scene);
    for (person, spot) in ["ann", "heron", "theo"].into_iter().zip(spots) {
        assert_eq!(app.at().set(&id(person), Some(spot)), Ok(true));
    }
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, SIZE, Env::new(false, 2.0));
    rt.set_srgb_blend(true);
    settle(&mut rt);
    rt
}

/// Everything that assistive technology hears.
fn heard(rt: &mut Runtime<App>) -> String {
    let all = nodes(rt).into_iter();
    let all = all.map(|n| format!("{} | {}", n["name"], n["description"]));
    all.collect::<Vec<_>>().join("\n")
}

#[test]
fn coe030_every_component_says_who_else_is_where() {
    for scene in SCENES {
        let mut rt = run(app(scene));
        let before = heard(&mut rt);
        assert!(!before.contains("Ann Berg is"), "{scene:?}: {before}");
        rt.update(|a: &mut App, _| come(a));
        settle(&mut rt);
        let said = heard(&mut rt);
        for words in [
            "Ann Berg is editing",
            "Blue Heron is here",
            "Theo Brandt is here",
        ] {
            assert!(said.contains(words), "{scene:?}, {words}: {said}");
        }
        rt.update(|a: &mut App, _| a.at().set_hidden(true));
        settle(&mut rt);
        let hidden = heard(&mut rt);
        assert!(!hidden.contains("Berg is"), "{scene:?}: {hidden}");
    }
}

#[test]
fn coe031_the_list_names_all_and_leads_to_where_someone_is() {
    let mut first = app(Scene::Board);
    come(&mut first);
    let mut rt = run(first);
    assert!(
        has(&mut rt, "People here: 4"),
        "{:?}",
        names(&mut rt, "button")
    );
    window::tab_to(&mut rt, "people");
    press(&mut rt, Key::Enter);
    assert!(rt.state.open);
    click(&mut rt, "people/person/theo");
    assert_eq!(rt.state.chosen, Some(id("theo")));
    click(&mut rt, "people/show");
    assert!(rt.state.board.presence().is_hidden());
    press(&mut rt, Key::Escape);
    assert!(!rt.state.open);
}

#[test]
#[ignore = "writes pictures for a person to look at"]
fn pictures() {
    for (look, dark, size) in [
        ("light", false, SIZE),
        ("dark", true, SIZE),
        ("phone", false, (360.0, 640.0)),
    ] {
        for scene in SCENES {
            let mut app = app(scene);
            app.kit = Kit::neutral(dark).with_touch_controls(look == "phone");
            app.size = size;
            app.open = scene == Scene::Other;
            come(&mut app);
            let mut rt = Runtime::new(app, view, size, Env::new(false, 2.0));
            rt.set_srgb_blend(true);
            settle(&mut rt);
            let name = format!("{scene:?}-{look}").to_lowercase();
            save(&mut rt, size, "co-editing", &name);
        }
    }
}

#[test]
fn coe030_the_place_in_a_pivot_is_the_field_whose_menu_is_open() {
    let mut rt = run(app(Scene::Pivot));
    assert_eq!(rt.state.pivot.spot(), None);
    for (key, spot) in [
        ("pivot/fields/field/city/more", Spot::at(id("city"))),
        (
            "pivot/fields/value/0/aggregate",
            Spot::at(id("count")).in_part(id("values")),
        ),
        ("pivot/fields/field/note/add", Spot::at(id("note"))),
    ] {
        rt.update(|a, _| a.pivot = app(Scene::Pivot).pivot);
        settle(&mut rt);
        rt.click(key);
        settle(&mut rt);
        assert_eq!(rt.state.pivot.spot(), Some(spot.writing(true)), "{key}");
    }
}
