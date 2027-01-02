//! `connection-states@v1` (`CNS-002` to `CNS-031`) and its journeys J1 to J5.

use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{
    Conflict, ConflictChoice, ConflictEvent, ConflictList, ConflictVersion, ConnectionState,
    ConnectionStatus, PermissionNotice, SaveState, SaveStatus, SessionExpired,
};

use crate::common::{
    Picture, bounds, drawn, has_state, id, is_there, keyed, light, like, middle, of_role,
    only_replaced, page, replaced, says, says_like, space, tab_into, text_rect, window, words,
};
use crate::support::{click, names, nodes, press};

struct App {
    build: fn(&App) -> El,
    kit: Kit,
    handler: bool,
    connection: ConnectionState,
    save: SaveState,
    conflicts: Vec<Conflict>,
    decisions: Vec<ConflictEvent>,
    calls: usize,
}

fn app(build: fn(&App) -> El) -> App {
    App {
        build,
        kit: light(),
        handler: true,
        connection: ConnectionState::Offline,
        save: SaveState::Failed { count: 3 },
        conflicts: Vec::new(),
        decisions: Vec::new(),
        calls: 0,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    page(col().w_full().child((app.build)(app)), Vec::new())
}

const SIZE: (f32, f32) = (900.0, 600.0);

fn show(app: App) -> Runtime<App> {
    window(app, view, SIZE)
}

fn connection(app: &App) -> El {
    let mut status = ConnectionStatus::new("c", app.connection).detail("Since 12:04");
    if app.handler {
        status = status.on_retry(|app: &mut App, _| app.calls += 1);
    }
    status.build(&app.kit)
}

fn save(app: &App) -> El {
    let mut status = SaveStatus::new("s", app.save).detail("Draft of today");
    if app.handler {
        status = status.on_retry(|app: &mut App, _| app.calls += 1);
    }
    status.build(&app.kit)
}

fn conflicts(app: &App) -> El {
    let mut list = ConflictList::new("k", &app.conflicts);
    if app.handler {
        list = list.on_decide(|app: &mut App, event, _| app.decisions.push(event));
    }
    list.build(&app.kit)
}

fn session(app: &App) -> El {
    let mut notice = SessionExpired::new("e").detail("After one hour");
    if app.handler {
        notice = notice.on_sign_in(|app: &mut App, _| app.calls += 1);
    }
    notice.build(&app.kit)
}

fn permission(app: &App) -> El {
    PermissionNotice::new("n", "Delete the plan", "Only owners may do this").build(&app.kit)
}

fn connected(state: ConnectionState) -> Runtime<App> {
    let mut app = app(connection);
    app.connection = state;
    show(app)
}

fn saving(state: SaveState) -> Runtime<App> {
    let mut app = app(save);
    app.save = state;
    show(app)
}

/// Presses the button with this key by pointer, Enter and Space and gives the calls after each.
fn three_ways(rt: &mut Runtime<App>, key: &str) -> [usize; 3] {
    click(rt, key);
    let first = rt.state.calls;
    tab_into(rt, key);
    press(rt, Key::Enter);
    let second = rt.state.calls;
    space(rt);
    [first, second, rt.state.calls]
}

/// `CNS-004`, `CNS-005`, `CNS-010`, J1: three states, and only offline offers to try again.
#[test]
fn cns010_j1_going_offline() {
    let texts = Messages::default();
    let all = [
        (ConnectionState::Online, &texts.connection_online),
        (ConnectionState::Connecting, &texts.connection_connecting),
        (ConnectionState::Offline, &texts.connection_offline),
    ];
    for (state, text) in all {
        let mut rt = connected(state);
        assert!(
            drawn(&mut rt).iter().any(|t| t.contains(text.as_str())),
            "{text}"
        );
        assert!(says(&mut rt, "Since 12:04"));
        for (_, other) in all.iter().filter(|(_, other)| *other != text) {
            assert!(!drawn(&mut rt).iter().any(|t| t == *other), "{other}");
        }
        assert_eq!(names(&mut rt, "status").len(), 1, "{text}");
        let button = is_there(&rt, "c/retry");
        assert_eq!(button, matches!(state, ConnectionState::Offline));
        assert_eq!(names(&mut rt, "button").len(), usize::from(button));
    }
    let mut rt = connected(ConnectionState::Offline);
    assert_eq!(three_ways(&mut rt, "c/retry"), [1, 2, 3]);
}

/// `CNS-004`, `CNS-011`, `CNS-012`, J2: all but saved show their count; failed is an alert.
#[test]
fn cns011_j2_saving() {
    let texts = Messages::default();
    let all = [
        (SaveState::Saving { count: 17 }, &texts.save_saving),
        (SaveState::Waiting { count: 17 }, &texts.save_waiting),
        (SaveState::Failed { count: 17 }, &texts.save_failed),
        (SaveState::Saved, &texts.save_saved),
    ];
    for (state, text) in all {
        let (failed, saved) = (
            matches!(state, SaveState::Failed { .. }),
            matches!(state, SaveState::Saved),
        );
        let mut rt = saving(state);
        let shown = drawn(&mut rt);
        assert!(shown.iter().any(|t| like(text, t)), "{text}: {shown:?}");
        assert_eq!(shown.iter().any(|t| t.contains("17")), !saved, "{shown:?}");
        // `save_saved` appears in the state saved only (`CNS-012`).
        let named = shown.iter().any(|t| t.contains(texts.save_saved.as_str()));
        assert_eq!(named, saved, "{shown:?}");
        let role = if failed { "alert" } else { "status" };
        let node = of_role(&mut rt, role);
        assert!(!node.is_null());
        assert_eq!(is_there(&rt, "s/retry"), failed);
        assert_eq!(names(&mut rt, "button").len(), usize::from(failed));
        if !failed {
            assert!(names(&mut rt, "alert").is_empty());
        }
    }
    let mut rt = saving(SaveState::Failed { count: 1 });
    assert_eq!(three_ways(&mut rt, "s/retry"), [1, 2, 3]);
}

fn version(value: &str, detail: &str) -> ConflictVersion {
    let mut version = ConflictVersion::new(value);
    version.detail = Some(detail.to_owned());
    version
}

fn two() -> Vec<Conflict> {
    vec![
        Conflict::new(
            id("name"),
            "Name of the plan",
            version("Alpha", "You, 12:01"),
            version("Omega", "Ada, 12:03"),
        ),
        Conflict::new(
            id("due"),
            "Due date",
            version("1 May", "You, 12:02"),
            version("7 May", "Bo, 12:04"),
        ),
    ]
}

/// `CNS-020` to `CNS-023`, J3: both values side by side, one event each, nothing decided here.
#[test]
fn cns020_j3_a_conflict() {
    let texts = Messages::default();
    let mut app = app(conflicts);
    app.conflicts = two();
    let mut rt = show(app);
    for (mine, theirs) in [("Alpha", "Omega"), ("1 May", "7 May")] {
        let (a, b) = (text_rect(&mut rt, mine), text_rect(&mut rt, theirs));
        assert!((middle(a).1 - middle(b).1).abs() < 4.0, "{a:?} {b:?}");
        assert!(a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0], "side by side");
    }
    for text in ["Name of the plan", "You, 12:01", "Ada, 12:03", "Bo, 12:04"] {
        assert!(drawn(&mut rt).iter().any(|t| t.contains(text)), "{text}");
    }
    for heading in [&texts.conflict_mine, &texts.conflict_theirs] {
        let count = drawn(&mut rt).iter().filter(|t| *t == heading).count();
        assert_eq!(count, 2, "{heading}");
    }
    let status = of_role(&mut rt, "status");
    let told = words(&status["name"]) + &words(&status["value"]);
    let all = drawn(&mut rt);
    let fits = |t: &str| like(&texts.conflicts, t) && t.contains('2');
    assert!(fits(&told) || all.iter().any(|t| fits(t)), "{status}");
    for (name, title) in [("name", "Name of the plan"), ("due", "Due date")] {
        for side in ["mine", "theirs"] {
            let node = keyed(&mut rt, &format!("k/conflict/{name}/{side}"));
            assert_eq!(node["role"], "button");
            assert!(words(&node["name"]).contains(title), "{node}");
        }
    }
    click(&mut rt, "k/conflict/name/mine");
    tab_into(&mut rt, "k/conflict/due/theirs");
    press(&mut rt, Key::Enter);
    let got: Vec<_> = rt
        .state
        .decisions
        .iter()
        .map(|d| (d.id.as_str(), d.choice))
        .collect();
    assert!(
        matches!(
            got[..],
            [
                ("name", ConflictChoice::KeepMine),
                ("due", ConflictChoice::TakeTheirs)
            ]
        ),
        "one event each"
    );
    assert!(
        says(&mut rt, "Alpha") && says(&mut rt, "7 May"),
        "both stay"
    );
    rt.state.conflicts.clear();
    crate::support::settle(&mut rt);
    assert!(drawn(&mut rt).is_empty(), "then nothing shows");
    assert!(nodes(&mut rt).iter().all(|n| n["role"] != "button"));
}

