//! `mobile-shell@v1`: the frame of an application on a phone.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{ElementInfo, Runtime, col, text};
use rune_kit_extended::rune_kit::shell::SIDEBAR;
use rune_kit_extended::view::messages::MobileMessages;
use rune_kit_extended::view::mobile::{Destination, MobileEvent, MobileShell, MobileShellState};

use crate::support::{focused, nodes, press, settle, swipe};
use crate::tools::*;

const NAMES: [&str; 7] = ["Today", "Mail", "Plans", "People", "Files", "Notes", "Help"];
const PHONE: (f32, f32) = (390.0, 844.0);

#[derive(Clone, Copy, PartialEq)]
enum Content {
    /// 3,000 points high.
    Long,
    /// Takes the room that it gets.
    Fills,
}

struct Desk {
    shell: MobileShellState,
    places: usize,
    current: Id,
    events: Vec<MobileEvent>,
    content: Content,
    back: bool,
    /// Whether content may be loaded again, and whether that is going on.
    refresh: Option<bool>,
    badge: u32,
}

fn view(s: &Desk, cx: &mut Cx<Desk>) -> El {
    let kit = kit().with_touch_controls(true);
    let content = match s.content {
        Content::Long => col()
            .key("body")
            .w_full()
            .h(3_000.0)
            .child(text("The first line"))
            .child(col().h(2_800.0))
            .child(text("The last line").key("last")),
        Content::Fills => col()
            .key("body")
            .w_full()
            .h_full()
            .grow(1.0)
            .child(text("The first line")),
    };
    let mut shell = MobileShell::new(
        "Harbour",
        s.current.clone(),
        content,
        |s: &Desk| &s.shell,
        |s: &mut Desk| &mut s.shell,
    )
    .back(s.back)
    .on_event(|s: &mut Desk, event, _| s.events.push(event));
    for name in &NAMES[..s.places] {
        let place = Destination::new(id(name), *name, &SIDEBAR);
        shell = shell.destination(if *name == "Mail" && s.badge > 0 {
            place.badge(s.badge)
        } else {
            place
        });
    }
    if let Some(busy) = s.refresh {
        shell = shell.refresh(busy);
    }
    if s.content == Content::Fills {
        shell = shell.fills();
    }
    let mut layer = Vec::new();
    let main = shell.build(s, &kit, cx, &mut layer);
    with_layers(main, layer)
}

fn desk(places: usize) -> Desk {
    Desk {
        shell: MobileShellState::new("shell"),
        places,
        current: id("Today"),
        events: Vec::new(),
        content: Content::Long,
        back: false,
        refresh: None,
        badge: 0,
    }
}

/// A window whose edges the system covers: top, right, bottom and left.
fn window(desk: Desk, size: (f32, f32), covered: [f32; 4]) -> Runtime<Desk> {
    let mut rt = start(desk, view, size);
    rt.set_safe_area(covered);
    settle(&mut rt);
    rt
}

fn phone(desk: Desk) -> Runtime<Desk> {
    window(desk, PHONE, [59.0, 0.0, 34.0, 0.0])
}

fn words_of() -> MobileMessages {
    MobileMessages::default()
}

/// The control of a place, by its name.
fn place(rt: &Runtime<Desk>, name: &str) -> Option<ElementInfo> {
    let all = live(rt).into_iter().filter(|e| e.focusable);
    let mut all = all.filter(|e| {
        let named = e.accessible_name.as_deref().unwrap_or("");
        named == name
            || named.starts_with(&format!("{name} "))
            || named.starts_with(&format!("{name},"))
    });
    all.next()
}

fn there(rt: &Runtime<Desk>, name: &str) -> ElementInfo {
    place(rt, name).unwrap_or_else(|| panic!("no place {name}"))
}

/// The reported identities.
fn selected(rt: &Runtime<Desk>) -> Vec<&str> {
    let all = rt.state.events.iter();
    all.filter_map(|event| match event {
        MobileEvent::Selected(id) => Some(id.as_str()),
        _ => None,
    })
    .collect()
}

fn refreshes(rt: &Runtime<Desk>) -> usize {
    rt.state
        .events
        .iter()
        .filter(|event| matches!(event, MobileEvent::Refresh))
        .count()
}

