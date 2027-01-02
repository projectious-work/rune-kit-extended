//! `portfolio-views@v2`: the three modes of the view, its keys and moving a project.

use rune_kit_extended::model::base::{Applied, Id, Loadable};
use rune_kit_extended::model::plan::{CapacityRules, Plan, Portfolio, Project, Scenario};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::{Messages, PortfolioMessages};
use rune_kit_extended::view::planning::{
    PortfolioEvent, PortfolioItem, PortfolioMode, PortfolioProposal, PortfolioState, PortfolioView,
};

use crate::common::{
    announced, built, drag, focus, get, ground, hold, hush, id, ids, keys, letter, march, middle,
    numbers, picture, press_at, redrawn, release, says, seen, strength, task, texts_in, there,
    told, without, words_of,
};
use crate::portfolio_model::{bob, mira, project, three};
use crate::support::{click, focused, press, rect, settle, swipe};

struct Host {
    folio: PortfolioState,
    events: Vec<PortfolioEvent>,
    proposals: Vec<PortfolioProposal>,
    kit: Kit,
    editable: bool,
    locked: Vec<Id>,
    data: Loadable<()>,
    dates: Option<fn(Date) -> String>,
}

type Window = Runtime<Host>;

const WIDE: (f32, f32) = (1300.0, 700.0);
const LIST: &str = "folio/list";

fn view(host: &Host, cx: &mut Cx<Host>) -> El {
    let [_, _, width, height] = cx.visible_viewport();
    let mut view = PortfolioView::new(
        "The projects",
        |s: &Host| &s.folio,
        |s: &mut Host| &mut s.folio,
    )
    .editable(host.editable)
    .locked(host.locked.iter().cloned())
    .data(host.data.clone())
    .on_event(|s: &mut Host, event, _| s.events.push(event))
    .on_proposal(|s: &mut Host, proposal, _| s.proposals.push(proposal));
    if let Some(format) = host.dates {
        view = view.format_date(format);
    }
    col().size(width, height).child(view.build(host, &host.kit))
}

fn folio(scenarios: Vec<Scenario>) -> PortfolioState {
    PortfolioState::new("folio", scenarios, Zone::utc(), CapacityRules::default()).unwrap()
}

/// What only the presence of is asked for is a mark with the name of its field.
fn host(scenarios: Vec<Scenario>) -> Host {
    let why = |name: &str| format!("[[{name}]]");
    let words = Messages {
        gantt_no_dates_to_change: why("no_dates"),
        gantt_no_locked: why("no_locked"),
        gantt_no_waiting: why("no_waiting"),
        loading: why("loading"),
        ..Messages::default()
    };
    let own = PortfolioMessages {
        missing: why("missing"),
        no_conflict: why("no_conflict"),
        no_projects: why("no_projects"),
        no_resources: why("no_resources"),
        ..PortfolioMessages::default()
    };
    Host {
        folio: folio(scenarios),
        events: Vec::new(),
        proposals: Vec::new(),
        kit: Kit::neutral(false).with_ext(words).with_ext(own),
        editable: false,
        locked: Vec::new(),
        data: Loadable::Ready(()),
        dates: None,
    }
}