/// `CNS-030`, J4.1: the notice names the action and the reason.
#[test]
fn cns030_j4_refused() {
    let mut rt = show(app(permission));
    let all = drawn(&mut rt).join("\n");
    assert!(
        all.contains("Delete the plan") && all.contains("Only owners may do this"),
        "{all}"
    );
    assert!(says_like(&mut rt, &Messages::default().permission_denied));
}

/// `CNS-004`, `CNS-005`, `CNS-031`, J4.2: the expired session is an alert and offers sign-in.
#[test]
fn cns031_j4_signed_out() {
    let texts = Messages::default();
    let mut rt = show(app(session));
    of_role(&mut rt, "alert");
    assert!(says(&mut rt, &texts.session_expired) && says(&mut rt, "After one hour"));
    let button = keyed(&mut rt, "e/sign-in");
    assert_eq!(button["role"], "button");
    assert!(
        words(&button["name"]).contains(texts.sign_in.as_str()),
        "{button}"
    );
    assert_eq!(three_ways(&mut rt, "e/sign-in"), [1, 2, 3]);
}

/// `CNS-005`: without a handler each button is there, but disabled.
#[test]
fn cns005_without_a_handler_buttons_are_disabled() {
    type Buttons = (fn(&App) -> El, &'static [&'static str]);
    let all: [Buttons; 4] = [
        (connection, &["c/retry"]),
        (save, &["s/retry"]),
        (session, &["e/sign-in"]),
        (
            conflicts,
            &["k/conflict/name/mine", "k/conflict/due/theirs"],
        ),
    ];
    for (build, keys) in all {
        let mut app = app(build);
        app.handler = false;
        app.conflicts = two();
        let mut rt = show(app);
        for key in keys {
            let node = keyed(&mut rt, key);
            assert!(has_state(&node, "disabled"), "{node}");
        }
        press(&mut rt, Key::Tab);
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.calls + rt.state.decisions.len(), 0);
    }
}

