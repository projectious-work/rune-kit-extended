//! Names and texts of others in every view that shows many of them: none is so long or so dense with marks
//! that a view takes long. A view that is new belongs here.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(
    feature = "assistant",
    feature = "biology",
    feature = "canvas",
    feature = "charts-special",
    feature = "commands",
    feature = "data-grid",
    feature = "document-view",
    feature = "drawings",
    feature = "latex",
    feature = "form-designer",
    feature = "mailbox",
    feature = "maps",
    feature = "marks",
    feature = "node-editor",
    feature = "notices",
    feature = "operations",
    feature = "rule-editor",
    feature = "scheduling",
    feature = "talks",
    feature = "viewers"
))]

use std::rc::Rc;
use std::time::Instant as Clock;

use rune_kit_extended::model::base::{Id, Loadable, Person, SourceMistake};
use rune_kit_extended::model::biology::Phylogeny;
use rune_kit_extended::model::canvas::{Canvas, Dashes, Element, Form, PenLine, Words};
use rune_kit_extended::model::chart::{
    Audit, AxisKind, BoxGroup, Distribution, Dumbbell, Dumbbells, EventRow, Events, FlowGraph,
    FlowLink, FlowNode, Funnel, Gauge, Goal, GoalBand, Goals, Hierarchy, HierarchyItem, Horizon,
    Marimekko, Pie, PieSlice, Polar, PolarMark, PolarSeries, Quality, Radar, RadarAxis, Record,
    Records, Smith, SmithPoint, SmithSeries, SpecialSeries, SpecialSpec, Stage, Tally, TallyGroup,
    Ternary, TernaryPoint, Variable, Xy, XySeries,
};
use rune_kit_extended::model::command::{
    CommandDesk, CommandEffect, CommandReach, ProgramId, RemoteCommand,
};
use rune_kit_extended::model::drawing::{
    Attribute, Automaton, Cardinality, Entity, EntityDiagram, EntityNotation, Figure, NetArc,
    NetPlace, NetTransition, PetriNet, Relation, State, Tikz, Transition,
};
use rune_kit_extended::model::form::{
    ActionSpec, Attachment, ChoiceOption, Conditions, DesignField, DesignKind, DesignPage,
    DesignSection, FACT_LENGTH, Fact, FactField, FactKind, FieldKind, FieldSpec, FieldTest,
    FormDesign, FormState, Record as FormRecord, RecordColumn, RecordList, TestGroup, TestOp,
    TestPart,
};
use rune_kit_extended::model::graph::{
    Arrangement, Connection, Health, Network, NetworkNode, System, SystemGroup, Topology, Tree,
    TreeItem,
};
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, Editor, EntryTable};
use rune_kit_extended::model::latex::{LatexNote, LatexNoteKind};
use rune_kit_extended::model::log::{LogEntry, LogLevel, LogLimits};
use rune_kit_extended::model::mailbox::{
    MailAddress, MailBody, MailColleague, MailLabel, MailLetter, MailSummary,
};
use rune_kit_extended::model::map::{MapPlace, MapShapes, MapSpec};
use rune_kit_extended::model::marks::{
    MARK_NAME, MARK_TEXT, Mark, MarkAnchor, MarkBook, MarkKind, MarkNote, MarkSpot, MarkWords,
};
use rune_kit_extended::model::plan::{
    Assignment, CapacityRules, Plan, Portfolio, Project, Resource as Worker, Scenario, Task,
};
use rune_kit_extended::model::rule::{
    Rule, RuleAction, RuleBranch, RuleCall, RuleCatalog, RuleDeed, RuleField, RuleStep,
    RuleTrigger, Setting, StepOutcome, TestOutcome, TextPiece, Trial, TrialExample,
};
use rune_kit_extended::model::schedule::{Appointment, Guest, Schedule, When};
use rune_kit_extended::model::talk::{
    Answer, Question, Reaction, SendState, Talk, TalkKind, TalkMessage, TalkQuote, TalkReplies,
    TalkSection, TalkText,
};
use rune_kit_extended::model::time::{Date, Instant, Zone};
use rune_kit_extended::model::viewers::FileEntry;
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, col, text as words,
};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::assistant::{
    AnswerEnd, Conversation, ConversationLimits, ConversationState, Source, Step,
};
use rune_kit_extended::view::biology::{NotationView, PhylogenyState};
use rune_kit_extended::view::canvas::{CanvasState, CanvasView};
use rune_kit_extended::view::charts::{
    HierarchyChart, HierarchyKind, HierarchyState, SankeyChart, SankeyState, SpecialChart,
    SpecialState, delivery_notes,
};
use rune_kit_extended::view::commands::{CommandPanel, CommandSign};
use rune_kit_extended::view::comments::{Comment, CommentThread, Comments, CommentsState};
use rune_kit_extended::view::files::{FileManager, FileManagerState};
use rune_kit_extended::view::graph::{
    DrawingState, DrawingView, NetworkMapState, NetworkMapView, TopologySelection, TopologyState,
    TopologyView, TreeDiagramState, TreeDiagramView,
};
use rune_kit_extended::view::grid::{EntryEditor, EntryState};
use rune_kit_extended::view::latex::{LatexEditor, LatexState};
use rune_kit_extended::view::mailbox::{
    MailComposer, MailDraftState, MailField, MailLayout, MailboxState, MailboxView,
};
use rune_kit_extended::view::map::{MapState, MapView};
use rune_kit_extended::view::marks::{MarkLayer, MarksState};
use rune_kit_extended::view::notices::{
    Activity, ActivityHistory, ActivityState, Notice, NoticeCenter, NoticeClock,
};
use rune_kit_extended::view::operations::{
    LogState, LogView, Resource, ResourceCatalog, ResourceState as CatalogState, ResourceStatus,
    Usage,
};
use rune_kit_extended::view::patterns::{
    Board, BoardCard, BoardColumn, BoardState, Breadcrumbs, ConditionEditor, ConditionEditorState,
    Crumb, Form as FormView, FormDesigner, FormDesignerState, FormEdits, KanbanBoard, RecordDraft,
    RecordPicker, SourceDraft, SourceEditor,
};
use rune_kit_extended::view::planning::{
    CalendarState, CalendarView, CapacityState, CapacityView, GanttState, GanttView, NetworkState,
    NetworkView, PortfolioMode, PortfolioState, PortfolioView, ResourceState, ResourceView,
    RoadmapState, RoadmapView,
};
use rune_kit_extended::view::rules::{RuleEditor, RuleEditorState, RuleLine};
use rune_kit_extended::view::schedule::{ScheduleMode, ScheduleState, ScheduleView};
use rune_kit_extended::view::talk::{
    ChannelList, ChannelsState, QuestionPage, QuestionState, TalkLimits, TalkRead, TalkState,
    TalkView,
};

const SIZE: (f32, f32) = (1_100.0, 700.0);
/// Far more than it takes, because the tests of other programs run beside this one. Without
/// optimization everything takes about ten times as long.
const SECONDS: f32 = if cfg!(debug_assertions) { 15.0 } else { 1.5 };
/// Turns of the wheel: a page down, and pages up from the end of a view that starts there.
const DOWN: [f32; 1] = [-600.0];
const UP: [f32; 6] = [600.0; 6];
/// Everyday names, very long ones, and as many as fill a view of the densest that others could send.
const COUNT: usize = 40;

struct Host<S> {
    kit: Kit,
    state: S,
    page: Page<S>,
}

type Page<S> = fn(&Host<S>) -> El;

fn view<S>(host: &Host<S>, _: &mut Cx<Host<S>>) -> El {
    let page = col().w_full().grow(1.0).min_h(0.0);
    col()
        .size(SIZE.0, SIZE.1)
        .fill(host.kit.c.page)
        .child(page.child((host.page)(host)))
}

/// How long the first frames take, all of those after the wheel was turned, and a zoom where there is one.
/// Nothing if none is too long.
fn draw<S: 'static>(name: &str, state: S, page: Page<S>) -> Option<String> {
    draw_with(name, state, page, None, &DOWN)
}