fn open(host: Host, size: (f32, f32)) -> Window {
    let mut rt = Runtime::new(host, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    settle(&mut rt);
    rt.state.events.clear();
    rt
}

fn portfolio(projects: Vec<Project>) -> Portfolio {
    Portfolio::new(projects).unwrap()
}

fn one_scenario() -> Vec<Scenario> {
    vec![Scenario::new(id("plan"), "As planned", portfolio(three()))]
}

/// As planned, and with the app three weeks later and without `sun`.
fn two_scenarios() -> Vec<Scenario> {
    let mut later = three();
    later.pop();
    let later = portfolio(later)
        .moved(&id("app"), 21, &Zone::utc())
        .unwrap();
    let mut all = one_scenario();
    all.push(Scenario::new(id("later"), "App later", later));
    all
}

fn line(name: &str) -> String {
    format!("folio/project/{name}")
}

fn of_project(name: &str) -> PortfolioItem {
    PortfolioItem::Project(id(name))
}

fn choose(rt: &mut Window, name: &str) {
    assert!(rt.state.folio.select(&of_project(name)));
    settle(rt);
}

/// The words that stand in the part of the view with this key.
fn words_in(rt: &Window, key: &str) -> String {
    let texts = texts_in(rt, rect(rt, key))
        .into_iter()
        .map(|(text, _)| text);
    texts.collect::<Vec<String>>().join(" ")
}

const DATES: [&str; 8] = [
    "16 Mar 2026",
    "17 Mar 2026",
    "10 Mar 2026",
    "31 Mar 2026",
    "2 Mar 2026",
    "5 Mar 2026",
    "6 Mar 2026",
    "26 Mar 2026",
];

/// `PFV-010`, `PFV-040`, J1.1: each line says name, first and last day and the finished share, two
/// of them two overloaded days, and `sun` a date that is not kept.
#[test]
fn pfv010_each_project_has_a_line_with_its_figures() {
    let rt = open(host(one_scenario()), WIDE);
    let cases = [
        ("web", "2 Mar 2026", "6 Mar 2026", 40, Some(2)),
        ("app", "5 Mar 2026", "10 Mar 2026", 0, Some(2)),
        ("sun", "16 Mar 2026", "17 Mar 2026", 0, Some(1)),
    ];
    for (name, first, last, done, count) in cases {
        let words = words_of(&rt, &line(name));
        for part in [&format!("{name} project"), first, last] {
            assert!(words.contains(part), "{part} in {words}");
        }
        let left = numbers(&without(&words, &DATES));
        assert!(left.contains(&done), "{done} % in {words}");
        assert!(
            count.is_none_or(|count| left.contains(&count)),
            "{count:?} in {words}"
        );
        let shown = words_in(&rt, &line(name));
        assert!(shown.contains(&format!("{name} project")), "{shown}");
        assert!(there(&rt, &format!("folio/bar/{name}")));
    }
    let bar = |name: &str| rect(&rt, &format!("folio/bar/{name}"));
    assert!(bar("web")[0] < bar("app")[0] && bar("app")[0] < bar("sun")[0]);
}

/// `PFV-011`: the line of a project with a conflict is drawn otherwise above its bar than the same
/// line without one.
#[test]
fn pfv011_conflicts_are_marked_above_the_bar() {
    let calm = vec![three().remove(0), three().remove(2)];
    let mut free = open(
        host(vec![Scenario::new(
            id("plan"),
            "As planned",
            portfolio(calm),
        )]),
        WIDE,
    );
    let mut busy = open(host(one_scenario()), WIDE);
    // The colors above the middle of the bar, on Monday to Wednesday and on Thursday and Friday.
    let strip = |rt: &mut Window| {
        rt.pointer_move(2.0, 2.0);
        settle(rt);
        let (bar, row) = (rect(rt, "folio/bar/web"), rect(rt, &line("web")));
        let (top, bottom) = (row[1] + 2.0, middle(bar).1);
        let image = picture(rt);
        [[0.05, 0.3], [0.65, 0.3]].map(|[from, wide]| {
            let left = bar[0] + bar[2] * from;
            let mut all = image.part([left, top, bar[2] * wide, bottom - top]);
            all.sort_unstable();
            all.dedup();
            all
        })
    };
    let [early, late] = strip(&mut busy);
    let [calm_early, calm_late] = strip(&mut free);
    assert_ne!(late, calm_late, "a mark on Thursday and Friday");
    assert_eq!(early, calm_early, "and only there");
}

/// `PFV-012`: the axis spans the days of all scenarios, so a bar that no scenario moves keeps its
/// place when another one is shown.
#[test]
fn pfv012_all_scenarios_share_one_axis() {
    let mut rt = open(host(two_scenarios()), WIDE);
    let (web, app) = (rect(&rt, "folio/bar/web"), rect(&rt, "folio/bar/app"));
    assert!(rt.state.folio.set_scenario(&id("later")));
    settle(&mut rt);
    settle(&mut rt);
    let moved = rect(&rt, "folio/bar/app");
    let same = rect(&rt, "folio/bar/web");
    assert!((same[0] - web[0]).abs() < 1.0 && (same[2] - web[2]).abs() < 1.0);
    // `web` takes five days; the app is 21 days later.
    let day = web[2] / 5.0;
    assert!((moved[0] - app[0] - 21.0 * day).abs() < 2.0, "{moved:?}");
}

/// `PFV-013`, `PFV-033`, J2.1: with several scenarios the user chooses the shown one; the event
/// comes once, and the moved project says by how many days its end differs.
#[test]
fn pfv013_the_user_chooses_a_scenario() {
    let rt = open(host(one_scenario()), WIDE);
    assert!(!there(&rt, "folio/toolbar/item/scenario"), "only one");
    let mut rt = open(host(two_scenarios()), WIDE);
    let before = words_of(&rt, &line("app"));
    click(&mut rt, "folio/toolbar/item/scenario");
    click(&mut rt, "scenario-later");
    assert_eq!(
        rt.state.events,
        [PortfolioEvent::ScenarioChanged(id("later"))]
    );
    assert_eq!(rt.state.folio.scenario().unwrap().id, id("later"));
    let app = words_of(&rt, &line("app"));
    assert!(numbers(&without(&app, &DATES)).contains(&21), "{app}");
    assert!(!numbers(&without(&before, &DATES)).contains(&21));
    assert!(!there(&rt, &line("sun")), "the scenario does not have it");
    assert!(says(&mut rt, "As planned"), "the legend names the first");
}

/// `PFV-020`, `PFV-030`, J2.2: in the mode scenarios each project says its last day in each
/// scenario and the difference; `sun` is missing in one; all projects together have a line, too.
#[test]
fn pfv020_scenarios_stand_beside_each_other() {
    let mut rt = open(host(two_scenarios()), WIDE);
    assert_eq!(rt.state.folio.mode(), PortfolioMode::Projects);
    click(&mut rt, "folio/toolbar/scenarios");
    assert_eq!(
        rt.state.events,
        [PortfolioEvent::ModeChanged(PortfolioMode::Scenarios)]
    );
    let app = words_of(&rt, &line("app"));
    for part in ["As planned", "App later", "10 Mar 2026", "31 Mar 2026"] {
        assert!(app.contains(part), "{part} in {app}");
    }
    assert!(numbers(&without(&app, &DATES)).contains(&21), "{app}");
    assert!(words_of(&rt, &line("sun")).contains("[[missing]]"));
    assert!(!app.contains("[[missing]]"));
    let total = words_of(&rt, "folio/total") + &words_in(&rt, "folio/total");
    assert!(
        total.contains("17 Mar") && total.contains("31 Mar"),
        "{total}"
    );
}

/// `PFV-030`, J3.1: in the mode shared capacity each person has a line that says the used share and
/// the overloaded days. Mira has two of them, Bob none.
#[test]
fn pfv030_people_have_lines_with_their_load() {
    let mut rt = open(host(one_scenario()), WIDE);
    click(&mut rt, "folio/toolbar/capacity");
    assert_eq!(
        rt.state.events,
        [PortfolioEvent::ModeChanged(PortfolioMode::Capacity)]
    );
    let (mira, bob) = ("folio/resource/mira", "folio/resource/bob");
    let words = words_of(&rt, mira);
    assert!(words.contains("Mira"));
    assert!(numbers(&without(&words, &DATES)).contains(&2), "{words}");
    assert!(words_of(&rt, bob).contains("Bob"));
    let plain = |words: String| {
        let left = without(&words, &["Mira", "Bob"]);
        let letters = left.chars().filter(|sign| !sign.is_ascii_digit());
        letters.collect::<String>()
    };
    assert_ne!(plain(words_of(&rt, mira)), plain(words_of(&rt, bob)));
    press(&mut rt, Key::Tab);
    assert!(rt.state.folio.select(&PortfolioItem::Resource(id("mira"))));
    assert!(!rt.state.folio.select(&PortfolioItem::Resource(id("no"))));
}

/// `PFV-031`, J1.2: below stand the conflicts of the current line: Mira, two days, 16 hours of
/// excess (960 minutes) and both projects; `sun` has none.
#[test]
fn pfv031_the_conflicts_of_the_current_line_stand_below() {
    let mut rt = open(host(one_scenario()), WIDE);
    choose(&mut rt, "web");
    let below = words_in(&rt, "folio/below") + &words_of(&rt, "folio/below");
    for part in ["Mira", "web project", "app project"] {
        assert!(below.contains(part), "{part} in {below}");
    }
    let left = numbers(&without(&below, &DATES));
    assert!(left.contains(&2), "{below}");
    assert!(left.contains(&16) || left.contains(&960), "{below}");
    assert!(!below.contains("[[no_conflict]]"));
    choose(&mut rt, "sun");
    let below = words_in(&rt, "folio/below") + &words_of(&rt, "folio/below");
    assert!(below.contains("[[no_conflict]]"), "{below}");
}

/// `PFV-031`: of seven conflicts five are named and the two others counted. The overloaded days are
/// the Mondays of seven weeks. The host writes its dates without numbers; a conflict has one day and
/// 180 minutes of excess, so the 2 is the number of the others.
#[test]
fn pfv031_at_most_five_conflicts_are_named() {
    let tasks = (0..7).map(|week| {
        let day = 2 + 7 * week;
        (task(&format!("t{week}"), day, day + 1), 660)
    });
    let given = vec![project("busy", &mira(), tasks.collect())];
    let mut given = host(vec![Scenario::new(
        id("plan"),
        "As planned",
        portfolio(given),
    )]);
    given.dates = Some(|_| "a day".into());
    let mut rt = open(given, WIDE);
    assert_eq!(rt.state.folio.overview().unwrap().conflicts().len(), 7);
    choose(&mut rt, "busy");
    let below = words_in(&rt, "folio/below");
    assert_eq!(below.matches("Mira").count(), 5, "{below}");
    assert!(numbers(&below).contains(&2), "two others: {below}");
}

/// `PFV-031`: in the mode scenarios the conflicts are those of all scenarios with their names.
#[test]
fn pfv031_conflicts_of_all_scenarios_carry_their_names() {
    let mut other = three();
    other[1] = project("app", &mira(), vec![(task("build", 3, 4), 480)]);
    let mut all = one_scenario();
    all.push(Scenario::new(id("early"), "App early", portfolio(other)));
    let mut rt = open(host(all), WIDE);
    assert!(rt.state.folio.set_mode(PortfolioMode::Scenarios));
    choose(&mut rt, "app");
    let below = words_in(&rt, "folio/below");
    assert!(below.contains("As planned"), "{below}");
    assert!(below.contains("App early"), "{below}");
}

/// `PFV-032`, J1.3: Enter and the button open the current project, each reported once; no plan
/// changes.
#[test]
fn pfv032_opening_a_project_is_reported() {
    let mut rt = open(host(one_scenario()), WIDE);
    let before = rt.state.folio.portfolio().unwrap().plan().tasks().to_vec();
    focus(&mut rt, LIST);
    choose(&mut rt, "app");
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [PortfolioEvent::Activated(id("app"))]);
    click(&mut rt, "folio/toolbar/item/open");
    assert_eq!(rt.state.events.len(), 2);
    assert_eq!(rt.state.events[1], PortfolioEvent::Activated(id("app")));
    let after = rt.state.folio.portfolio().unwrap().plan().tasks().to_vec();
    assert_eq!(before, after);
}