/// `CNS-002`, J5: with other messages only the texts of the host are left.
#[test]
fn cns002_j5_texts_come_from_the_messages() {
    let mut texts = Messages::default();
    let before = replaced!(
        texts,
        connection_online,
        connection_connecting,
        connection_offline,
        save_saved,
        save_saving,
        save_waiting,
        save_failed,
        retry,
        conflicts,
        conflict_mine,
        conflict_theirs,
        conflict_keep_mine,
        conflict_take_theirs,
        conflict_decision,
        permission_denied,
        session_expired,
        sign_in
    );
    for (connection_state, save_state) in [
        (ConnectionState::Online, SaveState::Saved),
        (ConnectionState::Connecting, SaveState::Saving { count: 2 }),
        (ConnectionState::Offline, SaveState::Waiting { count: 2 }),
        (ConnectionState::Offline, SaveState::Failed { count: 2 }),
    ] {
        for build in [connection, save, session, permission, conflicts] {
            let mut app = app(build);
            app.kit = light().with_ext(texts.clone());
            (app.connection, app.save) = (connection_state, save_state);
            app.conflicts = vec![Conflict::new(
                id("x"),
                "№1",
                ConflictVersion::new("1"),
                ConflictVersion::new("2"),
            )];
            only_replaced(&mut show(app), &before);
        }
    }
}

