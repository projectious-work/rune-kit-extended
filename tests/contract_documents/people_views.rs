//! `co-editing@v2`, what shows: `COE-030`, `COE-031`, `COE-050` to `COE-052`, CEJ4. Each component tells the place of its
//! own user, and the same place is given to someone else.

use rune_kit_extended::model::base::{Id, People, Person, Presence, Spot};
use rune_kit_extended::model::form::{
    FieldKind, FieldSpec, FieldValue, FormState, PropertyGroup, PropertyObject, PropertySheet,
    Setting,
};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, el};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::{
    Board, BoardCard, BoardColumn, BoardState, Form, FormEdits, KanbanBoard, PeopleBar,
    PeopleEvent, PropertyInspector, PropertyInspectorState, attended,
};
use rune_kit_extended::view::tokens::PeopleTokens;

use crate::common::{
    built, contrast, controls_have_names, drawn, drawn_in, light, page, press_at, rest, root, said,
    shows_in, window,
};
use crate::support;

const NAMES: [(&str, &str); 4] = [
    ("me", "Me Myself"),
    ("ben", "Ben Franklin"),
    ("cid", "Cid Campeador"),
    ("dee", "Dee Brown"),
];

fn people() -> Presence {
    let all = NAMES.iter().enumerate();
    let all = all.map(|(n, (id, name))| Person::new(Id::new(*id), *name).tinted(n));
    Presence::new(People::new(Id::new("me"), all.collect()).expect("four people are allowed"))
}

/// A component with its state in `state`.
struct Host<T> {
    state: T,
    kit: Kit,
}

fn host<T>(state: T) -> Host<T> {
    Host {
        state,
        kit: light(),
    }
}

/// Presses what is drawn as these words.
fn press_words<S: 'static>(rt: &mut Runtime<S>, words: &str) {
    let found = rt.elements().into_iter().find(|e| {
        !e.exiting && e.text.as_deref() == Some(words) && e.visible[2] > 0.5 && e.visible[3] > 0.5
    });
    let found = found.unwrap_or_else(|| panic!("{words} is not drawn"));
    press_at(rt, found.visible);
}

/// The user is somewhere, so the component tells a place. Ben comes to the same one: his initials or his name show there
/// and are said, and go when the others are hidden and when he leaves. Then all three others come there, and each is said.
fn shows_who_is_there<T: 'static>(
    rt: &mut Runtime<Host<T>>,
    spot: fn(&T) -> Option<Spot>,
    presence: fn(&mut T) -> &mut Presence,
) {
    let place = spot(&rt.state.state).expect("the component tells where its user is");
    shows_who_is_at(rt, place, presence);
}

fn shows_who_is_at<T: 'static>(
    rt: &mut Runtime<Host<T>>,
    spot: Spot,
    presence: fn(&mut T) -> &mut Presence,
) {
    let ben = Id::new("ben");
    *presence(&mut rt.state.state) = people();
    support::settle(rt);
    let seen = |rt: &mut Runtime<Host<T>>| {
        let drawn = drawn(rt);
        let drawn = drawn
            .iter()
            .any(|text| text == "BF" || text.contains("Ben Franklin"));
        (drawn, said(rt, "Ben Franklin"))
    };
    assert_eq!(seen(rt), (false, false));
    assert!(
        presence(&mut rt.state.state)
            .set(&ben, Some(spot.clone()))
            .unwrap()
    );
    support::settle(rt);
    assert_eq!(seen(rt), (true, true), "he is drawn and said");
    presence(&mut rt.state.state).set_hidden(true);
    support::settle(rt);
    assert_eq!(seen(rt), (false, false), "the others are hidden");
    presence(&mut rt.state.state).set_hidden(false);
    support::settle(rt);
    assert_eq!(seen(rt), (true, true));
    presence(&mut rt.state.state).set(&ben, None).unwrap();
    support::settle(rt);
    assert_eq!(seen(rt), (false, false), "he left");
    for (id, _) in &NAMES[1..] {
        let presence = presence(&mut rt.state.state);
        assert!(presence.set(&Id::new(*id), Some(spot.clone())).unwrap());
    }
    support::settle(rt);
    for (_, name) in &NAMES[1..] {
        assert!(said(rt, name), "{name} is said beside two others");
    }
}