/// `PFV-033`, J2: the modes are segments of one control with the other tools beside them; on a
/// phone those stand in a menu, from which a scenario is chosen.
#[test]
fn pfv033_the_tools_move_into_a_menu() {
    let rt = open(host(two_scenarios()), WIDE);
    let modes = ["projects", "scenarios", "capacity"]
        .map(|name| rect(&rt, &format!("folio/toolbar/{name}")));
    for two in modes.windows(2) {
        assert!((two[0][1] - two[1][1]).abs() < 1.0);
        let gap = two[1][0] - two[0][0] - two[0][2];
        assert!(gap.abs() <= 8.0, "segments of one control: {gap}");
    }
    let tool = rect(&rt, "folio/toolbar/item/scenario");
    assert!((middle(tool).1 - middle(modes[0]).1).abs() < 4.0);
    let mut rt = open(host(two_scenarios()), (360.0, 700.0));
    if there(&rt, "folio/toolbar/item/scenario") {
        click(&mut rt, "folio/toolbar/item/scenario");
    } else {
        click(&mut rt, "folio/toolbar/more");
        if !there(&rt, "scenario-later") {
            crate::common::choose_item(&mut rt, &PortfolioMessages::default().scenario);
        }
    }
    click(&mut rt, "scenario-later");
    assert_eq!(
        rt.state.events,
        [PortfolioEvent::ScenarioChanged(id("later"))]
    );
}