/// `CNS-003`: each state is told by text and by a sign of its own shape.
///
/// All that is drawn in the line of the text, but is neither text nor a button, is the sign. Its
/// shape are the pixels that differ from the ground, whatever their color, moved to its corner.
#[test]
fn cns003_signs_have_their_own_shape() {
    let texts = Messages::default();
    let connections = [
        (ConnectionState::Online, &texts.connection_online),
        (ConnectionState::Connecting, &texts.connection_connecting),
        (ConnectionState::Offline, &texts.connection_offline),
    ]
    .map(|(state, text)| sign(&mut connected(state), text));
    let saves = [
        (SaveState::Saved, &texts.save_saved),
        (SaveState::Saving { count: 1 }, &texts.save_saving),
        (SaveState::Waiting { count: 1 }, &texts.save_waiting),
        (SaveState::Failed { count: 1 }, &texts.save_failed),
    ]
    .map(|(state, text)| sign(&mut saving(state), text));
    let mut contested = app(conflicts);
    contested.conflicts = two();
    let notices = [
        (contested, &texts.conflicts),
        (app(permission), &texts.permission_denied),
        (app(session), &texts.session_expired),
    ]
    .map(|(app, text)| without_edges(sign(&mut show(app), text)));
    for group in [&connections[..], &saves[..], &notices[..]] {
        for (at, one) in group.iter().enumerate() {
            assert!(!one.is_empty(), "no sign for state {at}");
            assert!(group[at + 1..].iter().all(|other| other != one), "{at}");
        }
    }
}

/// Without the columns that are full from top to bottom, which are the edges of a box.
fn without_edges(sign: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    let height = sign.iter().map(|p| p.1 + 1).max().unwrap_or(0);
    let full = |x: usize| sign.iter().filter(|p| p.0 == x).count() == height;
    let edges: Vec<_> = sign.iter().map(|p| p.0).filter(|x| full(*x)).collect();
    let left: Vec<_> = sign.into_iter().filter(|p| !edges.contains(&p.0)).collect();
    let (x, y) = (
        left.iter().map(|p| p.0).min().unwrap_or(0),
        left.iter().map(|p| p.1).min().unwrap_or(0),
    );
    left.into_iter().map(|p| (p.0 - x, p.1 - y)).collect()
}

/// The places of the pixels of a sign in the line of this text, counted from its corner.
#[allow(clippy::cast_precision_loss)]
fn sign(rt: &mut Runtime<App>, text: &str) -> Vec<(usize, usize)> {
    let shown = drawn(rt);
    let whole = shown
        .iter()
        .find(|t| like(text, t))
        .expect("the text")
        .clone();
    let [_, top, _, height] = text_rect(rt, &whole);
    let mut taken: Vec<[f32; 4]> = rt
        .elements()
        .iter()
        .filter(|e| e.text.is_some())
        .map(|e| e.rect)
        .collect();
    let buttons = nodes(rt);
    taken.extend(buttons.iter().filter(|n| n["role"] == "button").map(bounds));
    let picture = Picture::of(rt, SIZE);
    let free = |x: usize, y: usize| {
        let (x, y) = (x as f32 / 2.0, y as f32 / 2.0);
        y >= top
            && y < top + height
            && !taken.iter().any(|[left, top, width, height]| {
                x >= left - 1.0 && x <= left + width + 1.0 && y >= *top && y <= top + height
            })
    };
    // The middle of the line, which is far longer than a sign, lies on the ground.
    let mut line = Vec::new();
    for y in 0..picture.height {
        for x in 0..picture.width {
            if free(x, y) {
                line.push((x, y, picture.at(x, y)));
            }
        }
    }
    let ground = line[line.len() / 2].2;
    let differs = |color: [u8; 3]| color.iter().zip(ground).any(|(a, b)| a.abs_diff(b) > 24);
    line.retain(|(_, _, color)| differs(*color));
    let left = line.iter().map(|p| p.0).min().unwrap_or(0);
    let top = line.iter().map(|p| p.1).min().unwrap_or(0);
    line.into_iter()
        .map(|(x, y, _)| (x - left, y - top))
        .collect()
}