/// `COE-030`, `COE-003`: the board.
#[test]
fn coe030_the_board_shows_who_is_there() {
    fn view(s: &Host<BoardState>, _: &mut Cx<Host<BoardState>>) -> El {
        let board = KanbanBoard::new(
            |s: &Host<BoardState>| &s.state,
            |s: &mut Host<BoardState>| &mut s.state,
        );
        let board = board.editable(true).on_event(|_, _, _| ()).build(s, &s.kit);
        root(page(vec![rest(board)]), Vec::new())
    }
    let mut state = BoardState::new("board");
    let cards = vec![
        BoardCard::new("a", "one", "Card a"),
        BoardCard::new("b", "one", "Card b"),
    ];
    state.set_board(Board::new(vec![BoardColumn::new("one", "One")], cards).unwrap());
    let mut rt = window(host(state), view);
    press_words(&mut rt, "Card b");
    shows_who_is_there(&mut rt, BoardState::spot, BoardState::presence_mut);
}

/// `COE-030`: a form.
#[test]
fn coe030_a_form_shows_who_is_there() {
    type State = (FormState, FormEdits);
    fn view(s: &Host<State>, _: &mut Cx<Host<State>>) -> El {
        let (form, edits) = &s.state;
        let form = Form::new("form", form, edits)
            .on_event(
                |s: &mut Host<State>| &mut s.state.1,
                |s, event, _| drop(s.state.0.apply(event)),
            )
            .build(&s.kit);
        root(page(vec![rest(form)]), Vec::new())
    }
    let form = FormState::new(vec![
        FieldSpec::new("city", "City", FieldKind::Text),
        FieldSpec::new("name", "Name", FieldKind::Text),
    ])
    .unwrap();
    let edits = FormEdits::new(&form);
    let mut rt = window(host((form, edits)), view);
    rt.focus_by_role("textbox", "Name");
    support::settle(&mut rt);
    shows_who_is_there(&mut rt, |s| s.1.spot(), |s| s.1.presence_mut());
}

/// `COE-030`: the property inspector.
#[test]
fn coe030_the_property_inspector_shows_who_is_there() {
    type State = (PropertyInspectorState, PropertySheet);
    fn view(s: &Host<State>, _: &mut Cx<Host<State>>) -> El {
        let inspector = PropertyInspector::new(
            |s: &Host<State>| &s.state.0,
            |s: &mut Host<State>| &mut s.state.0,
            |s| &s.state.1,
        );
        let inspector = inspector.on_event(|_, _, _| ()).build(s, &s.kit);
        root(page(vec![rest(inspector)]), Vec::new())
    }
    let settings = vec![
        Setting::new("title", "Title", FieldKind::Text).into(),
        Setting::new("note", "Note", FieldKind::Text).into(),
    ];
    let group = PropertyGroup::new("all", "All", settings);
    let mut sheet = PropertySheet::new(vec![group.into()]).unwrap();
    let object = PropertyObject::new("one").value("title", FieldValue::Text("Words".into()));
    sheet.set_objects(vec![object]).unwrap();
    let state = (PropertyInspectorState::new("props"), sheet);
    let mut rt = window(host(state), view);
    rt.focus_by_role("textbox", "Title");
    support::settle(&mut rt);
    shows_who_is_there(&mut rt, |s| s.0.spot(), |s| s.0.presence_mut());
}

#[cfg(feature = "data-grid")]
mod grid {
    use rune_kit_extended::model::base::JointRows;
    use rune_kit_extended::model::grid::{CellValue, ColumnSpec};
    use rune_kit_extended::view::grid::{DataGrid, DataGridState, PivotFields, PivotState};