/// `PFV-040`, J4.1: the lines are one tab stop, a list with a name. The keys move the current line,
/// which is marked and told; Left and Right change the scenario, Escape leaves no current line.
#[test]
fn pfv040_one_list_with_a_current_entry() {
    let mut rt = open(host(two_scenarios()), WIDE);
    let list = get(&rt, LIST);
    assert!(list.name.contains("The projects"), "{}", list.name);
    let mut stops = Vec::new();
    for _ in 0..30 {
        press(&mut rt, Key::Tab);
        let now = focused(&rt);
        if stops.first() == Some(&now) {
            break;
        }
        stops.push(now);
    }
    let inner = |key: &&String| *key == LIST || key.starts_with("folio/project");
    assert_eq!(stops.iter().filter(inner).count(), 1, "{stops:?}");
    focus(&mut rt, LIST);
    choose(&mut rt, "web");
    for (key, want) in [
        (Key::Down, "app"),
        (Key::End, "sun"),
        (Key::Up, "app"),
        (Key::Home, "web"),
    ] {
        rt.state.events.clear();
        hush(&mut rt);
        press(&mut rt, key);
        assert_eq!(rt.state.folio.current(), Some(&of_project(want)));
        assert_eq!(
            rt.state.events,
            [PortfolioEvent::CurrentChanged(of_project(want))]
        );
        let name = format!("{want} project");
        assert!(told(&mut rt, LIST, &line(want), &name), "{want} is told");
        let all = seen(&rt);
        let chosen: Vec<&str> = all
            .iter()
            .filter(|node| node.key.starts_with("folio/project/") && node.selected == Some(true))
            .map(|node| node.key.as_str())
            .collect();
        assert_eq!(chosen, [line(want)], "one entry is marked");
    }
    for (key, want) in [(Key::Right, "later"), (Key::Left, "plan")] {
        rt.state.events.clear();
        press(&mut rt, key);
        assert_eq!(rt.state.events, [PortfolioEvent::ScenarioChanged(id(want))]);
    }
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.folio.current(), None);
}

/// `PFV-041`, J4.2: of 200 projects fewer than 60 lines are built in a window of 420 points; End
/// brings the last one into view.
#[test]
fn pfv041_only_the_lines_in_view_are_built() {
    let all = (0..200).map(|n| {
        Project::new(
            id(&format!("p{n}")),
            format!("p{n} project"),
            crate::common::plan(vec![task("x", 2, 5)], vec![]),
        )
    });
    let all = portfolio(all.collect());
    let mut rt = open(
        host(vec![Scenario::new(id("plan"), "As planned", all)]),
        (1_000.0, 420.0),
    );
    let lines = built(&rt, "folio/project/");
    assert!(lines > 0 && lines < 60, "{lines} lines");
    focus(&mut rt, LIST);
    press(&mut rt, Key::End);
    settle(&mut rt);
    let (last, list) = (rect(&rt, &line("p199")), rect(&rt, LIST));
    assert!(last[1] + last[3] <= list[1] + list[3] + 1.0, "{last:?}");
    assert!(built(&rt, "folio/project/") < 60);
}

/// `PFV-042`, J4.3: at 390 points everything of a line stands within the width, in each mode, and
/// below the name.
#[test]
fn pfv042_a_narrow_view_keeps_everything_within_its_width() {
    for (mode, key) in [
        (PortfolioMode::Projects, "folio/project/web"),
        (PortfolioMode::Scenarios, "folio/project/web"),
        (PortfolioMode::Capacity, "folio/resource/mira"),
    ] {
        let mut rt = open(host(two_scenarios()), (390.0, 800.0));
        let _ = rt.state.folio.set_mode(mode);
        settle(&mut rt);
        settle(&mut rt);
        let row = rect(&rt, key);
        let texts = texts_in(&rt, row);
        assert!(texts.len() > 1, "{key} shows its figures");
        for (text, [x, _, width, _]) in &texts {
            assert!(*x >= -0.5 && x + width <= 390.5, "{text} at {x} + {width}");
        }
        let all = rt.elements();
        for one in all.iter().filter(|one| !one.exiting) {
            let [x, y, width, height] = one.rect;
            let inside = y >= row[1] && y + height <= row[1] + row[3];
            if inside && width > 0.0 {
                assert!(x >= -0.5 && x + width <= 390.5, "{:?}", one.key);
            }
        }
        if key.ends_with("web") {
            let of = |part: &str| texts.iter().find(|(text, _)| text.contains(part));
            let name = of("web project").unwrap().1;
            let date = of("6 Mar").unwrap().1;
            assert!(date[1] > name[1], "the dates stand below the name");
        }
    }
}