/// `CNS-004`: only the failed save and the expired session interrupt with an alert.
#[test]
fn cns004_roles() {
    let roles = |mut rt: Runtime<App>| {
        let all = nodes(&mut rt);
        let count = |role: &str| all.iter().filter(|n| n["role"] == role).count();
        (count("status") > 0, count("alert") > 0)
    };
    let (status, alert) = ((true, false), (false, true));
    assert_eq!(roles(connected(ConnectionState::Online)), status);
    assert_eq!(roles(connected(ConnectionState::Connecting)), status);
    assert_eq!(roles(connected(ConnectionState::Offline)), status);
    assert_eq!(roles(saving(SaveState::Saved)), status);
    assert_eq!(roles(saving(SaveState::Saving { count: 1 })), status);
    assert_eq!(roles(saving(SaveState::Waiting { count: 1 })), status);
    assert_eq!(roles(saving(SaveState::Failed { count: 1 })).1, alert.1);
    assert_eq!(roles(show(app(session))).1, alert.1);
}

/// `CNS-012`: also with a text of the host's own, `saved` is said in its state only.
#[test]
fn cns012_saved_is_said_when_it_is_saved() {
    let texts = Messages {
        save_saved: "All is safe".to_owned(),
        ..Messages::default()
    };
    for (state, wanted) in [
        (SaveState::Saved, true),
        (SaveState::Saving { count: 0 }, false),
        (SaveState::Waiting { count: 0 }, false),
        (SaveState::Failed { count: 0 }, false),
    ] {
        let mut app = app(save);
        app.save = state;
        app.kit = light().with_ext(texts.clone());
        assert_eq!(says(&mut show(app), "All is safe"), wanted);
    }
}

/// `CNS-021`: each of the four decisions is told with its identity and choice.
#[test]
fn cns021_each_decision_is_told() {
    for (name, side) in [
        ("name", "mine"),
        ("name", "theirs"),
        ("due", "mine"),
        ("due", "theirs"),
    ] {
        let mut app = app(conflicts);
        app.conflicts = two();
        let mut rt = show(app);
        click(&mut rt, &format!("k/conflict/{name}/{side}"));
        let [decision] = &rt.state.decisions[..] else {
            panic!("one event");
        };
        assert_eq!(decision.id.as_str(), name);
        assert_eq!(
            matches!(decision.choice, ConflictChoice::KeepMine),
            side == "mine"
        );
        assert_eq!(rt.state.conflicts.len(), 2);
    }
}

/// `CNS-022`: the number of conflicts is a status, and without conflicts there is nothing.
#[test]
fn cns022_the_number_is_a_status() {
    for count in [0, 1, 2] {
        let mut app = app(conflicts);
        app.conflicts = two();
        app.conflicts.truncate(count);
        let mut rt = show(app);
        if count == 0 {
            assert!(drawn(&mut rt).is_empty());
            assert!(names(&mut rt, "status").is_empty());
            continue;
        }
        let text = Messages::default().conflicts;
        let all = crate::common::told(&mut rt);
        let fits = |t: &String| like(&text, t) && t.contains(&count.to_string());
        assert!(all.iter().any(fits), "{all:?}");
    }
}

/// `CNS-023`: the names of all decision buttons differ, as each holds the title of its conflict.
#[test]
fn cns023_decisions_name_their_conflict() {
    let texts = Messages::default();
    let mut app = app(conflicts);
    app.conflicts = two();
    let mut rt = show(app);
    let all = names(&mut rt, "button");
    assert_eq!(all.len(), 4, "{all:?}");
    for title in ["Name of the plan", "Due date"] {
        for choice in [&texts.conflict_keep_mine, &texts.conflict_take_theirs] {
            let fits = |n: &&String| n.contains(title) && n.contains(choice.as_str());
            assert_eq!(
                all.iter().filter(fits).count(),
                1,
                "{title} {choice}: {all:?}"
            );
        }
    }
}