    use super::{
        Cx, El, Host, Id, host, page, press_words, rest, root, shows_who_is_there, window,
    };
    use crate::support;

    type Rows = JointRows<CellValue>;

    fn rows() -> Rows {
        let mut rows = Rows::default();
        for (id, city) in [("a", "Rome"), ("b", "Oslo")] {
            let cells = [(Id::new("city"), CellValue::Text(city.into()))];
            rows.push(Id::new(id), cells).unwrap();
        }
        rows
    }

    fn columns() -> Vec<ColumnSpec> {
        vec![ColumnSpec::new(Id::new("city"), "City", 200.0)]
    }

    /// `COE-030`: the data grid.
    #[test]
    fn coe030_the_data_grid_shows_who_is_there() {
        type State = (DataGridState, Rows);
        fn view(s: &Host<State>, _: &mut Cx<Host<State>>) -> El {
            let grid = DataGrid::new(
                "Cities",
                |s: &Host<State>| &s.state.0,
                |s: &mut Host<State>| &mut s.state.0,
                |s: &Host<State>| &s.state.1,
            );
            root(page(vec![rest(grid.build(s, &s.kit))]), Vec::new())
        }
        let state = (DataGridState::new("grid", columns()), rows());
        let mut rt = window(host(state), view);
        press_words(&mut rt, "Oslo");
        shows_who_is_there(&mut rt, |s| s.0.spot(), |s| s.0.presence_mut());
    }

    /// `COE-030`: the fields of a pivot.
    #[test]
    fn coe030_the_fields_of_a_pivot_show_who_is_there() {
        type State = (PivotState, Rows);
        fn view(s: &Host<State>, _: &mut Cx<Host<State>>) -> El {
            let fields = PivotFields::new(
                |s: &Host<State>| &s.state.0,
                |s: &mut Host<State>| &mut s.state.0,
                |s: &Host<State>| &s.state.1,
            );
            root(page(vec![rest(fields.build(s, &s.kit))]), Vec::new())
        }
        let state = (PivotState::new("pivot", columns()), rows());
        let mut rt = window(host(state), view);
        support::tab_to(&mut rt, "pivot/fields/field/city/handle");
        shows_who_is_there(&mut rt, |s| s.0.spot(), |s| s.0.presence_mut());
    }
}

#[cfg(feature = "planning")]
mod planning {
    use rune_kit_extended::model::plan::{Plan, Task};
    use rune_kit_extended::model::time::{Date, Zone};
    use rune_kit_extended::view::planning::{GanttState, GanttView};

    use super::{
        Cx, El, Host, Id, host, page, press_words, rest, root, shows_who_is_there, window,
    };

    /// `COE-030`: the plan.
    #[test]
    fn coe030_the_plan_shows_who_is_there() {
        fn view(s: &Host<GanttState>, _: &mut Cx<Host<GanttState>>) -> El {
            let plan = GanttView::new(
                "Plan",
                |s: &Host<GanttState>| &s.state,
                |s: &mut Host<GanttState>| &mut s.state,
            );
            let plan = plan.editable(true).on_event(|_, _, _| ()).build(s, &s.kit);
            root(page(vec![rest(plan)]), Vec::new())
        }
        let day = |day| Date::new(2030, 1, day).unwrap();
        let task = |id: &str, title: &str| Task::days(Id::new(id), title, day(1), day(5));
        let plan = Plan::new(vec![task("a", "Dig"), task("b", "Build")], Vec::new()).unwrap();
        let mut rt = window(host(GanttState::new("plan", plan, Zone::utc())), view);
        press_words(&mut rt, "Build");
        shows_who_is_there(&mut rt, GanttState::spot, GanttState::presence_mut);
    }
}