/// `PFV-043`, J4.4: no projects and no people are said, loading and failed data show their presets,
/// and a scenario twice is refused and changes nothing.
#[test]
fn pfv043_empty_failed_and_repeated() {
    let empty = || vec![Scenario::new(id("plan"), "As planned", portfolio(vec![]))];
    let mut rt = open(host(empty()), WIDE);
    assert!(there(&rt, "folio/empty"));
    assert!(says(&mut rt, "[[no_projects]]"));
    let bare = Project::new(id("p"), "p", Plan::default());
    let bare = vec![Scenario::new(id("plan"), "x", portfolio(vec![bare]))];
    let mut rt = open(host(bare), WIDE);
    assert!(rt.state.folio.set_mode(PortfolioMode::Capacity));
    settle(&mut rt);
    assert!(says(&mut rt, "[[no_resources]]"));
    for (data, want) in [
        (Loadable::Loading, "[[loading]]"),
        (Loadable::Failed("No line".into()), "No line"),
    ] {
        let mut given = host(one_scenario());
        given.data = data;
        let mut rt = open(given, WIDE);
        assert!(says(&mut rt, want), "{want}");
        assert!(!there(&rt, &line("web")), "{want}");
    }
    let twice = || {
        let mut all = one_scenario();
        all.extend(one_scenario());
        all
    };
    let new = PortfolioState::new("x", twice(), Zone::utc(), CapacityRules::default());
    assert_eq!(new.err().unwrap().code(), "duplicate_id");
    let mut state = folio(two_scenarios());
    assert_eq!(
        state.set_scenarios(twice()).unwrap_err().code(),
        "duplicate_id"
    );
    assert_eq!(state.scenarios().len(), 2);
}

/// `PFV-044`, `PFV-010`: the host writes the dates.
#[test]
fn pfv044_dates_come_from_the_host() {
    let mut given = host(one_scenario());
    given.dates = Some(|date| format!("<{}>", date.day()));
    let rt = open(given, WIDE);
    let words = words_of(&rt, &line("web"));
    assert!(words.contains("<2>") && words.contains("<6>"), "{words}");
    assert!(!words.contains("2026"), "{words}");
}

fn moving() -> Host {
    let mut given = host(two_scenarios());
    given.editable = true;
    given
}

/// The width of a day on the axis: the bar of `web` takes five.
fn day(rt: &Window) -> f32 {
    rect(rt, "folio/bar/web")[2] / 5.0
}

fn the_move(rt: &Window) -> (Id, Id, i64) {
    let all = &rt.state.proposals;
    assert_eq!(all.len(), 1, "exactly one proposal: {all:?}");
    (all[0].scenario.clone(), all[0].project.clone(), all[0].days)
}

/// `PFV-051`, `PFV-055`, `PFV-058`, J5.1: a drag by seven days: a dashed bar, the new dates and the
/// days by which it is later; the other bars stay, and the old bar is pale. The app had two
/// overloaded days and has none there, which the view says. Without the overlap the figures of `web` no
/// longer speak of overload. One proposal follows, and the other scenario stays as it was.
#[test]
fn pfv051_dragging_a_bar_moves_the_project() {
    let mut rt = open(moving(), WIDE);
    let busy = words_of(&rt, &line("web"));
    let other = rt.state.folio.overviews()[1].projects().to_vec();
    let from = middle(rect(&rt, "folio/bar/app"));
    let to = (from.0 + 7.0 * day(&rt), from.1);
    let web = rect(&rt, "folio/bar/web");
    let (old, row) = (rect(&rt, "folio/bar/app"), rect(&rt, &line("app")));
    let stands_out = |rt: &mut Window| {
        let image = picture(rt);
        strength(&image.part(old), ground(&image.part(row)))
    };
    rt.pointer_move(2.0, 2.0);
    settle(&mut rt);
    let strong = stands_out(&mut rt);
    hold(&mut rt, from, to);
    let pale = stands_out(&mut rt);
    assert!(pale < strong, "the old bar is pale: {pale} and {strong}");
    assert!(there(&rt, "folio/goes"), "the new time");
    assert!(there(&rt, "folio/preview"));
    assert!(says(&mut rt, "12 Mar"), "the new first day");
    assert!(says(&mut rt, "17 Mar"), "the new last day");
    let words = words_in(&rt, "folio/preview") + &words_of(&rt, "folio/preview");
    assert!(numbers(&words).contains(&7), "{words}");
    let words = words + &words_in(&rt, "folio/goes") + &words_of(&rt, "folio/goes");
    assert!(numbers(&words).contains(&2), "overloaded days: {words}");
    assert_eq!(rect(&rt, "folio/bar/web"), web, "the axis does not move");
    assert_ne!(words_of(&rt, &line("web")), busy, "figures of the preview");
    assert!(rt.state.proposals.is_empty());
    release(&mut rt, to);
    assert_eq!(the_move(&rt), (id("plan"), id("app"), 7));
    assert_eq!(rt.state.folio.overviews()[1].projects(), other);
}

/// `PFV-052`, J5.1: a press without a drag only makes the project current.
#[test]
fn pfv052_a_press_only_selects() {
    let mut rt = open(moving(), WIDE);
    let place = middle(rect(&rt, "folio/bar/app"));
    press_at(&mut rt, place);
    assert_eq!(rt.state.folio.current(), Some(&of_project("app")));
    assert!(rt.state.proposals.is_empty());
}