/// `MOS-001`, `MOS-002`, J1.1: five places stand at the bottom, of one width and 44 points high, above
/// the covered edge, and the title stands below the covered edge above.
#[test]
fn mos001_bar_and_places_keep_clear_of_the_edges() {
    let mut rt = phone(desk(5));
    let title = text_of(&rt, "Harbour").expect("the title").rect;
    assert!(title[1] >= 59.0, "{title:?}");
    let all: Vec<[f32; 4]> = NAMES[..5]
        .iter()
        .map(|name| there(&rt, name).rect)
        .collect();
    for (at, area) in all.iter().enumerate() {
        assert!(
            area[3] >= 43.5 && area[1] + area[3] <= 844.0 - 34.0 + 0.5,
            "{area:?}"
        );
        assert!(area[1] > 844.0 / 2.0, "at the bottom");
        assert!(close(area[2], all[0][2], 1.0) && close(area[1], all[0][1], 1.0));
        assert!(at == 0 || area[0] >= all[at - 1][0] + all[at - 1][2] - 0.5);
    }
    assert!(!is_named(&rt, "button", &words_of().more));
    // The ground reaches the edge: below the places it has the color that it has between them.
    let pixels = picture(&mut rt, 390, 844);
    let color = |x: u32, y: u32| pixels[(y * 390 + x) as usize];
    let edge = color(2, 843);
    assert_eq!(edge, color(2, (844.0 - 34.0 + 2.0) as u32));
    assert_eq!(color(2, 0), color(2, 57), "the ground of the bar too");
}

/// `MOS-002`, J1.2: of seven places four stand at the bottom and three in a sheet behind a button. A
/// press there reports the place and closes the sheet.
#[test]
fn mos002_further_places_stand_in_a_sheet() {
    let mut rt = phone(desk(7));
    for (at, name) in NAMES.iter().enumerate() {
        assert_eq!(place(&rt, name).is_some(), at < 4, "{name}");
    }
    let more = named(&rt, "button", &words_of().more).rect;
    assert!(
        close(more[2], there(&rt, "Today").rect[2], 1.0),
        "the same width"
    );
    click_at(&mut rt, middle(more));
    for name in &NAMES[4..] {
        let area = there(&rt, name).rect;
        assert!(
            area[3] >= 43.5 && area[1] + area[3] <= 844.0 - 34.0 + 0.5,
            "{name} {area:?}"
        );
    }
    let at = middle(there(&rt, "Notes").rect);
    click_at(&mut rt, at);
    assert_eq!(selected(&rt), ["Notes"]);
    assert!(place(&rt, "Help").is_none(), "the sheet is closed");
    let rt = phone(desk(6));
    assert!(place(&rt, "People").is_some() && place(&rt, "Files").is_none());
}

/// `MOS-003`, `MOS-001`, J1.3: sideways all places stand in a column at the left, clear of the notch.
#[test]
fn mos003_sideways_the_places_stand_at_the_left() {
    let size = (844.0, 800.0);
    let rt = window(desk(7), size, [0.0, 59.0, 21.0, 59.0]);
    let all: Vec<[f32; 4]> = NAMES.iter().map(|name| there(&rt, name).rect).collect();
    for (at, area) in all.iter().enumerate() {
        assert!(area[0] >= 59.0 - 0.5 && area[0] < 844.0 / 3.0, "{area:?}");
        assert!(at == 0 || area[1] >= all[at - 1][1] + all[at - 1][3] - 0.5);
    }
    assert!(!is_named(&rt, "button", &words_of().more));
    let title = text_of(&rt, "Harbour").unwrap().rect;
    assert!(title[0] >= 59.0 && title[0] + title[2] <= 844.0 - 59.0);
    // 640 points are the first breakpoint: there the frame is not narrow, one point less it is.
    for (width, column) in [(640.0, true), (639.0, false)] {
        let rt = start(desk(5), view, (width, 800.0));
        let (one, two) = (there(&rt, "Today").rect, there(&rt, "Mail").rect);
        assert_eq!(two[1] >= one[1] + one[3] - 0.5, column, "{width}");
    }
}