/// The same after a press on an element, which has to show another one.
fn draw_with<S: 'static>(
    name: &str,
    state: S,
    page: Page<S>,
    press: Option<[&str; 2]>,
    turns: &[f32],
) -> Option<String> {
    let host = Host {
        kit: Kit::neutral(false),
        state,
        page,
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    let begun = Clock::now();
    for _ in 0..2 {
        // Some views are drawn by the build after the one that tells their size.
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    if let Some([key, shown]) = press {
        rt.click(key);
        rt.frame(1.0 / 60.0);
        let there = rt.elements();
        let shows = there.iter().any(|e| e.key.as_deref() == Some(shown));
        assert!(shows, "{name}: {key} does not show {shown}");
    }
    let first = begun.elapsed().as_secs_f32();
    let begun = Clock::now();
    // A chart says more about what is below the pointer.
    rt.pointer_move(SIZE.0 / 2.0, SIZE.1 / 2.0);
    for turn in turns {
        rt.wheel(SIZE.0 / 2.0, SIZE.1 / 2.0, *turn);
        for _ in 0..2 {
            rt.frame(1.0 / 60.0);
        }
    }
    let next = begun.elapsed().as_secs_f32();
    let begun = Clock::now();
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    let closer = keys
        .into_iter()
        .find(|key| key.ends_with("/in") || key.ends_with("/zoom-in"));
    // A narrow toolbar may have the button in its menu only.
    if closer.is_some_and(|key| rt.try_click(&key).is_ok()) {
        for _ in 0..2 {
            rt.frame(1.0 / 60.0);
        }
    }
    let zoom = begun.elapsed().as_secs_f32();
    println!("{name}: {first:.2} s, {next:.2} s, {zoom:.2} s");
    let slow = first.max(next).max(zoom) > SECONDS;
    slow.then(|| format!("{name}: {first:.2} s, {next:.2} s, {zoom:.2} s"))
}

fn plan(text: &str) -> Plan {
    let day = |at: usize| Date::from_day_number(20_600 + i64::try_from(at).unwrap()).unwrap();
    let id = |kind: &str, at: usize| Id::new(format!("{kind}{at}"));
    let tasks = (0..COUNT).map(|at| Task::days(id("t", at), text, day(at % 9), day(at % 9 + 3)));
    let plan = Plan::new(tasks.collect(), Vec::new()).unwrap();
    let workers = (0..COUNT).map(|at| Worker::new(id("w", at), text, 480));
    let work = (0..COUNT).map(|at| Assignment::share(id("a", at), id("t", at), id("w", at), 1_500));
    plan.with_resources(workers.collect(), work.collect())
        .unwrap()
}

fn planning(text: &str) -> Vec<Option<String>> {
    let zone = Zone::utc;
    let project = Project::new(Id::new("p"), text, plan(text));
    let portfolio = Portfolio::new(vec![project]).unwrap();
    let scenario = Scenario::new(Id::new("s"), text, portfolio);
    let rules = CapacityRules::default;
    vec![
        draw("gantt", GanttState::new("g", plan(text), zone()), |h| {
            GanttView::new(
                "Plan",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        }),
        draw("roadmap", RoadmapState::new("r", plan(text), zone()), |h| {
            RoadmapView::new(
                "Plan",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        }),
        draw("month", CalendarState::new("c", plan(text), zone()), |h| {
            CalendarView::new(
                "Plan",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        }),
        draw("people", ResourceState::new("w", plan(text), zone()), |h| {
            ResourceView::new(
                "Plan",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        }),
        draw(
            "tasks",
            NetworkState::new("n", plan(text), zone()).unwrap(),
            |h| {
                NetworkView::new(
                    "Plan",
                    |h: &Host<_>| &h.state,
                    |h: &mut Host<_>| &mut h.state,
                )
                .build(h, &h.kit)
            },
        ),
        draw(
            "capacity",
            CapacityState::new("k", plan(text), zone(), rules()).unwrap(),
            |h| {
                CapacityView::new(
                    "Plan",
                    |h: &Host<_>| &h.state,
                    |h: &mut Host<_>| &mut h.state,
                )
                .build(h, &h.kit)
            },
        ),
        draw(
            "portfolio",
            PortfolioState::new("o", vec![scenario], zone(), rules()).unwrap(),
            |h| {
                PortfolioView::new(
                    "Plan",
                    |h: &Host<_>| &h.state,
                    |h: &mut Host<_>| &mut h.state,
                )
                .build(h, &h.kit)
            },
        ),
    ]
}

fn instant(at: usize) -> Instant {
    Instant::from_millis(1_780_000_000_000 + i64::try_from(at).unwrap() * 3_600_000).unwrap()
}

/// A task that is being renamed or moved, in each view that lets the user do so.
fn plan_edits(text: &str) -> Vec<Option<String>> {
    let own = Id::new("t1");
    let mut out = Vec::new();
    for press in [
        ["g/edit/item/rename", "g/title"],
        ["g/edit/item/move", "g/preview"],
    ] {
        let mut state = GanttState::new("g", plan(text), Zone::utc());
        state.go_to(&own);
        out.push(draw_with(
            press[0],
            state,
            |h| {
                GanttView::new(
                    "Plan",
                    |h: &Host<_>| &h.state,
                    |h: &mut Host<_>| &mut h.state,
                )
                .editable(true)
                .structure(true)
                .build(h, &h.kit)
            },
            Some(press),
            &DOWN,
        ));
    }
    let mut roadmap = RoadmapState::new("r", plan(text), Zone::utc());
    roadmap.go_to(&own);
    out.push(draw_with(
        "roadmap, moving",
        roadmap,
        |h| {
            RoadmapView::new(
                "Plan",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .editable(true)
            .build(h, &h.kit)
        },
        Some(["r/edit/move", "r/preview"]),
        &DOWN,
    ));
    let mut month = CalendarState::new("c", plan(text), Zone::utc());
    month.go_to(&own);
    out.push(draw_with(
        "month, moving",
        month,
        |h| {
            CalendarView::new(
                "Plan",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .editable(true)
            .build(h, &h.kit)
        },
        Some(["c/edit/move", "c/preview"]),
        &DOWN,
    ));
    out
}

/// The longest step of a few keys after a press on an element. `None` where all are quick.
fn keys<S: 'static>(
    name: &str,
    state: S,
    page: Page<S>,
    press: &str,
    (keys, done): (&[Key], fn(&S) -> bool),
) -> Option<String> {
    let host = Host {
        kit: Kit::neutral(false),
        state,
        page,
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    for _ in 0..60 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    let mut longest = 0.0_f32;
    for at in 0..=keys.len() {
        let begun = Clock::now();
        match at.checked_sub(1).map(|at| keys[at].clone()) {
            None => rt.click(press),
            Some(key) => rt.key(KeyEvent {
                key,
                mods: Mods::default(),
            }),
        }
        for _ in 0..2 {
            rt.frame(1.0 / 60.0);
        }
        longest = longest.max(begun.elapsed().as_secs_f32());
    }
    println!("{name}: {longest:.2} s");
    assert!(done(&rt.state.state), "{name}: the keys do something else");
    (longest > SECONDS).then(|| format!("{name}: {longest:.2} s"))
}

/// Whether the work of the second task went to other days and to someone else.
fn changed(plan: &Plan) -> bool {
    let task = Id::new("t1");
    let (old, new) = (self::plan(""), plan);
    let moved = old.task(&task).unwrap().timing() != new.task(&task).unwrap().timing();
    let before = old.assignments()[1].resource();
    let mut of = new.assignments().iter().filter(|a| *a.task() == task);
    moved && of.all(|a| a.resource() != before)
}

/// Work that gets another person, another time or another amount, and a cell with its tasks.
fn work_edits(text: &str) -> [Option<String>; 2] {
    let own = Id::new("t1");
    let letter = |letter: &str| Key::Text(letter.into());
    let steps = |moves: &str| {
        [
            letter(moves),
            Key::Right,
            Key::Enter,
            letter(moves),
            Key::Down,
            Key::Enter,
            letter("g"),
            Key::Down,
            Key::Enter,
            letter("a"),
            Key::Right,
            Key::Enter,
            Key::Delete,
        ]
    };
    let mut people = ResourceState::new("w", plan(text), Zone::utc());
    people.go_to(&own);
    let rules = CapacityRules::default();
    let mut load = CapacityState::new("k", plan(text), Zone::utc(), rules).unwrap();
    load.go_to(&own);
    [
        keys(
            "people, changing",
            people,
            |h| {
                ResourceView::new(
                    "Plan",
                    |h: &Host<_>| &h.state,
                    |h: &mut Host<_>| &mut h.state,
                )
                .editable(true)
                .on_proposal(|h: &mut Host<ResourceState>, proposal, _| {
                    let plan = h.state.plan().worked(&proposal.change).unwrap();
                    let _ = h.state.accept(proposal.number);
                    h.state.set_plan(plan);
                })
                .build(h, &h.kit)
            },
            "w/cell/w1/20601",
            (&steps("m"), |s| changed(s.plan())),
        ),
        keys(
            "capacity, changing",
            load,
            |h| {
                CapacityView::new(
                    "Plan",
                    |h: &Host<_>| &h.state,
                    |h: &mut Host<_>| &mut h.state,
                )
                .editable(true)
                .on_proposal(|h: &mut Host<CapacityState>, proposal, _| {
                    let plan = h.state.plan().worked(&proposal.change).unwrap();
                    let _ = h.state.accept(proposal.number);
                    h.state.set_data(plan, CapacityRules::default()).unwrap();
                })
                .build(h, &h.kit)
            },
            "k/cell/1/20598",
            (&steps("v"), |s| changed(s.plan())),
        ),
    ]
}

/// The use of each person in a portfolio over many years.
#[test]
fn sec006_a_long_portfolio_takes_no_time() {
    let day = |at: i64| Date::from_day_number(20_600 + at).unwrap();
    let id = |kind: &str, at: usize| Id::new(format!("{kind}{at}"));
    let tasks = [0, 2_900_000].map(|at| {
        let [start, end] = [at, at + 3].map(day);
        Task::days(Id::new(format!("t{at}")), "Task", start, end)
    });
    let workers = (0..COUNT).map(|at| Worker::new(id("w", at), "Person", 480));
    let work = (0..COUNT).map(|at| Assignment::share(id("a", at), id("t", 0), id("w", at), 1_500));
    let plan = Plan::new(tasks.to_vec(), Vec::new()).unwrap();
    let plan = plan
        .with_resources(workers.collect(), work.collect())
        .unwrap();
    let project = Project::new(Id::new("p"), "Project", plan);
    let portfolio = Portfolio::new(vec![project]).unwrap();
    let scenario = Scenario::new(Id::new("s"), "Plan", portfolio);
    let rules = CapacityRules::default();
    let slow = keys(
        "portfolio, capacity",
        PortfolioState::new("o", vec![scenario], Zone::utc(), rules).unwrap(),
        |h| {
            PortfolioView::new(
                "Plan",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        },
        "o/toolbar/capacity",
        (&[], |s| s.mode() == PortfolioMode::Capacity),
    );
    assert_eq!(slow, None);
}

/// The form of an appointment, and the bar that names the chosen one.
fn appointment(text: &str) -> [Option<String>; 2] {
    let page = |h: &Host<ScheduleState>| {
        let mut layers = Vec::new();
        let view = ScheduleView::new(
            "Plan",
            |h: &Host<_>| &h.state,
            |h: &mut Host<_>| &mut h.state,
        )
        .editable(true);
        let view = view.build_in(h, &h.kit, &mut layers);
        rune_kit::root(col().w_full().h_full().child(view), layers)
    };
    let when = When::Times {
        start: instant(0),
        end: instant(1),
    };
    let long = text.repeat(5);
    let guests = (0..COUNT).map(|_| Guest::new(text));
    let item = Appointment::new("a", &long, when).place(&long).note(&long);
    let item = item.guests(guests);
    let schedule = Schedule::new(vec![item.clone()]).unwrap();
    let mut form = ScheduleState::new("s", Schedule::default(), Zone::utc());
    form.begin_new(&item);
    let mut bar = ScheduleState::new("s", schedule, Zone::utc());
    bar.set_mode(ScheduleMode::Agenda);
    [
        draw("form of an appointment", form, page),
        draw_with(
            "bar of an appointment",
            bar,
            page,
            Some(["s/item/a", "s/edit"]),
            &DOWN,
        ),
    ]
}

fn schedule(text: &str) -> [Option<String>; 2] {
    let all = (0..COUNT).map(|at| {
        let when = When::Times {
            start: instant(at),
            end: instant(at + 1),
        };
        Appointment::new(format!("a{at}"), text, when).note(text)
    });
    let schedule = Schedule::new(all.collect()).unwrap();
    [ScheduleMode::Agenda, ScheduleMode::Week].map(|range| {
        let mut state = ScheduleState::new("s", schedule.clone(), Zone::utc());
        state.set_mode(range);
        draw(&format!("schedule {range:?}"), state, |h| {
            ScheduleView::new(
                "Plan",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        })
    })
}

/// Conditions and a rule with the text in every name and value, and the rule on one line.
fn rules(text: &str) -> [Option<String>; 2] {
    let id = |at: usize| Id::new(format!("v{at}"));
    let values = (0..COUNT).map(|at| FactField::new(format!("v{at}"), text, FactKind::Text));
    // A few bytes less than a value may have, for the value that stands behind the words.
    let long = &text[..text.floor_char_boundary(FACT_LENGTH - 10)];
    let test = |at: usize| {
        TestPart::Test(FieldTest {
            number: u32::try_from(at + 1).unwrap(),
            field: id(at),
            op: TestOp::Is,
            value: Some(Fact::Text(long.into())),
        })
    };
    let conditions = |count| {
        let root = TestGroup {
            parts: (0..count).map(test).collect(),
            ..TestGroup::default()
        };
        Conditions::new(root).unwrap()
    };
    let (lines, line) = (FactKind::Lines, FactKind::Text);
    let action = RuleAction::new("a", text)
        .field(RuleField::new("f", text, line).help(text))
        .field(RuleField::new("g", text, lines));
    let trigger = RuleTrigger::new("t", text);
    let catalog = RuleCatalog::new(vec![trigger], vec![action]).unwrap();
    let catalog = catalog.with_values(values.clone().collect()).unwrap();
    let pieces = vec![TextPiece::Words(long.into()), TextPiece::Value(id(0))];
    let call = RuleCall::new("a")
        .with("f", Setting::Mixed(pieces.clone()))
        .with("g", Setting::Mixed(pieces));
    let steps = (1..=5).map(|number| RuleStep {
        number,
        deed: RuleDeed::Act(call.clone()),
    });
    let body = RuleBranch {
        conditions: conditions(5),
        then: steps.collect(),
        otherwise: Vec::new(),
    };
    let rule = Rule::new(Some(RuleCall::new("t")), body).unwrap();
    let mut trial = Trial::new(rule.clone(), id(0));
    for number in 1..=5 {
        let was = Some(text.to_owned());
        trial.test(0, number, TestOutcome { held: true, was });
        trial.step(number, StepOutcome::Would(text.into()));
    }
    let mut editor = RuleEditorState::default();
    editor.choose_example(Some(id(0)));
    type Ruled = Host<(Rule, RuleCatalog, RuleEditorState, Trial)>;
    let page = |h: &Ruled| {
        let editor = RuleEditor::new(
            "r",
            |h: &Ruled| &h.state.0,
            |h: &Ruled| &h.state.1,
            |h: &Ruled| &h.state.2,
            |h: &mut Ruled| &mut h.state.2,
        );
        let trial = h.state.3.clone();
        let examples = [TrialExample::new("v0", trial.note().unwrap_or("v"))];
        let editor = editor
            .trial(examples, Some(Loadable::Ready(trial)))
            .on_event(|_, _, _| {});
        col()
            .w_full()
            .scroll(ScrollSpec::default())
            .child(RuleLine::new(&h.state.0, &h.state.1).build(&h.kit))
            .child(editor.build(h, &h.kit, &mut Vec::new()))
    };
    type Chosen = Host<(Conditions, ConditionEditorState, Vec<FactField>)>;
    let alone = |h: &Chosen| {
        let editor = ConditionEditor::new(
            "c",
            |h: &Chosen| h.state.0.clone(),
            |h: &Chosen| &h.state.1,
            |h: &mut Chosen| &mut h.state.1,
        );
        let editor = editor.fields(h.state.2.clone());
        let editor = editor.build(h, &h.kit, &mut Vec::new());
        col().w_full().scroll(ScrollSpec::default()).child(editor)
    };
    let host = (
        conditions(COUNT),
        ConditionEditorState::default(),
        values.collect(),
    );
    [
        draw("rule", (rule, catalog, editor, trial), page),
        draw("conditions", host, alone),
    ]
}

fn board(text: &str) -> Option<String> {
    let columns = ["a", "b", "c"].map(|id| BoardColumn::new(id, text));
    let cards = (0..COUNT).map(|at| {
        BoardCard::new(format!("c{at}"), ["a", "b", "c"][at % 3], text)
            .assignee(text)
            .labels([text])
    });
    let mut state = BoardState::new("b");
    state.set_board(Board::new(columns.to_vec(), cards.collect()).unwrap());
    draw("board", state, |h| {
        KanbanBoard::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
    })
}

fn tree(text: &str) -> TreeDiagramState {
    let id = |at: usize| format!("i{at}");
    let items = (0..COUNT).map(|at| {
        let item = TreeItem::new(id(at), text).detail(text);
        if at == 0 {
            item
        } else {
            item.below(id((at - 1) / 3))
        }
    });
    let mut tree = TreeDiagramState::new("t");
    tree.set_tree(Tree::new(items.collect()).unwrap());
    tree.select(Some(&Id::new("i1")));
    tree
}

fn network(text: &str) -> NetworkMapState {
    let id = |at: usize| format!("i{at}");
    let nodes = (0..COUNT)
        .map(|at| NetworkNode::new(id(at), text))
        .collect();
    let links: Vec<_> = (2..COUNT)
        .map(|at| (Id::new(id(0)), Id::new(id(at))))
        .collect();
    let mut network = NetworkMapState::new("n");
    network.set_network(Network::new(nodes, &links, Arrangement::Forces).unwrap());
    network.select(Some(&Id::new("i1")));
    network
}

fn topology(text: &str) -> TopologyState {
    let id = |at: usize| format!("i{at}");
    let groups = vec![SystemGroup::new("g", text), SystemGroup::new("h", text)];
    let systems = (0..COUNT).map(|at| System::new(id(at), text, Health::default()).within("g"));
    let ways = (1..COUNT)
        .map(|at| Connection::new(format!("c{at}"), id(0), id(at), Health::default()).name(text));
    let mut topology = TopologyState::new("y");
    topology.set_topology(Topology::new(groups, systems.collect(), ways.collect()).unwrap());
    topology.select(Some(&TopologySelection::Part(Id::new("i1"))));
    topology
}

/// The box for a name and the choice of a target.
fn graph_edits(text: &str) -> Vec<Option<String>> {
    let mut out = Vec::new();
    for press in [["t/edit/rename", "t/name/0"], ["t/edit/place", "t/choice"]] {
        let page = |h: &Host<TreeDiagramState>| {
            TreeDiagramView::new(
                "Tree",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .on_edit(|_, _, _| {})
            .build(h, &h.kit)
        };
        out.push(draw_with(press[0], tree(text), page, Some(press), &DOWN));
    }
    for press in [["n/edit/rename", "n/name/0"], ["n/edit/link", "n/choice"]] {
        let page = |h: &Host<NetworkMapState>| {
            NetworkMapView::new(
                "Net",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .on_edit(|_, _, _| {})
            .build(h, &h.kit)
        };
        out.push(draw_with(press[0], network(text), page, Some(press), &DOWN));
    }
    for press in [["y/edit/rename", "y/name/0"], ["y/edit/place", "y/choice"]] {
        let page = |h: &Host<TopologyState>| {
            TopologyView::new(
                "Systems",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .on_edit(|_, _, _| {})
            .build(h, &h.kit)
        };
        out.push(draw_with(
            press[0],
            topology(text),
            page,
            Some(press),
            &DOWN,
        ));
    }
    out
}

fn graphs(text: &str) -> Vec<Option<String>> {
    let (tree, network, topology) = (tree(text), network(text), topology(text));
    vec![
        draw("tree", tree, |h| {
            TreeDiagramView::new(
                "Tree",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        }),
        draw("network", network, |h| {
            NetworkMapView::new(
                "Net",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        }),
        draw("topology", topology, |h| {
            TopologyView::new(
                "Systems",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        }),
    ]
}

fn others(text: &str) -> Vec<Option<String>> {
    let clock = || NoticeClock::new(instant(COUNT), Zone::utc());
    let notices =
        (0..COUNT).map(|at| Notice::new(format!("n{at}"), text, instant(at)).detail(text));
    let activities =
        (0..COUNT).map(|at| Activity::new(format!("a{at}"), text, text, instant(at)).target(text));
    let most = &text[..text.floor_char_boundary(10_000)];
    let threads = (0..COUNT).map(|at| CommentThread {
        id: Id::new(format!("t{at}")),
        about: most.to_owned(),
        lost: false,
        resolved: false,
        comments: vec![Comment {
            id: Id::new(format!("c{at}")),
            author: most.to_owned(),
            when: "today".into(),
            text: most.to_owned(),
            edited: false,
            own: false,
        }],
    });
    let mut comments = CommentsState::new("c");
    let limited = comments.set_threads(threads.collect());
    assert!(limited.is_ok(), "{limited:?}");
    let entries = (0..COUNT).map(|at| FileEntry::file(format!("f{at}"), text, 48_000));
    let root = Crumb {
        id: Id::new("root"),
        label: "Project".into(),
    };
    let files = FileManagerState::new(root, Loadable::Ready(entries.collect())).unwrap();
    vec![
        draw("notices", (clock(), notices.collect::<Vec<_>>()), |h| {
            NoticeCenter::<Host<(NoticeClock, Vec<Notice>)>>::new("n", &h.state.1, &h.state.0)
                .build(&h.kit)
        }),
        draw(
            "activities",
            (
                clock(),
                activities.collect::<Vec<_>>(),
                ActivityState::default(),
            ),
            |h| {
                let (clock, all, state) = &h.state;
                ActivityHistory::<Host<(NoticeClock, Vec<Activity>, ActivityState)>>::new(
                    "a",
                    all,
                    clock,
                    |h| &mut h.state.2,
                )
                .build(state, &h.kit, &mut Vec::new())
            },
        ),
        draw("comments", comments, |h| {
            Comments::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
        }),
        draw("files", files, |h| {
            FileManager::new(
                "f",
                "Files",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit, &mut Vec::new())
        }),
    ]
}

/// Marks on words of texts, with comments, and the list of them.
fn marks(text: &str) -> Option<String> {
    // As long as a mark may be.
    let name = &text[..text.floor_char_boundary(MARK_NAME)];
    let note = &text[..text.floor_char_boundary(MARK_TEXT)];
    let all = (0..COUNT).map(|at| {
        let kind = MarkKind::ALL[at % MarkKind::ALL.len()];
        let end = text.ceil_char_boundary(text.len() / 2);
        let spot = MarkSpot::new(MarkAnchor::Element(format!("t{at}")))
            .words(MarkWords::new(text, 0..end).unwrap())
            .reading(&text[..end.min(note.len())]);
        let note = MarkNote::new(Id::new("n"), Id::new("ada"), name, note);
        Mark::new(Id::new(format!("m{at}")), kind, spot)
            .labelled(name)
            .noted(note)
    });
    let mut state = MarksState::new("m");
    state.set_marks(MarkBook::of(all.collect()).unwrap());
    state.set_listed(true);
    type Marked = Host<(MarksState, String)>;
    let page = |h: &Marked| {
        let lines = (0..COUNT).map(|at| words(h.state.1.clone()).key(format!("t{at}")).wrap());
        MarkLayer::new(|h: &Marked| &h.state.0, |h: &mut Marked| &mut h.state.0)
            .over(col().w_full().children(lines))
            .build(h, &h.kit, &mut Vec::new())
    };
    // The places of the words are known only after some frames.
    draw_with("marks", (state, text.to_owned()), page, None, &[-1.0; 8])
}

/// A source with one long line, and with many, and what LaTeX said about each.
fn latex(text: &str) -> Vec<Option<String>> {
    let many = vec![text; COUNT].join("\n");
    let drawn = |name: &str, source: &str| {
        let mut state = LatexState::new(text, source);
        let note = |at| LatexNote::new(LatexNoteKind::Error, Some(at + 1), text);
        state.set_notes((0..COUNT).map(note).collect());
        draw(name, state, |h| {
            LatexEditor::new("l", |h: &mut Host<_>| &mut h.state).build_in(
                &h.state,
                &h.kit,
                &mut Vec::new(),
            )
        })
    };
    vec![drawn("latex", text), drawn("latex, many lines", &many)]
}

/// A form that others designed: each of its texts is as long as a design takes.
fn designs(text: &str) -> [Option<String>; 2] {
    let text = text.chars().take(2_000).collect::<String>();
    let options: Vec<_> = (0..COUNT).map(|at| (format!("o{at}"), &text)).collect();
    let options: Vec<_> = options.iter().map(|(id, t)| (&**id, &***t)).collect();
    let fields = (0..COUNT).map(|at| {
        let field = DesignField::new(format!("f{at}"), &text, DesignKind::Choice);
        // The size of a whole design has a limit too.
        let options = if at < 4 { &options[..] } else { &[] };
        field.help(&text).options(options).into()
    });
    let section = DesignSection::new("s", &text, fields.collect());
    let design = FormDesign::new(&text, vec![DesignPage::new("p", &text, vec![section])]);
    let design = design.unwrap();
    let mut chosen = FormDesignerState::new("d");
    chosen.choose(Some(Id::new("f0")));
    let page: Page<(FormDesign, FormDesignerState)> = |h| {
        FormDesigner::new(
            |h: &Host<(FormDesign, FormDesignerState)>| &h.state.1,
            |h: &mut Host<(FormDesign, FormDesignerState)>| &mut h.state.1,
            |h: &Host<(FormDesign, FormDesignerState)>| &h.state.0,
        )
        .build_in(h, &h.kit, &mut Vec::new())
    };
    let mut preview = FormDesignerState::new("d");
    preview.show_preview(true);
    [
        draw("form designer", (design.clone(), chosen), page),
        draw("preview of a form", (design, preview), page),
    ]
}

type Deeds = (NoticeClock, Vec<Activity>, ActivityState);

/// So many steps of `instant` are more than a day.
const DAYS: usize = 30;

fn history(h: &Host<Deeds>) -> El {
    let (clock, all, state) = &h.state;
    let mut layer = Vec::new();
    let history = ActivityHistory::<Host<Deeds>>::new("a", all, clock, |h| &mut h.state.2)
        .build(state, &h.kit, &mut layer);
    rune_kit::root(history, layer)
}

type Fields = (FormState, FormEdits);
type Picked = (Rc<RecordList>, RecordDraft);

/// A list that opens and a field that finds a record, both of data with such names.
fn choices(text: &str) -> [Option<String>; 2] {
    let text = &text[..text.floor_char_boundary(4_000)];
    let options = (0..300).map(|at| ChoiceOption {
        id: Id::new(format!("o{at}")),
        label: format!("{at} {text}"),
    });
    let list = FieldSpec::new("list", "List", FieldKind::List(options.collect()));
    let form = FormState::new(vec![list]).unwrap();
    let edits = FormEdits::new(&form);
    let records = (0..300).map(|at| {
        let cells = [format!("{at} {text}"), format!("{text} {at}")];
        FormRecord::new(format!("r{at}"), cells)
    });
    let columns = vec![RecordColumn::new("Name"), RecordColumn::new("Place")];
    let records = Rc::new(RecordList::new(columns, records.collect()).unwrap());
    let list = draw_with(
        "list of a form",
        (form, edits),
        |h| {
            let mut layer = Vec::new();
            let form = FormView::new("f", &h.state.0, &h.state.1)
                .on_event(
                    |h: &mut Host<Fields>| &mut h.state.1,
                    |_: &mut Host<Fields>, _, _| {},
                )
                .build_in(&h.kit, &mut layer);
            rune_kit::root(form, layer)
        },
        Some(["f/field/list/list-trigger", "f/field/list/list-option-o0"]),
        &[-600.0],
    );
    let records = draw_with(
        "records",
        (records, RecordDraft::default()),
        |h| {
            let mut layer = Vec::new();
            let picker = RecordPicker::new("r", "Record", &h.state.0, &h.state.1)
                .on_event(
                    |h: &mut Host<Picked>| &mut h.state.1,
                    |_: &mut Host<Picked>, _, _| {},
                )
                .build(&h.kit, &mut layer);
            rune_kit::root(picker, layer)
        },
        Some(["r-value-trigger", "r/list"]),
        &[-600.0],
    );
    [list, records]
}

/// Longer lists than a view has room for, and a report of records with such names.
fn long_lists(text: &str) -> Vec<Option<String>> {
    let part = &text[..text.floor_char_boundary(1_000)];
    // Each text differs, because one that was measured before is no work.
    let deeds = |apart: usize, who: &str| {
        let all = (0..1_000).map(|at| {
            let (who, what) = (format!("{who}{at}"), format!("{at} {part}"));
            let when = instant(at * apart);
            Activity::new(format!("a{at}"), who, what, when).detail(format!("{part} {at}"))
        });
        let clock = NoticeClock::new(instant(1_000 * apart), Zone::utc());
        (clock, all.collect::<Vec<_>>(), ActivityState::default())
    };
    let id = |at: usize| Id::new(format!("{at} {text}"));
    let ids = |from: usize| (from..from + 12).map(id).collect::<Vec<_>>();
    let audit = Audit {
        reopened: ids(0),
        without_start: ids(20),
        without_points: ids(40),
        ..Audit::default()
    };
    vec![
        rolled("long history", deeds(1, "Mira"), history),
        rolled("history of many days", deeds(DAYS, "Mira"), history),
        draw_with(
            "people of a history",
            deeds(1, text),
            history,
            Some(["a/actor-trigger", "a/actor-option-all"]),
            &[-600.0],
        ),
        draw("delivery", audit, |h| delivery_notes("d", &h.state, &h.kit)),
    ]
}

/// Programs give themselves names, and the titles and descriptions may come from a file.
fn commands(text: &str) -> Option<String> {
    let command = |at: usize| {
        let spec = ActionSpec::new(format!("c{at}"), format!("{at}{text}"));
        RemoteCommand::new(spec, CommandEffect::Reads, format!("a{at}{text}"))
    };
    let mut desk = CommandDesk::new("App", "1", (0..COUNT).map(command).collect()).unwrap();
    let _ = desk.set_reach(CommandReach::Read);
    for at in 0..8 {
        let program = ProgramId(at);
        let _ = desk.join(program);
        let hello = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "clientInfo": { "name": format!("{at}{text}") } } });
        let _ = desk.receive(program, &hello.to_string());
        for id in 2..8 {
            let call = serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call",
                "params": { "name": format!("c{id}") } });
            let _ = desk.receive(program, &call.to_string());
        }
    }
    draw("commands", desk, |h| {
        col().children([
            CommandSign::new("s", &h.state).build(&h.kit),
            CommandPanel::<Host<CommandDesk>>::new("p", &h.state).build(&h.kit),
        ])
    })
}

/// Cards with all the texts that they can have, which come into view one after the other.
fn catalog(text: &str) -> Option<String> {
    let resource = |at: usize| {
        let own = |part: &str| format!("{part}{at}{text}");
        let all = Resource::new(own("r"), own("n"), own("k"), ResourceStatus::Healthy);
        let all = all.place(own("p")).note(own("t"));
        ["a", "b", "c"].into_iter().fold(all, |all, part| {
            all.usage(Usage::new(own(part), 0.5, own(&part.repeat(2))))
        })
    };
    let mut catalog = CatalogState::new("r");
    catalog
        .set_resources((0..COUNT).map(resource).collect())
        .unwrap();
    rolled("catalog", catalog, |h| {
        ResourceCatalog::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state)
            .build(h, &h.kit)
    })
}

/// The lines of a log, which stands at its end, so that the older ones come into view.
fn log(text: &str) -> Option<String> {
    let mut log = LogState::new("l", LogLimits::default());
    for at in 0..5 * COUNT {
        let line = LogEntry::new(LogLevel::Info, format!("{at}{text}"));
        let line = line.source(format!("s{at}{text}"));
        log.push(&line.time(format!("t{at}{text}")));
    }
    rolled_by(400.0, "log", log, |h| {
        LogView::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
    })
}

fn drawings(text: &str) -> Vec<Option<String>> {
    // Neither a bracket nor a comma may stand in a name of the Newick format without quotes.
    let taxa = vec![format!("'{text}'"); COUNT].join(",");
    let phylogeny = Phylogeny::parse(&format!("({taxa});")).unwrap();
    let place = |at: usize| {
        let (x, y) = (at % 5, at / 5);
        [x, y].map(|v| u16::try_from(v).map(f32::from).unwrap())
    };
    let mut canvas = Canvas::new();
    let short: String = text.chars().take(6_000).collect();
    for at in 0..COUNT {
        let [x, y] = place(at);
        let area = [x * 210.0, y * 85.0, 200.0, 80.0];
        let form = match at % 3 {
            0 => Form::Text(Words::new(short.clone())),
            1 => Form::Rectangle,
            _ => Form::Frame(text.to_owned()),
        };
        let mut element = Element::new(Id::new(format!("e{at}")), form, area);
        if at % 3 == 1 {
            element.label = Some(Words::new(short.clone()));
        }
        canvas.add(element).unwrap();
    }
    let places = (0..5_u8).map(|at| {
        let place = [20.0 * f64::from(at), 10.0 * f64::from(at)];
        MapPlace::new(format!("p{at}"), text, place)
    });
    let spec = MapSpec::new(text, MapShapes::world()).places(text, places.collect());
    // The names of a picture from code of others; no sign in them means anything to TikZ.
    let short: String = text.chars().take(700).collect();
    let node = |at: usize| format!("\\node at ({},{}) {{{short}}};", at % 5, at / 5);
    let code: String = (0..COUNT).map(node).collect();
    let code = Tikz::parse(&code).unwrap();
    vec![
        draw("tikz", DrawingState::new("t", code), |h| {
            DrawingView::new(
                "Code",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        }),
        draw("phylogeny", PhylogenyState::new("p", phylogeny), |h| {
            NotationView::new(
                "Tree",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
            )
            .build(h, &h.kit)
        }),
        sketch("canvas", canvas),
        world("map", spec),
    ]
}

/// A text of its own for each place, with a letter in it now and then: what was laid out before costs little
/// and would hide a slow view.
fn another(text: &str, seed: &mut u32) -> String {
    let units: Vec<char> = text.chars().take(600).collect();
    let mut out = seed.to_string();
    for unit in units.chunks((units.len() / 60).max(1)) {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        out.push(char::from(b'a' + u8::try_from((*seed >> 20) % 26).unwrap()));
        out.extend(unit);
    }
    out
}

/// A conversation in which no text is too much alone, read upwards, and the steps of its last answer.
fn conversation(text: &str) -> [Option<String>; 3] {
    let mut seed = 7;
    let mut any = || another(text, &mut seed);
    let new = || ConversationState::new("c", ConversationLimits::default());
    let (mut talk, mut names, mut steps) = (new(), new(), new());
    for at in 0..COUNT {
        talk.ask(format!("q{at}"), any(), Vec::new()).unwrap();
        talk.begin(format!("a{at}")).unwrap();
        talk.source(Source::new("s", any()).place(any())).unwrap();
        talk.append(&any()).unwrap();
        talk.finish(AnswerEnd::Done);
        names.begin(format!("a{at}")).unwrap();
        for source in 0..15 {
            let source = Source::new(format!("s{source}"), any());
            names.source(source).unwrap();
        }
        names.finish(AnswerEnd::Done);
    }
    steps.begin("a").unwrap();
    for at in 0..100 {
        let step = Step::new(format!("s{at}"), any()).detail(any());
        steps.step(step).unwrap();
    }
    let page: Page<ConversationState> = |h| {
        Conversation::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
    };
    let press = ["c/message/a/steps", "c/message/a/steps/list"];
    [
        draw_with("conversation", talk, page, None, &UP),
        draw_with("conversation, sources", names, page, None, &UP[..1]),
        draw_with("conversation, steps", steps, page, Some(press), &DOWN),
    ]
}

/// A message with everything that others can put into it, between two of whose words a mention stands.
fn said(at: usize, any: &mut impl FnMut() -> String) -> TalkMessage {
    let person = |id: usize, name: String| Person::new(Id::new(format!("p{id}")), name);
    let words = format!("@a {}", any());
    let files = (0..2).map(|n| Attachment::new(format!("f{n}"), any()).detail(any()));
    let files: Vec<_> = files.collect();
    let signs = (0..8).map(|n| Reaction::new(format!("{n}{}", any()), vec![person(n, any())]));
    let signs: Vec<_> = signs.collect();
    let text = TalkText::new(words).mention("@a", "p1");
    TalkMessage::new(format!("m{at}"), person(at, any()), instant(at), text)
        .files(files)
        .reactions(signs)
        .quote(TalkQuote::new(Id::new("m0"), any(), any()))
        .replies(TalkReplies::new(3))
        .state(SendState::Failed(any()))
}

/// Messages of strangers, the list of their talks, and a question with its answers.
fn people(text: &str) -> [Option<String>; 3] {
    let mut seed = 11;
    let mut any = || another(text, &mut seed);
    let me = || Id::new("me");
    let limits = TalkLimits::default();
    let mut talk = TalkState::new("t", me(), Zone::utc(), limits);
    let messages = (0..COUNT).map(|at| said(at, &mut any)).collect();
    talk.set_messages(messages, false).unwrap();
    let readers = (0..COUNT).map(|at| Person::new(Id::new(format!("r{at}")), any()));
    let reads = readers.map(|person| TalkRead::new(person, Id::new("m39")));
    talk.set_reads(reads.collect());
    talk.set_typing(
        (0..3)
            .map(|at| Person::new(Id::new(format!("w{at}")), any()))
            .collect(),
    );
    let mut list = ChannelsState::new("l", Zone::utc());
    let talks = (0..COUNT).map(|at| {
        Talk::new(format!("t{at}"), any(), TalkKind::Channel)
            .detail(any())
            .last(instant(at))
    });
    let talks = talks.collect();
    list.set_sections(vec![TalkSection::new("s", any(), talks)])
        .unwrap();
    let asked = Question::new(any(), said(COUNT, &mut any)).tags((0..20).map(|_| any()).collect());
    let mut question = QuestionState::new("q", me(), Zone::utc(), asked, limits);
    let answers = (0..COUNT).map(|at| Answer::new(said(at, &mut any)));
    question.set_answers(answers.collect()).unwrap();
    let talks: Page<TalkState> = |h| {
        TalkView::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state)
            .on_event(|_, _, _| {})
            .threads(true)
            .build(h, &h.kit, &mut Vec::new())
    };
    let lists: Page<ChannelsState> = |h| {
        ChannelList::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
    };
    let questions: Page<QuestionState> = |h| {
        QuestionPage::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state)
            .on_event(|_, _, _| {})
            .build(h, &h.kit, &mut Vec::new())
    };
    [
        draw_with("talk", talk, talks, None, &UP),
        draw("talks", list, lists),
        draw("question", question, questions),
    ]
}

/// A list of messages in both forms, an open message with all its people, and one to write.
fn mailbox(text: &str) -> [Option<String>; 4] {
    let mut seed = 11;
    let mut any = || another(text, &mut seed);
    let (mut list, mut read) = (
        MailboxState::new("m", Zone::utc()),
        MailboxState::new("m", Zone::utc()),
    );
    let mails: Vec<_> = (0..COUNT)
        .map(|at| {
            let who = MailAddress::new(any()).named(any());
            MailSummary::new(format!("{at}"), who, any(), instant(0))
                .preview(any())
                .label(MailLabel::new(any()))
                .label(MailLabel::new(any()))
        })
        .collect();
    list.set(mails.clone()).unwrap();
    for at in 0..COUNT {
        let all = vec![
            MailColleague::reading(any()),
            MailColleague::answering(any()),
        ];
        list.set_colleagues(&Id::new(format!("{at}")), all);
    }
    let long = list_of(&mails);
    read.set(mails).unwrap();
    read.open(&Id::new("0"));
    let mut people = || {
        (0..COUNT)
            .map(|_| MailAddress::new(any()).named(any()))
            .collect::<Vec<_>>()
    };
    let (to, cc, chips) = (people(), people(), people());
    let files = (0..COUNT).map(|at| Attachment::new(format!("f{at}"), any()).detail(any()));
    let from = MailAddress::new("a@b.example").named(text);
    let body = MailBody::Plain(text.to_owned());
    let letter = MailLetter::new("0", from, text, instant(0), body)
        .to(to)
        .cc(cc);
    read.show(letter.attachments(files));
    let mut draft = MailDraftState::new("d", Zone::utc());
    draft.set_recipients(MailField::To, chips);
    draft.set_subject(text);
    let _ = draft.set_quote(Some(MailBody::Plain(text.to_owned())));
    let wide: Page<MailboxState> = |h| mails_page(h, MailLayout::Beside);
    let slim: Page<MailboxState> = |h| mails_page(h, MailLayout::Below);
    let write: Page<MailDraftState> = |h| {
        let view = MailComposer::new(
            |h: &Host<MailDraftState>| &h.state,
            |h: &mut Host<MailDraftState>| &mut h.state,
            |h: &Host<MailDraftState>| h.state.text(),
            |h: &mut Host<MailDraftState>| h.state.text_mut(),
        );
        view.build(h, &h.kit, &mut Vec::new())
    };
    let press = ["m/letter/recipients", "m/letter/recipients"];
    [
        draw("mailbox", list, wide),
        draw("mailbox, one line", long, slim),
        draw_with("mailbox, message", read, wide, Some(press), &DOWN),
        draw("mailbox, writing", draft, write),
    ]
}

fn list_of(mails: &[MailSummary]) -> MailboxState {
    let mut state = MailboxState::new("m", Zone::utc());
    state.set(mails.to_vec()).unwrap();
    state
}

fn mails_page(h: &Host<MailboxState>, layout: MailLayout) -> El {
    MailboxView::new(
        |h: &Host<MailboxState>| &h.state,
        |h: &mut Host<MailboxState>| &mut h.state,
    )
    .layout(layout)
    .build(h, &h.kit, &mut Vec::new())
}

struct Written {
    draft: SourceDraft,
    drawing: DrawingState,
}

/// The names in a source text: in the suggestions, the help, a mistake and the drawing.
fn sources(text: &str) -> Vec<Option<String>> {
    let short: String = text.chars().take(6_000).collect();
    let many = (0..COUNT).map(|at| format!("\"{at}{}\" at {at}, 0\n", short));
    let texts = [
        (
            "a name",
            format!("\"{text}\" start at 0, 0\nq1 at 1, 0\n\"{text}\" -> q1: a\n"),
        ),
        (
            "a label",
            format!("q0 \"{text}\" start at 0, 0\nq1 at 1, 0\n"),
        ),
        (
            "a symbol",
            format!("q0 at 0, 0\nq1 at 1, 0\nq0 -> q1: \"{text}\"\n"),
        ),
        ("names", many.collect()),
    ];
    let mut slow = Vec::new();
    for (name, text) in texts {
        let read = Automaton::parse(&text);
        let mut draft = SourceDraft::new(text);
        draft.set_mistake(read.is_err().then(|| SourceMistake::anywhere(&short)));
        let picture = read.unwrap_or_else(|_| Automaton::parse("q0").unwrap());
        let state = Written {
            draft,
            drawing: DrawingState::new("d", picture),
        };
        slow.push(draw(name, state, |h| {
            let mut layer = Vec::new();
            let editor = SourceEditor::new("s", "Text", &h.state.draft)
                .suggest(|text, caret| Automaton::suggest(text, caret, &str::to_owned))
                .on_change(|h: &mut Host<Written>| Some(&mut h.state.draft), |_, _| {})
                .build_in(&h.kit, &mut layer);
            let drawing = DrawingView::new(
                "Drawing",
                |h: &Host<Written>| &h.state.drawing,
                |h: &mut Host<Written>| &mut h.state.drawing,
            )
            .editable(true)
            .build(h, &h.kit);
            col()
                .size(SIZE.0, SIZE.1)
                .child(editor)
                .child(drawing)
                .children(layer)
        }));
    }
    slow
}

fn world(name: &str, spec: MapSpec) -> Option<String> {
    draw(name, MapState::new("m", spec).unwrap(), |h| {
        MapView::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
    })
}

fn sketch(name: &str, canvas: Canvas) -> Option<String> {
    draw(name, CanvasState::new(canvas), |h| {
        CanvasView::new(
            "c",
            "Sketch",
            |h: &Host<_>| &h.state,
            |h: &mut Host<_>| &mut h.state,
        )
        .build(h, &h.kit)
    })
}

#[test]
fn sec006_no_drawing_of_others_stops_the_application() {
    let mut slow = Vec::new();
    for (name, count) in [("dotted shapes", 19_000_usize), ("jagged lines", 400)] {
        let mut canvas = Canvas::new();
        let mut seed = 7_u32;
        let mut any = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f32::from(u16::try_from(seed >> 16).unwrap()) / 65_536.0
        };
        let all = (0..count).map(|at| {
            let (form, side) = if count > 1_000 {
                (Form::Ellipse, 60.0)
            } else {
                let points = (0..1_000).map(|_| [any() * 900.0, any() * 500.0]);
                let line = PenLine {
                    points: points.collect(),
                    pressures: Vec::new(),
                };
                (Form::Pen(line), 500.0)
            };
            let place = [any() * 1_000.0, any() * 600.0];
            let area = [place[0], place[1], side, side];
            let mut element = Element::new(Id::new(format!("e{at}")), form, area);
            element.look.dashes = Dashes::Dotted;
            element
        });
        canvas.add_all(all.collect::<Vec<_>>()).unwrap();
        slow.extend(sketch(name, canvas));
    }
    assert!(slow.is_empty(), "{slow:#?}");
}

/// The data of each kind of special chart whose names come from a table.
fn special_data(text: &str) -> Vec<(&'static str, SpecialSpec)> {
    let id = |at: usize| format!("i{at}");
    // No two are equal, because a text that is measured twice takes no time.
    let named = |id: &str| format!("{id}{text}");
    let value = |at: usize| f64::from(u16::try_from(at % 9 + 1).unwrap());
    let all = || (0..COUNT).map(move |at| (id(at), value(at)));
    let values = || all().map(|(_, v)| Some(v)).collect::<Vec<_>>();
    let places = || all().map(|(id, v)| (id, v, [1.0, 2.0, 3.0].map(|p| p * v)));
    let goal = |id: String, v: f64| {
        let bands = [(5.0, Quality::Poor), (10.0, Quality::Good)];
        let bands = bands.map(|(to, quality)| GoalBand::new(text, to, quality));
        let goal = Goal::new(&*id, named(&id), Some(v), [0.0, 10.0]).target(6.0);
        goal.bands(bands.to_vec())
    };
    let series = || all().map(|(id, _)| SpecialSeries::new(&*id, named(&id), values()));
    let titles = || (0..COUNT).map(|at| named(&id(at))).collect::<Vec<_>>();
    let steps = || values().into_iter().enumerate();
    let points = || steps().map(|(at, v)| (f64::from(u16::try_from(at).unwrap()), v));
    let axes = titles()
        .into_iter()
        .map(|t| RadarAxis::new(t).scale(0.0, 10.0))
        .collect();
    let boxes = all().map(|(id, _)| BoxGroup {
        title: named(&id),
        id: Id::new(id),
        values: values().into(),
    });
    let records = all().enumerate().map(|(at, (id, v))| {
        let values = [v, v * v % 7.0, 10.0 - v, v * 3.0 % 8.0].map(Some);
        Record::new(&*id, named(&id), values.to_vec()).group(at)
    });
    let records = Records::new(vec![Variable::new(text); 4], titles(), records.collect());
    let parts = [text, text, text].map(String::from);
    let soils = places().enumerate().map(|(at, (id, v, parts))| {
        TernaryPoint::new(&*id, named(&id), [parts[0], parts[1], 20.0 - v]).group(at)
    });
    let sweep = |v: f64| vec![SmithPoint::new(Some(v), 10.0 * v, 5.0 * v); 2];
    let smith = all().map(|(id, v)| SmithSeries::new(&*id, named(&id), sweep(v)));
    let polar = all().map(|(id, _)| {
        let turned = points().map(|(at, v)| (at * 9.0, v)).collect();
        PolarSeries::new(&*id, named(&id), PolarMark::Line, turned)
    });
    let times: Vec<_> = points().map(|p| p.0).collect();
    let slices = all()
        .map(|(id, _)| PieSlice::new(&*id, named(&id)))
        .collect();
    let stages = all().map(|(id, v)| Stage::new(&*id, named(&id), Some(v)));
    let rows = all().map(|(id, v)| Dumbbell::new(&*id, named(&id), Some(v), Some(v + 1.0)));
    let events = all().map(|(id, v)| EventRow::new(&*id, named(&id), vec![v, v + 1.0]));
    let groups = all().map(|(id, _)| TallyGroup::new(&*id, named(&id), 3));
    let lines = all().map(|(id, _)| XySeries::new(&*id, named(&id), points().collect::<Vec<_>>()));
    let gauge = Gauge::new(goal(id(0), 4.0)).unwrap();
    let goals = Goals::new(all().map(|(id, v)| goal(id, v)).collect()).unwrap();
    let horizon = Horizon::new(times, AxisKind::Linear, series().collect()).unwrap();
    let whole = Marimekko::new(titles(), series().collect()).unwrap();
    let ends = [text, text].map(String::from);
    macro_rules! specs {
        ($($name:literal: $data:expr),+ $(,)?) => {
            vec![$(($name, SpecialSpec::new(text, $data).axes(text, text).unit("h"))),+]
        };
    }
    specs![
        "gauge": gauge,
        "goals": goals,
        "funnel": Funnel::new(stages.collect()).unwrap(),
        "radar": Radar::new(axes, series().collect()).unwrap(),
        "distribution": Distribution::new(boxes.collect()).unwrap(),
        "marimekko": whole,
        "horizon": horizon,
        "records": records.unwrap(),
        "polar": Polar::new(polar.collect()).unwrap(),
        "ternary": Ternary::new(parts, titles(), soils.collect()).unwrap(),
        "smith": Smith::new(50.0, smith.collect()).unwrap(),
        "dumbbells": Dumbbells::new(rows.collect(), ends).unwrap(),
        "events": Events::new(events.collect(), AxisKind::Linear).unwrap(),
        "tally": Tally::new(groups.collect()).unwrap().of(text),
        "pie": Pie::new(slices, values()).unwrap(),
        "lines": Xy::new(lines.collect()).unwrap(),
    ]
}

/// The special charts in each of their looks and as a table.
fn special_charts(text: &str) -> Vec<Option<String>> {
    let mut out = Vec::new();
    for (name, spec) in special_data(text) {
        for look in 0.. {
            let mut state = SpecialState::new("s", spec.clone());
            // A kind with one look only does not count it.
            if look > 0 && !state.set_shape(look) {
                break;
            }
            out.push(special(&format!("{name}, look {look}"), state));
        }
        let mut state = SpecialState::new("s", spec);
        state.set_table(true);
        out.push(special(&format!("{name}, table"), state));
    }
    out
}

/// Rows that come into view one after the other, with a unit that is as long as the names.
fn rolled_tables(text: &str) -> Vec<Option<String>> {
    let text = &text[..text.floor_char_boundary(4_000)];
    let one = |(name, spec): (&str, SpecialSpec)| {
        let mut state = SpecialState::new("s", spec.unit(text));
        state.set_table(true);
        rolled(&format!("{name}, rolled"), state, special_page)
    };
    special_data(text).into_iter().map(one).collect()
}

/// The longest of several steps of the wheel. A chart knows its size only after some of them.
fn rolled<S: 'static>(name: &str, state: S, page: Page<S>) -> Option<String> {
    rolled_by(-400.0, name, state, page)
}

fn rolled_by<S: 'static>(by: f32, name: &str, state: S, page: Page<S>) -> Option<String> {
    let host = Host {
        kit: Kit::neutral(false),
        state,
        page,
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    let mut longest = 0.0_f32;
    for _ in 0..5 {
        let begun = Clock::now();
        for _ in 0..2 {
            // A chart is drawn by the build after the one that tells its size.
            rt.invalidate();
            rt.frame(1.0 / 60.0);
        }
        longest = longest.max(begun.elapsed().as_secs_f32());
        rt.wheel(SIZE.0 / 2.0, SIZE.1 / 2.0, by);
    }
    println!("{name}: {longest:.2} s");
    (longest > SECONDS).then(|| format!("{name}: {longest:.2} s"))
}

fn special_page(h: &Host<SpecialState>) -> El {
    SpecialChart::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
}

fn special(name: &str, state: SpecialState) -> Option<String> {
    draw(name, state, special_page)
}

/// The parts of a whole and the flows between places, whose names stand on them.
fn networks(text: &str) -> Vec<Option<String>> {
    let text = &text.repeat(2);
    let id = |at: usize| format!("i{at}");
    let items = (0..COUNT).map(|at| {
        let item = HierarchyItem::new(id(at), format!("{at}{text}"));
        match at {
            0..4 => item,
            _ => item.parent(id(at % 4)).value(1.0),
        }
    });
    let parts = Hierarchy::new(items.collect()).unwrap();
    let nodes = (0..COUNT)
        .map(|at| FlowNode::new(id(at), format!("{at}{text}")))
        .collect();
    let half = COUNT / 2;
    let links = (0..half).map(|at| FlowLink::new(id(at), id(half + at), 1.0));
    let flows = FlowGraph::new(nodes, links.collect()).unwrap();
    let mut out: Vec<_> = [HierarchyKind::Treemap, HierarchyKind::Sunburst]
        .map(|kind| {
            let mut state = HierarchyState::new("h", text, parts.clone());
            state.set_kind(kind);
            rolled(&format!("{kind:?}"), state, |h| {
                HierarchyChart::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state)
                    .build(h, &h.kit)
            })
        })
        .into();
    out.push(rolled("flows", SankeyState::new("f", text, flows), |h| {
        SankeyChart::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
    }));
    out
}

/// The path to a place, whose names are those of its groups.
fn path(text: &str) -> Option<String> {
    let crumb = |at: usize| Crumb {
        id: Id::new(format!("c{at}")),
        label: format!("{at}{text}"),
    };
    draw("path", (0..8).map(crumb).collect::<Vec<_>>(), |h| {
        Breadcrumbs::new("path", &h.state)
            .expanded(true)
            .on_event(|_: &mut Host<Vec<Crumb>>, _, _| {})
            .build(&h.kit)
    })
}

/// The table beside a chart, in which the names are written.
fn entries(text: &str) -> Option<String> {
    let columns = ["a", "b", "c"].map(|id| ColumnSpec {
        id: Id::new(id),
        title: id.into(),
        width: 160.0,
        editor: Some(Editor::Text),
        aggregate: None,
    });
    let row = |at| ["a", "b", "c"].map(|id| CellValue::Text(format!("{id}{at}{text}")));
    let rows = (0..COUNT).map(|at| row(at).to_vec()).collect();
    let table = EntryTable::new(columns.to_vec(), rows).unwrap();
    draw("table of entries", EntryState::new("e", table), |h| {
        EntryEditor::new(
            "Values",
            |h: &Host<_>| &h.state,
            |h: &mut Host<_>| &mut h.state,
            |_, _| {},
        )
        .build(h, &h.kit)
    })
}

fn all(text: &str) {
    let mut slow = planning(text);
    slow.extend(plan_edits(text));
    slow.extend(work_edits(text));
    slow.extend(schedule(text));
    slow.extend(appointment(text));
    slow.push(board(text));
    slow.extend(rules(text));
    slow.extend(graphs(text));
    slow.extend(graph_edits(text));
    slow.extend(others(text));
    slow.push(marks(text));
    slow.extend(latex(text));
    slow.extend(designs(text));
    slow.extend(long_lists(text));
    slow.extend(choices(text));
    slow.push(commands(text));
    slow.push(catalog(text));
    slow.push(log(text));
    slow.extend(conversation(text));
    slow.extend(people(text));
    slow.extend(mailbox(text));
    slow.extend(drawings(text));
    slow.extend(special_charts(text));
    slow.extend(rolled_tables(text));
    slow.push(entries(text));
    slow.push(path(text));
    slow.extend(networks(text));
    slow.extend(sources(text));
    let slow: Vec<_> = slow.into_iter().flatten().collect();
    assert!(slow.is_empty(), "{slow:#?}");
}

/// Each arrow looks for a way around all nodes, however far it has to go.
#[test]
fn sec006_arrows_over_long_ways_take_no_time() {
    let count = 200_u16;
    let id = |at: u16| format!("n{at}");
    let ends = move |at: u16| (at, (at * 7 + 1) % count);
    let place = |at: u16| [at * 37, at * 91].map(|v| f32::from(v % 1_000));
    let states = (0..count).map(|at| {
        let [x, y] = place(at);
        State::new(id(at), id(at)).at(x, y)
    });
    let arrows = (0..count).map(|at| {
        let (from, to) = ends(at);
        Transition::new(id(from), id(to), "a")
    });
    let arrows: Vec<Transition> = arrows.collect();
    let automaton = Automaton::new(states.collect(), &arrows).unwrap();
    let places = (0..count).map(|at| {
        let [x, y] = place(at);
        NetPlace::new(id(at), id(at)).at(x, y)
    });
    let gates = (0..count).map(|at| {
        let [x, y] = place(at);
        NetTransition::new(format!("t{at}"), "t").at(y, x)
    });
    let arcs = (0..count).map(|at| NetArc::new(id(at), format!("t{}", ends(at).1)));
    let arcs: Vec<NetArc> = arcs.collect();
    let net = PetriNet::new(places.collect(), gates.collect(), &arcs).unwrap();
    let slow = [
        draw("automaton", DrawingState::new("d", automaton), picture),
        draw("net", DrawingState::new("d", net), picture),
    ];
    let slow: Vec<_> = slow.into_iter().flatten().collect();
    assert!(slow.is_empty(), "{slow:?}");
}

/// Every number and role looks for room among all that is drawn.
#[test]
fn sec006_large_entity_diagrams_take_no_time() {
    let attributes = || (0..40).map(|at| Attribute::new(format!("a{at}")));
    let entities = [Entity::new("a", "A"), Entity::new("b", "B")];
    let relations = (0..400).map(|at| {
        let ends = (0..6).fold(Relation::new(format!("r{at}"), "r"), |r, end| {
            let entity = if end == 0 { "a" } else { "b" };
            r.end(entity, Cardinality::ZeroOrMore).role("role")
        });
        attributes().fold(ends, Relation::with)
    });
    let diagram = EntityDiagram::new(entities.to_vec(), relations.collect()).unwrap();
    let chen = diagram.clone().notation(EntityNotation::Chen);
    // Many entities with long roles, and many with attributes around them.
    let spread = |ends: usize, role: &str, count: usize| {
        let attributes = || (0..count).map(|at| Attribute::new(format!("a{at}")));
        let entities = (0..200).map(|at| {
            let entity = Entity::new(format!("e{at}"), "E");
            attributes().fold(entity, Entity::with)
        });
        let relations = (0..400).map(|at| {
            let relation = Relation::new(format!("r{at}"), "r");
            let ends = (0..ends).fold(relation, |r, end| {
                let entity = (at * [1, 3, 7, 11, 13, 17][end] + end + at / 200) % 200;
                let count = Cardinality::ZeroOrMore;
                r.end(format!("e{entity}"), count).role(role)
            });
            attributes().fold(ends, Relation::with)
        });
        EntityDiagram::new(entities.collect(), relations.collect()).unwrap()
    };
    let roles = spread(6, "a role with a name of many words", 0);
    let ovals = spread(3, "role", 5).notation(EntityNotation::Chen);
    let slow = [
        draw("feet", DrawingState::new("d", diagram), picture),
        draw("chen", DrawingState::new("d", chen), picture),
        draw("long roles", DrawingState::new("d", roles), picture),
        draw("many attributes", DrawingState::new("d", ovals), picture),
    ];
    let slow: Vec<_> = slow.into_iter().flatten().collect();
    assert!(slow.is_empty(), "{slow:?}");
}

/// Many everyday names in a script whose letters are much work to draw, in views that can be enlarged.
#[test]
fn sec006_a_zoom_takes_no_time() {
    let name = "తెలుగు భాషలో వ్రాసిన పాఠ్యం ఇది";
    let points = (0..240).map(|at| {
        let [x, y] = [at % 40, at / 4];
        format!("P{at} at {x}, {} \"{name}\" dot\n", f64::from(y) / 10.0)
    });
    let text = format!("scale 12\n{}", points.collect::<String>());
    let figure = Figure::parse(&text).unwrap();
    let mut canvas = Canvas::new();
    for at in 0..240_u8 {
        let area = [at % 5, at / 5].map(f32::from);
        let area = [area[0] * 210.0, area[1] * 14.0, 200.0, 12.0];
        let words = Form::Text(Words::new(name));
        let element = Element::new(Id::new(format!("e{at}")), words, area);
        canvas.add(element).unwrap();
    }
    let places = |name: &str| {
        let places = (0..200_u32).map(|at| {
            let place = [at * 7919 % 360, at * 104_729 % 140].map(f64::from);
            let name = format!("{at} {name}");
            MapPlace::new(format!("p{at}"), name, [place[0] - 180.0, place[1] - 60.0]).value(3.0)
        });
        MapSpec::new("Places", MapShapes::world()).places("Size", places.collect())
    };
    let slow = [
        draw("figure", DrawingState::new("d", figure), picture),
        sketch("sentences", canvas),
        world("places", places(name)),
        world("places with many marks", places(&"క్ష్మ్యై".repeat(30))),
    ];
    let slow: Vec<_> = slow.into_iter().flatten().collect();
    assert!(slow.is_empty(), "{slow:?}");
}

/// Lines that cross each other very often, in dashes, filled and behind what is selected.
#[test]
fn sec006_lines_that_cross_often_are_drawn_quickly() {
    let mut slow = Vec::new();
    for how in ["dashed", "filled", ""] {
        let points = (0..400_u32).map(|at| {
            let [x, y] = [at * 7919 % 997, at * 104_729 % 499].map(|v| f64::from(v) / 5.0);
            format!("P{at} at {x}, {y} dot\n")
        });
        let points: String = points.collect();
        let lines = (0..10).map(|line| {
            let names = (0..400).map(|at| format!("P{}", at * (2 * line + 1) % 400));
            format!("polygon {} {how}\n", names.collect::<Vec<_>>().join(", "))
        });
        let text = points + &lines.collect::<String>();
        let mut state = DrawingState::new("d", Figure::parse(&text).unwrap());
        state.select(Some(&Id::new("mark/3")));
        slow.extend(draw(how, state, picture));
    }
    assert!(slow.is_empty(), "{slow:?}");
}

fn picture(host: &Host<DrawingState>) -> El {
    DrawingView::new(
        "Drawing",
        |h: &Host<_>| &h.state,
        |h: &mut Host<_>| &mut h.state,
    )
    .build(host, &host.kit)
}

#[test]
fn sec006_no_view_takes_long_for_signs_that_join() {
    all(&"->".repeat(10_000));
}

#[test]
fn sec006_no_view_takes_long_for_telugu() {
    all(&"క్ష్మ్యై".repeat(400));
}

#[test]
fn sec006_no_view_takes_long_for_burmese() {
    all(&"ကြွေ့ှို့".repeat(400));
}