/// `PFV-053`, J5.2: M, a day to the right and a week with a page key; each step is announced. The
/// buttons go by days; Escape and Cancel propose nothing.
#[test]
fn pfv053_moving_by_keys_and_buttons() {
    for (page, want) in [(Key::PageDown, 8), (Key::PageUp, -6)] {
        let mut rt = open(moving(), WIDE);
        focus(&mut rt, LIST);
        choose(&mut rt, "app");
        letter(&mut rt, "m");
        for key in [Key::Right, page.clone()] {
            hush(&mut rt);
            press(&mut rt, key);
            assert!(announced(&mut rt).contains("Mar"), "the new dates are told");
        }
        press(&mut rt, Key::Enter);
        let (_, project, days) = the_move(&rt);
        assert_eq!(project, id("app"));
        // The contract does not say which page key goes forward.
        assert!(days == want || days == 2 - want, "{page:?}: {days}");
    }
    let mut rt = open(moving(), WIDE);
    choose(&mut rt, "app");
    click(&mut rt, "folio/edit/move");
    for button in ["more", "more", "less", "apply"] {
        click(&mut rt, &format!("folio/edit/{button}"));
    }
    assert_eq!(the_move(&rt).2.abs(), 1);
    for end in ["escape", "cancel", "back"] {
        let mut rt = open(moving(), WIDE);
        focus(&mut rt, LIST);
        choose(&mut rt, "app");
        letter(&mut rt, "m");
        press(&mut rt, Key::Right);
        match end {
            "escape" => press(&mut rt, Key::Escape),
            "cancel" => click(&mut rt, "folio/edit/cancel"),
            _ => keys(&mut rt, &[Key::Left, Key::Enter]),
        }
        assert!(rt.state.proposals.is_empty(), "{end}");
        assert!(!there(&rt, "folio/preview"), "{end}");
    }
}

/// `PFV-054`, J5.3: a locked, a pending and an undated project do not move and say why.
#[test]
fn pfv054_what_does_not_move_says_why() {
    for (name, why) in [
        ("sun", "[[no_locked]]"),
        ("app", "[[no_waiting]]"),
        ("open", "[[no_dates]]"),
    ] {
        let mut all = three();
        all.push(Project::new(id("open"), "open project", Plan::default()));
        let mut given = host(vec![Scenario::new(id("plan"), "x", portfolio(all))]);
        given.editable = true;
        given.locked = ids(&["sun"]);
        let mut rt = open(given, WIDE);
        focus(&mut rt, LIST);
        choose(&mut rt, name);
        if name == "app" {
            letter(&mut rt, "m");
            keys(&mut rt, &[Key::Right, Key::Enter]);
            assert_eq!(rt.state.proposals.len(), 1);
            rt.state.proposals.clear();
        }
        letter(&mut rt, "m");
        assert!(says(&mut rt, why), "{name}: {why}");
        keys(&mut rt, &[Key::Right, Key::Enter]);
        assert!(rt.state.proposals.is_empty(), "{name}");
    }
}

/// `PFV-055`: with more than 2,000 tasks the figures wait for the answer of the host, with fewer
/// they follow the preview. The portfolio has the three tasks of `web` and `app` and `mass`. The
/// contract does not say if the summary tasks of the three projects count, so 1,990 and 2,001 tasks
/// stand here, which mean the same either way.
#[test]
fn pfv055_large_portfolios_wait_for_the_answer() {
    for (count, follows) in [(1_987, true), (1_998, false)] {
        let mut all = three();
        all.pop();
        let mass = (0..count).map(|n| task(&format!("t{n}"), 2, 3)).collect();
        let mass = crate::common::plan(mass, vec![]);
        all.push(Project::new(id("mass"), "mass project", mass));
        let mut given = host(vec![Scenario::new(id("plan"), "x", portfolio(all))]);
        given.editable = true;
        let mut rt = open(given, WIDE);
        focus(&mut rt, LIST);
        choose(&mut rt, "app");
        let busy = words_of(&rt, &line("web"));
        letter(&mut rt, "m");
        keys(&mut rt, &[Key::PageDown]);
        assert!(there(&rt, "folio/preview"));
        assert_eq!(words_of(&rt, &line("web")) != busy, follows, "{count}");
    }
}

/// `PFV-056`, J5.3: where moving is off, and in the other modes, its keys, drags and buttons are
/// not there.
#[test]
fn pfv056_moving_is_off_at_first() {
    for (editable, mode) in [
        (false, PortfolioMode::Projects),
        (true, PortfolioMode::Scenarios),
        (true, PortfolioMode::Capacity),
    ] {
        let mut given = moving();
        given.editable = editable;
        let mut rt = open(given, WIDE);
        let _ = rt.state.folio.set_mode(mode);
        settle(&mut rt);
        focus(&mut rt, LIST);
        press(&mut rt, Key::Down);
        for button in ["move", "choose", "apply"] {
            assert!(!there(&rt, &format!("folio/edit/{button}")), "{button}");
        }
        letter(&mut rt, "m");
        assert!(!there(&rt, "folio/preview"));
        keys(&mut rt, &[Key::Right, Key::Enter]);
        if mode == PortfolioMode::Projects {
            let from = middle(rect(&rt, "folio/bar/app"));
            let to = (from.0 + 7.0 * day(&rt), from.1);
            drag(&mut rt, from, to);
        }
        assert!(rt.state.proposals.is_empty(), "{mode:?}");
    }
}

/// `PFV-057`, J5.4: a finger moves only the bar of the current project.
#[test]
fn pfv057_a_finger_moves_only_the_current_project() {
    for current in [false, true] {
        let mut rt = open(moving(), WIDE);
        rt.set_touch_controls(true);
        settle(&mut rt);
        choose(&mut rt, if current { "app" } else { "web" });
        let from = middle(rect(&rt, "folio/bar/app"));
        let to = (from.0 + 7.0 * day(&rt), from.1);
        swipe(&mut rt, from, to, 1.0);
        if current {
            assert_eq!(the_move(&rt).2, 7);
        } else {
            assert!(rt.state.proposals.is_empty());
        }
    }
}