/// `MOS-003`: where the column is too low for all places, it scrolls.
#[test]
fn mos003_a_low_column_scrolls() {
    let mut rt = window(desk(7), (844.0, 260.0), [0.0, 59.0, 21.0, 59.0]);
    let seen = |rt: &Runtime<Desk>| place(rt, "Help").is_some_and(|e| e.visible[3] > 20.0);
    assert!(!seen(&rt), "seven places of 44 points are higher than 260");
    let (x, y) = middle(there(&rt, "Mail").rect);
    rt.pointer_move(x, y);
    for _ in 0..20 {
        rt.wheel(x, y, -60.0);
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    assert!(seen(&rt));
}

/// `MOS-004`: a place shows its name, the current one is the current page, and new things are
/// counted: above 99 as `99+`, with the exact number for a screen reader.
#[test]
fn mos004_places_tell_what_they_are() {
    let mut rt = phone(desk(5));
    for name in &NAMES[..5] {
        assert!(
            text_of(&rt, name).is_some_and(|e| e.visible[3] > 5.0),
            "{name}"
        );
    }
    let current: Vec<String> = nodes(&mut rt)
        .into_iter()
        .filter(|n| n["current"] == "page")
        .map(|n| n["name"].as_str().unwrap_or("").to_owned())
        .collect();
    assert_eq!(current.len(), 1);
    assert!(current[0].contains("Today"));
    for (count, shown) in [(1, "1"), (99, "99"), (100, "99+"), (1_234, "99+")] {
        rt.state.badge = count;
        settle(&mut rt);
        assert!(text_of(&rt, shown).is_some(), "{shown}");
        let told = nodes(&mut rt).into_iter().any(|n| {
            let about = format!("{} {} {}", n["name"], n["description"], n["value"]);
            let digits = about.replace([',', '.', '\u{a0}', '\u{202f}'], "");
            about.contains("Mail") && digits.contains(&count.to_string())
        });
        assert!(told, "{count}");
    }
}

/// `MOS-004`: the current place is marked by more than its color: without colors it still differs from
/// what it is when another one is current.
#[test]
fn mos004_the_current_place_has_more_than_a_color() {
    let gray = |current: &str| {
        let mut state = desk(5);
        state.current = id(current);
        let mut rt = phone(state);
        let area = there(&rt, "Today").rect;
        let all = picture(&mut rt, 390, 844);
        let rows = area[1] as u32..(area[1] + area[3]) as u32;
        let places =
            rows.flat_map(|y| (area[0] as u32..(area[0] + area[2]) as u32).map(move |x| (x, y)));
        // Each pixel: whether it stands out from the ground of the place, which is its first color.
        let ground = all[(area[1] as u32 * 390 + 1) as usize];
        places
            .map(|(x, y)| {
                let c = all[(y * 390 + x) as usize];
                (0..3).any(|part| c[part].abs_diff(ground[part]) > 12)
            })
            .collect::<Vec<bool>>()
    };
    let (on, off) = (gray("Today"), gray("Mail"));
    let differs = on.iter().zip(&off).filter(|(a, b)| a != b).count();
    assert!(differs > 30, "only {differs} pixels have another form");
}

/// `MOS-005`, J1.1: a press reports the place, also the current one, and changes none.
#[test]
fn mos005_a_press_reports_the_place() {
    let mut rt = phone(desk(5));
    for name in ["Files", "Today"] {
        let at = middle(there(&rt, name).rect);
        click_at(&mut rt, at);
    }
    assert_eq!(selected(&rt), ["Files", "Today"]);
    assert_eq!(rt.state.events.len(), 2);
    let all = nodes(&mut rt);
    let current = all.iter().find(|n| n["current"] == "page").unwrap();
    assert!(current["name"].as_str().unwrap().contains("Today"));
}

/// `MOS-006`, J1.4: where the page can be left, the bar begins with a button that reports that.
#[test]
fn mos006_the_bar_begins_with_the_way_back() {
    let rt = phone(desk(5));
    assert!(!is_named(&rt, "button", &words_of().back));
    let mut state = desk(5);
    state.back = true;
    state.refresh = Some(false);
    let mut rt = phone(state);
    let back = named(&rt, "button", &words_of().back).rect;
    assert!(back[0] + back[2] <= text_of(&rt, "Harbour").unwrap().rect[0] + 0.5);
    assert!(back[0] < named(&rt, "button", &words_of().refresh).rect[0]);
    click_at(&mut rt, middle(back));
    assert!(matches!(rt.state.events[..], [MobileEvent::Back]));
}

fn body(rt: &Runtime<Desk>) -> [f32; 4] {
    by_key(rt, "body").expect("the content").rect
}

/// `MOS-010`, J2.1: while the keyboard is open the navigation is hidden and the content ends above it.
#[test]
fn mos010_the_keyboard_hides_the_navigation() {
    let mut state = desk(5);
    state.content = Content::Fills;
    let mut rt = phone(state);
    let before = body(&rt);
    rt.set_keyboard_inset(300.0);
    settle(&mut rt);
    assert!(
        NAMES[..5]
            .iter()
            .all(|name| place(&rt, name).is_none_or(|e| e.visible[3] < 1.0))
    );
    let area = body(&rt);
    assert!(area[1] + area[3] <= 844.0 - 300.0 + 0.5, "{area:?}");
    assert!(close(area[1], before[1], 1.0) && area[3] > 200.0);
    rt.set_keyboard_inset(0.0);
    settle(&mut rt);
    assert!(NAMES[..5].iter().all(|name| place(&rt, name).is_some()));
    assert_eq!(body(&rt), before);
}

/// `MOS-011`, J2.2: content scrolls; where it fills, it gets the room between bar and navigation.
#[test]
fn mos011_content_scrolls_or_fills() {
    let mut rt = phone(desk(5));
    let (x, y) = (195.0, 400.0);
    rt.pointer_move(x, y);
    for _ in 0..80 {
        rt.wheel(x, y, -80.0);
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    let last = by_key(&rt, "last").expect("the last line").rect;
    let bar = there(&rt, "Today").rect;
    assert!(
        last[1] > 59.0 && last[1] + last[3] <= bar[1] + 0.5,
        "{last:?}"
    );
    let mut state = desk(5);
    state.content = Content::Fills;
    let rt = phone(state);
    let (area, title) = (body(&rt), text_of(&rt, "Harbour").unwrap().rect);
    let bar = there(&rt, "Today").rect;
    assert!(area[1] >= title[1] + title[3] - 0.5 && area[1] + area[3] <= bar[1] + 0.5);
    // Bar and navigation may have a border of their own around the title and the places.
    assert!(
        area[1] - title[1] - title[3] <= 32.0 && bar[1] - area[1] - area[3] <= 32.0,
        "{area:?}"
    );
    assert!(close(area[2], 390.0, 1.0));
}

/// `MOS-020`, J2.3: content that a finger pulls down by 44 points and lets go is loaded again, once; a
/// shorter pull reports nothing. A finger has to go some points before a pull begins, so that the
/// longer pull goes 16 points more.
#[test]
fn mos020_a_pull_loads_again() {
    for (far, wanted) in [(60.0, 1), (43.0, 0), (15.0, 0)] {
        let mut state = desk(5);
        state.refresh = Some(false);
        let mut rt = phone(state);
        swipe(&mut rt, (195.0, 300.0), (195.0, 300.0 + far), 10.0);
        settle(&mut rt);
        assert_eq!(refreshes(&rt), wanted, "{far} points");
        assert_eq!(rt.state.events.len(), wanted);
    }
    let mut rt = phone(desk(5));
    swipe(&mut rt, (195.0, 300.0), (195.0, 420.0), 10.0);
    assert!(
        rt.state.events.is_empty(),
        "where the host does not allow it"
    );
}

/// `MOS-020`: a text says what will happen before the finger lets go, and going back up calls it off.
#[test]
fn mos020_a_pull_can_be_called_off() {
    use rune_kit_extended::rune::TouchPhase;
    let mut state = desk(5);
    state.refresh = Some(false);
    let mut rt = phone(state);
    let mut time = 10.0;
    let mut go = |rt: &mut Runtime<Desk>, phase: TouchPhase, y: f32| {
        rt.touch(1, phase, 195.0, y, time);
        rt.frame(1.0 / 60.0);
        time += 1.0 / 60.0;
    };
    go(&mut rt, TouchPhase::Started, 300.0);
    for step in 1..=12_u8 {
        go(&mut rt, TouchPhase::Moved, 300.0 + f32::from(step) * 10.0);
    }
    assert!(tells(&mut rt, &words_of().release));
    for step in 1..=12_u8 {
        go(&mut rt, TouchPhase::Moved, 420.0 - f32::from(step) * 10.0);
    }
    go(&mut rt, TouchPhase::Ended, 300.0);
    settle(&mut rt);
    assert!(rt.state.events.is_empty());
}

/// `MOS-021`, J2.3: a button loads again too; while the host loads, the frame says so and reports
/// nothing more.
#[test]
fn mos021_a_button_loads_again() {
    let mut state = desk(5);
    state.refresh = Some(false);
    let mut rt = phone(state);
    press_named(&mut rt, "button", &words_of().refresh);
    assert_eq!(refreshes(&rt), 1);
    rt.state.refresh = Some(true);
    rt.state.events.clear();
    settle(&mut rt);
    assert!(tells(&mut rt, &words_of().refreshing));
    swipe(&mut rt, (195.0, 300.0), (195.0, 420.0), 10.0);
    settle(&mut rt);
    let bar = text_of(&rt, "Harbour").unwrap().rect;
    let buttons: Vec<[f32; 4]> = live(&rt)
        .into_iter()
        .filter(|e| {
            e.role == "button" && e.rect[1] < bar[1] + bar[3] && e.rect[1] + e.rect[3] > bar[1]
        })
        .map(|e| e.rect)
        .collect();
    for area in buttons {
        click_at(&mut rt, middle(area));
    }
    assert!(rt.state.events.is_empty());
}

/// `MOS-030`, `MOS-021`, J2.4: each control has a name, is 44 points high and wide, and works with the
/// keyboard.
#[test]
fn mos030_controls_are_large_named_and_need_no_pointer() {
    let mut state = desk(7);
    state.back = true;
    state.refresh = Some(false);
    let mut rt = phone(state);
    assert_touch(&rt);
    let controls = live(&rt)
        .into_iter()
        .filter(|e| e.focusable && e.role == "button");
    for control in controls {
        assert!(
            control.accessible_name.is_some_and(|name| !name.is_empty()),
            "{:?}",
            control.key
        );
    }
    let wanted = [
        words_of().back,
        words_of().refresh,
        "Mail".into(),
        words_of().more,
    ];
    for name in &wanted {
        let mut found = false;
        for _ in 0..40 {
            press(&mut rt, Key::Tab);
            let now = live(&rt).into_iter().find(|e| e.focused);
            found = now.is_some_and(|e| e.accessible_name.as_deref() == Some(name.as_str()));
            if found {
                break;
            }
            // Places may share one stop of Tab and take the arrow keys.
            press(&mut rt, Key::Right);
            let now = live(&rt).into_iter().find(|e| e.focused);
            found = now.is_some_and(|e| e.accessible_name.as_deref() == Some(name.as_str()));
            if found {
                break;
            }
        }
        assert!(
            found,
            "{name} is not reached, the last stop is {}",
            focused(&rt)
        );
        press(&mut rt, Key::Enter);
    }
    let [
        MobileEvent::Back,
        MobileEvent::Refresh,
        MobileEvent::Selected(mail),
    ] = &rt.state.events[..]
    else {
        panic!("{} events", rt.state.events.len())
    };
    assert_eq!(mail.as_str(), "Mail");
    assert!(place(&rt, "Help").is_some(), "the sheet is open");
}

/// Quality, `MOS-001`: from 320 to 1,400 points no text leaves the window.
#[test]
fn mos001_every_width_fits() {
    for size in [
        (320.0, 568.0),
        (390.0, 844.0),
        (639.0, 800.0),
        (844.0, 390.0),
        (1_400.0, 900.0),
    ] {
        let mut state = desk(7);
        state.back = true;
        state.refresh = Some(false);
        state.badge = 120;
        let rt = start(state, view, size);
        assert_fits(&rt, size.0);
    }
}

/// `MOS-001`: a narrow frame keeps the bar and the places away from covered edges at its left and right
/// too.
#[test]
fn mos001_a_narrow_frame_keeps_clear_of_the_sides() {
    let mut state = desk(7);
    state.back = true;
    state.refresh = Some(false);
    let (left, right) = (40.0, 30.0);
    let rt = window(state, (480.0, 800.0), [20.0, right, 34.0, left]);
    let title = text_of(&rt, "Harbour").expect("the title").rect;
    assert!(title[0] >= left - 0.5, "{title:?}");
    let mut seen = 0;
    for e in live(&rt) {
        if e.role == "button" && e.focusable && e.visible[2] > 1.0 {
            seen += 1;
            assert!(
                e.rect[0] >= left - 0.5 && e.rect[0] + e.rect[2] <= 480.0 - right + 0.5,
                "{:?} {:?}",
                e.accessible_name,
                e.rect
            );
        }
    }
    assert!(seen >= 3, "{seen} buttons");
    for name in &NAMES[..4] {
        let area = there(&rt, name).rect;
        assert!(area[0] >= left - 0.5 && area[0] + area[2] <= 480.0 - right + 0.5);
    }
}
