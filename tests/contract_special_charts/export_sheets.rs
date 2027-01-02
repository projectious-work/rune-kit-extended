//! `chart-export@v1`, `CHE-046`: what each kind of view gives as a sheet.

use rune_kit_extended::model::chart as c;
use rune_kit_extended::model::export::SheetCell;
use rune_kit_extended::model::graph::{Tree, TreeItem};
use rune_kit_extended::model::plan::{Dependency, Plan, Task};
use rune_kit_extended::model::schedule::{Appointment, Bookable, Schedule, When};
use rune_kit_extended::model::time::{Date, Instant, Zone};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts as v;
use rune_kit_extended::view::export::Exportable;
use rune_kit_extended::view::graph::{DiagramLimits, GraphLink, GraphNode};
use rune_kit_extended::view::patterns::{Board, BoardCard, BoardColumn};
use rune_kit_extended::view::{graph, patterns, planning, schedule};

use crate::harness::{id, says};

/// The sheet of a view has all of these words.
#[track_caller]
fn check_sheet(view: &impl Exportable, wanted: &[&str]) {
    let sheet = view.export_sheet(&Zone::utc(), &Kit::neutral(false));
    let sheet = sheet.expect("the view gives its data");
    let titles = sheet.columns.iter().map(|c| c.title.clone());
    let cells = sheet.rows.iter().flatten().map(SheetCell::words);
    let words: Vec<String> = titles.chain(cells).collect();
    for word in wanted {
        assert!(says(&words, word), "{word:?} is missing in {words:?}");
    }
}

fn day(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

/// `CHE-046`: the charts.
#[test]
fn che046_every_chart_gives_its_values() {
    let when = Instant::parse("2026-03-02T00:00:00Z").unwrap().millis();
    let periods = vec![c::Period::closing(when, [12.5, 9.25, 11.75], Some(321.0))];
    let spec = c::FinancialSpec::new("Price", periods);
    check_sheet(
        &v::FinancialState::new("s", spec).unwrap(),
        &["12.5", "9.25", "11.75", "321"],
    );
    let days = vec![c::FlowDay {
        date: day(2),
        waiting: 41.0,
        progress: 17.0,
        done: 23.0,
    }];
    check_sheet(&v::FlowState::new("s", days).unwrap(), &["41", "17", "23"]);
    let items = vec![
        c::ParetoItem::new("Scratch", Some(37.0)),
        c::ParetoItem::new("Dent", Some(12.0)),
    ];
    check_sheet(
        &v::StatisticalState::new("s", c::StatSpec::pareto("Faults", items)).unwrap(),
        &["Scratch", "37", "Dent", "12"],
    );
    let items = vec![
        c::HierarchyItem::new("r", "Root"),
        c::HierarchyItem::new("a", "Leaf").parent("r").value(43.5),
    ];
    check_sheet(
        &v::HierarchyState::new("s", "H", c::Hierarchy::new(items).unwrap()),
        &["Root", "Leaf", "43.5"],
    );
    let nodes = vec![
        c::FlowNode::new("a", "Source"),
        c::FlowNode::new("b", "Target"),
    ];
    let links = vec![c::FlowLink::new("a", "b", 67.5)];
    check_sheet(
        &v::SankeyState::new("s", "S", c::FlowGraph::new(nodes, links).unwrap()),
        &["Source", "Target", "67.5"],
    );
    let parts = vec![
        c::SharePart::new(id("a"), "Tea", 31.5),
        c::SharePart::new(id("b"), "Milk", 12.5),
    ];
    check_sheet(
        &v::DonutState::new("s", "D", parts).unwrap(),
        &["Tea", "31.5", "Milk", "12.5"],
    );
    let changes = vec![v::Change::new(id("a"), "North", 21.5, 34.5)];
    check_sheet(
        &v::SlopeState::new("s", "S", ["Before".into(), "After".into()], changes).unwrap(),
        &["North", "21.5", "34.5", "Before", "After"],
    );
    let days = c::DayValues::new(day(1), day(5), &[(day(3), 77.5)]).unwrap();
    check_sheet(&v::CalendarHeatmapState::new("s", "C", days), &["77.5"]);
    let tally = c::Tally::new(vec![c::TallyGroup::new("a", "Gladly", 15)]).unwrap();
    check_sheet(
        &v::SpecialState::new("s", c::SpecialSpec::new("T", tally)),
        &["Gladly", "15"],
    );
}

/// `CHE-046`: networks, trees, flow diagrams, plans, calendars, booking tables and boards.
#[test]
fn che046_every_other_view_gives_its_data() {
    let mut state = graph::GraphState::new("s");
    let nodes = vec![
        GraphNode::new("a", "Router", [0.0, 0.0]),
        GraphNode::new("b", "Server", [100.0, 0.0]),
    ];
    let links = vec![GraphLink::new("l", "a", "b")];
    state.set_data(nodes, links).unwrap();
    check_sheet(&state, &["Router", "Server"]);

    let mut state = graph::TreeDiagramState::new("s");
    state.set_tree(Tree::new(vec![TreeItem::new("a", "Trunk")]).unwrap());
    check_sheet(&state, &["Trunk"]);

    let mut state = graph::DiagramState::new("s");
    let source = "flowchart LR\n  a[Pick] --> b[Pack]\n";
    state.set_source(source, &DiagramLimits::default()).unwrap();
    assert!(state.problem().is_none());
    check_sheet(&state, &["Pick", "Pack"]);

    let plan = || {
        let task = |key: &str, title: &str| Task::days(id(key), title, day(2), day(6));
        let link = Dependency::new(id("l"), id("a"), id("b"));
        let tasks = vec![
            task("a", "Design"),
            Task::days(id("b"), "Build", day(6), day(9)),
        ];
        Plan::new(tasks, vec![link]).unwrap()
    };
    check_sheet(
        &planning::GanttState::new("s", plan(), Zone::utc()),
        &["Design", "Build"],
    );
    check_sheet(
        &planning::NetworkState::new("s", plan(), Zone::utc()).unwrap(),
        &["Design", "Build"],
    );

    let when = When::Days {
        start: day(2),
        end: day(3),
    };
    let appointment = || Appointment::new("a", "Inspection", when);
    let all = Schedule::new(vec![appointment()]).unwrap();
    check_sheet(
        &schedule::ScheduleState::new("s", all, Zone::utc()),
        &["Inspection"],
    );
    let all = Schedule::new(vec![appointment().resources(["r"])]).unwrap();
    let rooms = vec![Bookable::new("r", "Hall")];
    check_sheet(
        &schedule::BookingState::new("s", all, rooms, Zone::utc()),
        &["Inspection", "Hall"],
    );

    let mut state = patterns::BoardState::new("s");
    let columns = vec![BoardColumn::new("todo", "Waiting")];
    let cards = vec![BoardCard::new("c", "todo", "Paint the wall")];
    state.set_board(Board::new(columns, cards).unwrap());
    check_sheet(&state, &["Waiting", "Paint the wall"]);
}