/// `PFV-057`: below the breakpoint `medium` the buttons stand below the lines.
#[test]
fn pfv057_in_a_narrow_view_the_buttons_stand_below() {
    for (size, below) in [(WIDE, false), ((600.0, 700.0), true)] {
        let mut rt = open(moving(), size);
        choose(&mut rt, "app");
        let (button, list) = (rect(&rt, "folio/edit/move"), rect(&rt, LIST));
        assert_eq!(button[1] >= list[1] + list[3] - 1.0, below, "{button:?}");
    }
}

/// `PFV-058`, J5.1: a cancelled drag proposes nothing. A waiting bar has a dashed outline. The host takes a proposal over; a refusal
/// shows its reason and leaves the plan; an answer to no open proposal is stale.
#[test]
fn pfv058_the_host_answers() {
    let mut rt = open(moving(), WIDE);
    let from = middle(rect(&rt, "folio/bar/app"));
    let to = (from.0 + 7.0 * day(&rt), from.1);
    hold(&mut rt, from, to);
    rt.cancel_pointer();
    settle(&mut rt);
    assert!(rt.state.proposals.is_empty());
    assert!(!there(&rt, "folio/preview"));

    let edge = |rt: &mut Window| {
        rt.pointer_move(2.0, 2.0);
        settle(rt);
        let bar = rect(rt, "folio/bar/app");
        picture(rt).dashes(bar)
    };
    let calm = edge(&mut rt);
    drag(&mut rt, from, to);
    let dashed = edge(&mut rt);
    assert!(dashed >= calm + 6, "a dashed outline: {calm}, {dashed}");
    let number = rt.state.proposals[0].number;
    assert_eq!(rt.state.folio.proposals(), rt.state.proposals);
    let before = rt.state.folio.portfolio().unwrap().plan().tasks().to_vec();
    hush(&mut rt);
    let answer = rt.state.folio.reject(number, "Mira is away");
    assert_eq!(answer, Applied::Accepted);
    settle(&mut rt);
    assert!(there(&rt, "folio/notice") && says(&mut rt, "Mira is away"));
    let after = rt.state.folio.portfolio().unwrap().plan().tasks().to_vec();
    assert_eq!(after, before);
    assert_eq!(rt.state.folio.reject(number, "Twice"), Applied::Stale);
    assert_eq!(rt.state.folio.accept(number), Applied::Stale);
    focus(&mut rt, LIST);
    press(&mut rt, Key::Escape);
    assert!(!there(&rt, "folio/notice"), "Escape dismisses it");

    rt.state.proposals.clear();
    drag(&mut rt, from, to);
    let number = rt.state.proposals[0].number;
    assert_eq!(rt.state.folio.accept(number), Applied::Accepted);
    let mut all = two_scenarios();
    all[0].portfolio = all[0].portfolio.moved(&id("app"), 7, &Zone::utc()).unwrap();
    rt.state.folio.set_scenarios(all).unwrap();
    settle(&mut rt);
    assert!(rt.state.folio.proposals().is_empty());
    let span = rt.state.folio.overview().unwrap().projects()[1].days;
    assert_eq!(span, Some([12, 18].map(|day| march(day).day_number())));
}

/// The figures in a line of the view: texts of one number without a word, and where they stand.
fn figures(rt: &Window, key: &str) -> Vec<(i64, [f32; 4])> {
    let all = texts_in(rt, rect(rt, key)).into_iter();
    all.filter(|(text, _)| !text.chars().any(char::is_alphabetic))
        .filter_map(|(text, place)| match numbers(&text)[..] {
            [number] => Some((number, place)),
            _ => None,
        })
        .collect()
}

fn of_mira(tasks: Vec<(rune_kit_extended::model::plan::Task, u32)>) -> Host {
    let all = portfolio(vec![project("all", &mira(), tasks)]);
    host(vec![Scenario::new(id("plan"), "As planned", all)])
}

fn at_capacity(given: Host, wide: f32) -> Window {
    let mut rt = open(given, (wide, 500.0));
    assert!(rt.state.folio.set_mode(PortfolioMode::Capacity));
    settle(&mut rt);
    settle(&mut rt);
    rt
}

/// `PFV-030`, `PFV-012`, J3.1: Mira works 480 minutes on Monday to Wednesday (100 %), 960 on
/// Thursday and Friday (200 %) and 240 on the Friday after (50 %). In a wide view twelve days have
/// columns of days. Used are 3,600 of the 4,800 minutes of ten working days: 75 %.
#[test]
fn pfv030_each_column_has_its_load_in_percent() {
    let given = of_mira(vec![
        (task("build", 2, 7), 2_400),
        (task("more", 5, 7), 960),
        (task("rest", 13, 14), 240),
    ]);
    let rt = at_capacity(given, 2_000.0);
    let key = "folio/resource/mira";
    let all = figures(&rt, key);
    let count = |want: i64| all.iter().filter(|(number, _)| *number == want).count();
    assert_eq!([count(100), count(200), count(50)], [3, 2, 1], "{all:?}");
    let words = words_of(&rt, key);
    assert!(numbers(&words).contains(&75), "the used share: {words}");
}