#[cfg(feature = "scheduling")]
mod scheduling {
    use rune_kit_extended::model::schedule::{Appointment, Bookable, Schedule, When};
    use rune_kit_extended::model::time::{Date, Instant, Zone};
    use rune_kit_extended::view::schedule::{
        BookingState, BookingView, ScheduleState, ScheduleView,
    };

    use super::{Cx, El, Host, host, page, press_words, rest, root, shows_who_is_there, window};

    fn now() -> Instant {
        Instant::parse("2030-01-02T09:00:00Z").expect("an instant")
    }

    fn schedule() -> Schedule {
        let when = When::Times {
            start: now(),
            end: Instant::parse("2030-01-02T12:00:00Z").expect("an instant"),
        };
        let appointment = Appointment::new("a", "Lunch", when).resources(["room"]);
        Schedule::new(vec![appointment]).unwrap_or_else(|_| panic!("one appointment"))
    }

    /// `COE-030`: the calendar.
    #[test]
    fn coe030_the_calendar_shows_who_is_there() {
        fn view(s: &Host<ScheduleState>, _: &mut Cx<Host<ScheduleState>>) -> El {
            let calendar = ScheduleView::new(
                "Calendar",
                |s: &Host<ScheduleState>| &s.state,
                |s: &mut Host<ScheduleState>| &mut s.state,
            );
            let calendar = calendar.now(now()).editable(true).on_event(|_, _, _| ());
            root(page(vec![rest(calendar.build(s, &s.kit))]), Vec::new())
        }
        let mut state = ScheduleState::new("calendar", schedule(), Zone::utc());
        state.show(Date::new(2030, 1, 2).expect("a day"));
        let mut rt = window(host(state), view);
        press_words(&mut rt, "Lunch");
        shows_who_is_there(&mut rt, ScheduleState::spot, ScheduleState::presence_mut);
    }

    /// `COE-030`: the calendar of bookings.
    #[test]
    fn coe030_the_bookings_show_who_is_there() {
        fn view(s: &Host<BookingState>, _: &mut Cx<Host<BookingState>>) -> El {
            let bookings = BookingView::new(
                "Rooms",
                |s: &Host<BookingState>| &s.state,
                |s: &mut Host<BookingState>| &mut s.state,
            );
            let bookings = bookings.now(now()).editable(true).on_event(|_, _, _| ());
            root(page(vec![rest(bookings.build(s, &s.kit))]), Vec::new())
        }
        let rooms = vec![Bookable::new("room", "Room")];
        let mut state = BookingState::new("rooms", schedule(), rooms, Zone::utc());
        state.show(Date::new(2030, 1, 2).expect("a day"));
        let mut rt = window(host(state), view);
        press_words(&mut rt, "Lunch");
        shows_who_is_there(&mut rt, BookingState::spot, BookingState::presence_mut);
    }
}

#[cfg(feature = "node-editor")]
mod graph {
    use rune_kit_extended::model::graph::{
        Flow, FlowChange, FlowHistory, FlowKind, FlowNode, FlowPort,
    };
    use rune_kit_extended::view::graph::{NodeEditorState, NodeEditorView};

    use super::{Cx, El, Host, host, page, press_words, rest, root, shows_who_is_there, window};

    /// `COE-030`: the node editor.
    #[test]
    fn coe030_the_node_editor_shows_who_is_there() {
        fn view(s: &Host<NodeEditorState>, _: &mut Cx<Host<NodeEditorState>>) -> El {
            let editor = NodeEditorView::new(
                "Steps",
                |s: &Host<NodeEditorState>| &s.state,
                |s: &mut Host<NodeEditorState>| &mut s.state,
            );
            let editor = editor.on_event(|_, _, _| ()).build(s, &s.kit);
            root(page(vec![rest(editor)]), Vec::new())
        }
        let kind = FlowKind::new("step", "Step", vec![FlowPort::input("in", "In")]);
        let mut flow = Flow::new(vec![kind]).unwrap();
        let nodes = [("a", "Mix", 0.0), ("b", "Bake", 300.0)];
        let nodes = nodes.map(|(id, name, x)| FlowNode::new(id, "step", name, [x, 0.0]));
        let add = FlowChange::Add {
            nodes: nodes.to_vec(),
            links: Vec::new(),
        };
        assert!(flow.apply(&add).is_ok());
        let mut state = NodeEditorState::new("nodes");
        state.show(&FlowHistory::new(flow));
        let mut rt = window(host(state), view);
        press_words(&mut rt, "Bake");
        shows_who_is_there(
            &mut rt,
            NodeEditorState::spot,
            NodeEditorState::presence_mut,
        );
    }
}