/// `PFV-030`, J3.1: a column with an overloaded day has a sign. Over 26 weeks the columns are longer
/// than a day. In both plans Mira has 2,400 minutes in the first week, which is 100 %; in one of
/// them 960 of these on Monday, twice what is possible. So only the sign differs.
#[test]
fn pfv030_an_overloaded_column_has_a_sign() {
    let tail = || (task("tail", 177, 178), 60);
    let even = of_mira(vec![(task("build", 2, 7), 2_400), tail()]);
    let uneven = of_mira(vec![
        (task("first", 2, 3), 960),
        (task("build", 3, 6), 1_440),
        tail(),
    ]);
    let key = "folio/resource/mira";
    let (mut even, mut uneven) = (at_capacity(even, 2_600.0), at_capacity(uneven, 2_600.0));
    let first = |rt: &Window| {
        let all = figures(rt, key).into_iter();
        let full = all.filter(|(number, _)| *number == 100);
        full.min_by(|a, b| a.1[0].total_cmp(&b.1[0]))
            .expect("the first week has 100 %")
            .1
    };
    let place = first(&even);
    assert!((first(&uneven)[0] - place[0]).abs() < 40.0, "the same week");
    let [calm, marked] = [&mut even, &mut uneven].map(|rt| {
        let row = rect(rt, key);
        picture(rt).part([place[0] - 14.0, row[1], place[2] + 28.0, row[3]])
    });
    assert!(redrawn(&calm, &marked) >= 8, "a sign, not only a color");
}

/// `PFV-012`: at most 60 columns, the smallest that have room. In a very wide view 411 days have 59
/// weeks, of which 57 are full (57 times 5 days of 480 minutes). 430 days would be 62 weeks, so the
/// columns are two weeks long.
#[test]
fn pfv012_the_axis_has_at_most_60_columns() {
    for (last, weeks) in [(412, true), (431, false)] {
        let given = of_mira(vec![
            (task("long", 2, 2 + 57 * 7), 57 * 5 * 480),
            (task("tail", last, last + 1), 60),
        ]);
        let rt = at_capacity(given, 6_000.0);
        let all = figures(&rt, "folio/resource/mira");
        let full = all.iter().filter(|(number, _)| *number == 100).count();
        assert!(full > 1 && full <= 60, "{full} columns");
        assert_eq!(full > 50, weeks, "{full} columns up to day {last}");
    }
}

/// `PFV-013`, J2.1: while another scenario than the first is shown, a project has a thin line for
/// its time in the first one. With the same scenarios in the other order the shown one is the first,
/// and nothing stands there.
#[test]
fn pfv013_a_thin_line_shows_the_first_scenario() {
    let mut turned = two_scenarios();
    turned.reverse();
    let mut with = open(host(two_scenarios()), WIDE);
    let old = rect(&with, "folio/bar/app");
    assert!(with.state.folio.set_scenario(&id("later")));
    let mut without = open(host(turned), WIDE);
    assert_eq!(without.state.folio.scenario().unwrap().id, id("later"));
    // How many points of the line of the app are drawn across the middle of its old place.
    let drawn = |rt: &mut Window| {
        settle(rt);
        settle(rt);
        let row = rect(rt, &line("app"));
        let image = picture(rt);
        let back = ground(&image.part(row));
        let across = image.part([middle(old).0, row[1], 1.0, row[3]]);
        across.iter().filter(|pixel| **pixel != back).count()
    };
    let (line, none) = (drawn(&mut with), drawn(&mut without));
    assert!(line > none, "a line at the old place: {line} and {none}");
    assert!(((line - none) as f32) < old[3], "a thin one: {line}");
}

/// `PFV-020`, J2.2: in the mode scenarios a sign stands where a day is overloaded or a date is not
/// kept. The plans differ only in the work of `web` or in the deadline of `sun`, so without a sign
/// the lines of `app` and `sun` would be the same.
#[test]
fn pfv020_overload_and_missed_dates_have_a_sign() {
    let mut calm = three();
    calm[0] = project(
        "web",
        &mira(),
        vec![(task("build", 2, 7).progress(0.4), 60)],
    );
    calm[2] = project("sun", &bob(), vec![(task("roof", 16, 18), 960)]);
    let line_of = |all: Vec<Project>, name: &str| {
        let both = ["plan", "other"].map(|one| Scenario::new(id(one), one, portfolio(all.clone())));
        let mut rt = open(host(both.to_vec()), WIDE);
        assert!(rt.state.folio.set_mode(PortfolioMode::Scenarios));
        settle(&mut rt);
        settle(&mut rt);
        let row = rect(&rt, &line(name));
        (picture(&mut rt).part(row), words_of(&rt, &line(name)))
    };
    for name in ["app", "sun"] {
        let (quiet, marked) = (line_of(calm.clone(), name), line_of(three(), name));
        assert!(redrawn(&quiet.0, &marked.0) >= 8, "a sign for {name}");
        assert_ne!(quiet.1, marked.1, "the name of {name} says it, too");
    }
}

/// `PFV-040`, J4.1: the page keys go on by more than a line and back.
#[test]
fn pfv040_the_page_keys_go_by_pages() {
    let all = (0..200).map(|n| {
        let one = crate::common::plan(vec![task("x", 2, 5)], vec![]);
        Project::new(id(&format!("p{n}")), format!("p{n} project"), one)
    });
    let all = portfolio(all.collect());
    let given = host(vec![Scenario::new(id("plan"), "As planned", all)]);
    let mut rt = open(given, (1_000.0, 420.0));
    focus(&mut rt, LIST);
    let mut go = |key: Key| {
        press(&mut rt, key);
        match rt.state.folio.current() {
            Some(PortfolioItem::Project(name)) => numbers(&name.to_string())[0],
            other => panic!("no current project: {other:?}"),
        }
    };
    assert_eq!(go(Key::Home), 0);
    let down = go(Key::PageDown);
    assert!(down > 1, "more than a line: {down}");
    let further = go(Key::PageDown);
    assert!(further > down, "{further} after {down}");
    assert!(go(Key::PageUp) < further);
}