#[cfg(feature = "workbench")]
mod workbench {
    use rune_kit_extended::view::workbench::{Dashboard, DashboardLayout, DashboardState};

    use super::{Cx, El, Host, Id, Spot, el, host, page, rest, root, shows_who_is_at, window};

    /// `COE-030`: the dashboard, whose host knows the panel.
    #[test]
    fn coe030_the_dashboard_shows_who_is_there() {
        fn view(s: &Host<DashboardState>, _: &mut Cx<Host<DashboardState>>) -> El {
            let dashboard = Dashboard::new(
                "Board",
                |s: &Host<DashboardState>| &s.state,
                |s: &mut Host<DashboardState>| &mut s.state,
                |_, _| el(),
            );
            root(page(vec![rest(dashboard.build(s, &s.kit))]), Vec::new())
        }
        let panels = || ["left", "right"].map(Id::new);
        let layout = DashboardLayout::columns(panels());
        let state = DashboardState::new("dash", panels(), layout).unwrap();
        let mut rt = window(host(state), view);
        let place = Spot::at(Id::new("right"));
        shows_who_is_at(&mut rt, place, DashboardState::presence_mut);
    }
}

#[cfg(feature = "viewers")]
mod files {
    use rune_kit_extended::model::base::Loadable;
    use rune_kit_extended::model::viewers::FileEntry;
    use rune_kit_extended::view::files::{FileManager, FileManagerState};
    use rune_kit_extended::view::patterns::Crumb;

    use super::{
        Cx, El, Host, Id, host, page, press_words, rest, root, shows_who_is_there, window,
    };

    /// `COE-030`: the file manager.
    #[test]
    fn coe030_the_file_manager_shows_who_is_there() {
        fn view(s: &Host<FileManagerState>, _: &mut Cx<Host<FileManagerState>>) -> El {
            let mut layer = Vec::new();
            let files = FileManager::new(
                "files",
                "Files",
                |s: &Host<FileManagerState>| &s.state,
                |s: &mut Host<FileManagerState>| &mut s.state,
            );
            let files = files.on_event(|_, _, _| ()).build(s, &s.kit, &mut layer);
            root(page(vec![rest(files)]), layer)
        }
        let entries = vec![
            FileEntry::file("a", "plan.txt", 10),
            FileEntry::file("b", "map.png", 20),
        ];
        let home = Crumb::new(Id::new("home"), "Home");
        let state = FileManagerState::new(home, Loadable::Ready(entries)).unwrap();
        let mut rt = window(host(state), view);
        press_words(&mut rt, "map.png");
        shows_who_is_there(
            &mut rt,
            FileManagerState::spot,
            FileManagerState::presence_mut,
        );
    }
}

fn wrapped(s: &Host<(Presence, usize)>, _: &mut Cx<Host<(Presence, usize)>>) -> El {
    let button = el()
        .role("button")
        .label("Own element")
        .key("own")
        .w(300.0)
        .h(80.0)
        .focusable(true)
        .on_press(|s: &mut Host<(Presence, usize)>| s.state.1 += 1);
    let element = attended(button, &s.state.0, &Id::new("own"), &s.kit);
    root(page(vec![element]), Vec::new())
}

/// `COE-030`, `COE-051`: `attended` marks any other element, and its signs take no press and no focus from it.
#[test]
fn coe030_attended_marks_any_element() {
    let mut rt = window(host((people(), 0)), wrapped);
    shows_who_is_at(&mut rt, Spot::at(Id::new("own")), |s| &mut s.0);
    let ben = Id::new("ben");
    let place = Spot::at(Id::new("own"));
    rt.state.state.0.set(&ben, Some(place)).unwrap();
    support::settle(&mut rt);
    let [left, top, width, height] = support::rect(&rt, "own");
    let mut presses = 0;
    for x in [3.0, width / 2.0, width - 3.0] {
        for y in [3.0, height / 2.0, height - 3.0] {
            press_at(&mut rt, [left + x - 0.5, top + y - 0.5, 1.0, 1.0]);
            presses += 1;
        }
    }
    assert_eq!(rt.state.state.1, presses);
    let mut stops = std::collections::BTreeSet::new();
    for _ in 0..4 {
        support::press(&mut rt, Key::Tab);
        stops.extend(
            rt.elements()
                .into_iter()
                .filter(|e| e.focused)
                .filter_map(|e| e.key),
        );
    }
    assert!(stops.iter().all(|key| key == "own"), "{stops:?}");
}

struct Bar {
    presence: Presence,
    open: bool,
    heard: Vec<PeopleEvent>,
    kit: Kit,
}

fn bar_view(s: &Bar, _: &mut Cx<Bar>) -> El {
    let mut layer = Vec::new();
    let bar = PeopleBar::new("people", &s.presence)
        .open(s.open)
        .on_event(|s: &mut Bar, event, _| {
            match event {
                PeopleEvent::Opened(open) => s.open = open,
                PeopleEvent::Hidden(hidden) => s.presence.set_hidden(hidden),
                _ => (),
            }
            s.heard.push(event);
        })
        .build(&s.kit, &mut layer);
    root(page(vec![bar]), layer)
}

fn bar(touch: bool) -> Runtime<Bar> {
    let kit = light().with_touch_controls(touch);
    let (open, heard) = (false, Vec::new());
    let presence = people();
    window(
        Bar {
            presence,
            open,
            heard,
            kit,
        },
        bar_view,
    )
}

/// `COE-031`, `COE-003`, CEJ4: the bar lists everyone who is there, leads to where someone is, and hides the others.
#[test]
fn coe031_the_bar_lists_leads_and_hides() {
    let mut rt = bar(false);
    let ben = Id::new("ben");
    let place = Spot::at(Id::new("row"));
    rt.state.presence.set(&ben, Some(place)).unwrap();
    support::settle(&mut rt);
    if !built(&rt, "people/people") {
        support::tab_to(&mut rt, "people/list");
        support::press(&mut rt, Key::Enter);
    }
    assert!(rt.state.open);
    for (_, name) in &NAMES[1..] {
        assert!(shows_in(&rt, "people/people", name), "{name}");
    }
    controls_have_names(&rt);
    support::click(&mut rt, "people/person/ben");
    assert!(
        rt.state
            .heard
            .iter()
            .any(|e| matches!(e, PeopleEvent::Chosen(id) if *id == ben))
    );
    if !rt.state.open {
        support::click(&mut rt, "people/list");
    }
    support::click(&mut rt, "people/show");
    assert!(matches!(
        rt.state.heard.last(),
        Some(PeopleEvent::Hidden(true))
    ));
    assert!(rt.state.presence.is_hidden());
    if !rt.state.open {
        support::click(&mut rt, "people/list");
    }
    for (_, name) in &NAMES[1..] {
        assert!(shows_in(&rt, "people/people", name), "the list stays");
    }
    support::click(&mut rt, "people/show");
    assert!(!rt.state.presence.is_hidden());
}

/// `COE-051`: names that lead somewhere are at least 44 points high where the kit asks for touch.
#[test]
fn coe051_names_are_high_enough_for_a_finger() {
    let mut rt = bar(true);
    rt.state.open = true;
    for (id, _) in &NAMES[1..] {
        let place = Spot::at(Id::new("row"));
        rt.state.presence.set(&Id::new(*id), Some(place)).unwrap();
    }
    support::settle(&mut rt);
    for (id, _) in &NAMES[1..] {
        let key = format!("people/person/{id}");
        let all = rt.elements();
        let found = all.iter().find(|e| e.key.as_deref() == Some(key.as_str()));
        let found = found.expect("the person is in the list");
        assert!(found.rect[3].max(found.target[3]) >= 43.9, "{key}");
    }
}

/// `COE-050`: in both appearances initials or a name stand on every color of a person, with at least 4.5:1, also where
/// two people of one color are at one place.
#[test]
fn coe050_a_color_is_never_the_only_mark() {
    for dark in [false, true] {
        for tint in 0..8 {
            let kit = Kit::neutral(dark);
            let all = vec![
                Person::new(Id::new("me"), "Me Myself").tinted(tint),
                Person::new(Id::new("ben"), "Ben Franklin").tinted(tint),
                Person::new(Id::new("cid"), "Cid Campeador").tinted(tint),
            ];
            let mut presence = Presence::new(People::new(Id::new("me"), all).unwrap());
            for id in ["ben", "cid"] {
                presence
                    .set(&Id::new(id), Some(Spot::at(Id::new("own"))))
                    .unwrap();
            }
            let state = Host {
                state: (presence, 0),
                kit,
            };
            let rt = window(state, wrapped);
            let mut marks = 0;
            for e in rt.elements() {
                let text = e.text.as_deref().unwrap_or_default();
                if ["BF", "CC"].contains(&text)
                    || text.contains("Franklin")
                    || text.contains("Campeador")
                {
                    let (Some(ink), Some(ground)) = (e.text_color, e.effective_fill) else {
                        panic!("{text} has a color and a ground");
                    };
                    assert!(contrast(ink, ground) >= 4.5, "{text} with color {tint}");
                    marks += 1;
                }
            }
            assert!(marks >= 1);
        }
    }
}

/// `COE-050`: the colors come from `PeopleTokens`.
#[test]
fn coe050_the_colors_come_from_the_tokens() {
    let pink = rune_kit_extended::rune::Color::srgb(0x00FF_00FF);
    let shown = |color: Option<rune_kit_extended::rune::Color>| {
        let mut state = host((people(), 0));
        let place = Spot::at(Id::new("own"));
        state.state.0.set(&Id::new("ben"), Some(place)).unwrap();
        let mut tokens = state.kit.ext::<PeopleTokens>().into_owned();
        if let Some(color) = color {
            tokens.people = [color; 8];
        }
        state.kit = state.kit.with_ext(tokens);
        let mut rt = window(state, wrapped);
        crate::common::magenta(&crate::common::picture(&mut rt, crate::common::WIDE))
    };
    assert_eq!(shown(None), 0);
    assert!(shown(Some(pink)) > 50);
}

/// `COE-052`: without others an element looks as before.
#[test]
fn coe052_without_others_nothing_changes() {
    fn plain(s: &Host<(Presence, usize)>, cx: &mut Cx<Host<(Presence, usize)>>) -> El {
        let _ = (s, cx);
        let button = el()
            .role("button")
            .label("Own element")
            .key("own")
            .w(300.0)
            .h(80.0);
        root(
            page(vec![
                button
                    .focusable(true)
                    .on_press(|_: &mut Host<(Presence, usize)>| ()),
            ]),
            Vec::new(),
        )
    }
    let mut with = window(host((people(), 0)), wrapped);
    let mut without = window(host((people(), 0)), plain);
    assert_eq!(support::rect(&with, "own"), support::rect(&without, "own"));
    let picture =
        |rt: &mut Runtime<Host<(Presence, usize)>>| crate::common::picture(rt, crate::common::WIDE);
    assert!(picture(&mut with) == picture(&mut without));
    assert!(drawn_in(&with, "own").is_empty());
}
