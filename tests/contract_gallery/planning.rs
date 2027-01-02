//! `gallery-application@v7`: the pages of the made-up project and the board: plan, calendar, resources,
//! network and capacity, and what their host decides.

use rune_kit_extended::model::plan::Plan;
use rune_kit_extended::rune::{ElementInfo, Key};

use crate::common::{
    Window, at, choose, drag, element, get, go, inside, middle, page_words, push, push_named,
    words_in,
};
use crate::support::{press, press_with, type_text};

fn plan(rt: &Window) -> Plan {
    rt.state
        .benches()
        .project()
        .expect("no project")
        .plan()
        .clone()
}

/// The row of the plan with this task, in the component with the key `gantt`.
fn row(rt: &Window, title: &str) -> String {
    let rows = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.path.contains("gantt/row/"));
    let mut paths: Vec<String> = rows.map(|e| e.path).collect();
    paths.sort_by_key(String::len);
    let found = paths.iter().find(|p| {
        words_in(rt, p).contains(title)
            || get(rt, p)
                .accessible_name
                .is_some_and(|n| n.contains(title))
    });
    found.unwrap_or_else(|| panic!("no row {title}")).clone()
}

fn told(rt: &Window, title: &str) -> String {
    let path = row(rt, title);
    format!(
        "{:?} {}",
        get(rt, &path).accessible_name,
        words_in(rt, &path)
    )
}

/// Moves the task by a day, with the keys of `gantt-editing`: M, Right, Enter.
fn move_a_day(rt: &mut Window, title: &str) {
    let path = row(rt, title);
    push(rt, &path);
    type_text(rt, "m");
    press(rt, Key::Right);
    press(rt, Key::Enter);
}

/// `GAL-050`, J5.6: with "Ask me" a change waits for the answer, and an accepted one shows in the calendar
/// too.
#[test]
fn gal050_a_change_waits_for_the_answer() {
    let mut rt = at("#planning");
    let first = told(&rt, "Interface");
    choose(&mut rt, "Host", "Ask me");
    move_a_day(&mut rt, "Interface");
    push_named(&mut rt, "Refuse change");
    assert_eq!(told(&rt, "Interface"), first, "a refused change stays");
    go(&mut rt, "#calendar");
    let before = page_words(&rt);

    go(&mut rt, "#planning");
    move_a_day(&mut rt, "Interface");
    push_named(&mut rt, "Accept change");
    assert!(!words_in(&rt, "planning/said").trim().is_empty());
    assert_ne!(
        told(&rt, "Interface"),
        first,
        "an accepted change does not show"
    );
    go(&mut rt, "#calendar");
    assert_ne!(page_words(&rt), before, "the calendar shows the old date");
}

/// `GAL-050`, `GAL-194`: "Accept" is the choice at start, "Refuse" takes each change back, and the button to
/// reset brings back the plan.
#[test]
fn gal050_the_host_accepts_or_refuses() {
    let mut rt = at("#planning");
    let first = told(&rt, "Interface");
    assert!(
        element(&rt, "planning/reset").is_none_or(|e| e.disabled),
        "reset without a change"
    );
    move_a_day(&mut rt, "Interface");
    let moved = told(&rt, "Interface");
    assert_ne!(moved, first, "the host does not accept at start");
    choose(&mut rt, "Host", "Refuse");
    move_a_day(&mut rt, "Interface");
    assert_eq!(told(&rt, "Interface"), moved);
    push(&mut rt, "planning/reset");
    assert_eq!(
        told(&rt, "Interface"),
        first,
        "reset does not bring the plan back"
    );
}

/// `GAL-050`, J5.6: a phase is folded by keyboard.
#[test]
fn gal050_a_phase_is_folded_by_keyboard() {
    let mut rt = at("#planning");
    let count = |rt: &Window| {
        let all = rt
            .elements()
            .into_iter()
            .filter(|e| !e.exiting && e.role == "row" && e.path.contains("gantt"));
        all.count()
    };
    let rows = count(&rt);
    let phase = row(&rt, "Design");
    push(&mut rt, &phase);
    press(&mut rt, Key::Left);
    assert!(count(&rt) < rows, "the phase is not folded");
    press(&mut rt, Key::Right);
    assert_eq!(count(&rt), rows);
}

/// `GAL-050`: the current task stays from one view to the other.
#[test]
fn gal050_the_current_task_stays() {
    let mut rt = at("#planning");
    let path = row(&rt, "Interface");
    push(&mut rt, &path);
    for page in ["#roadmap", "#calendar", "#resources"] {
        go(&mut rt, page);
    }
    go(&mut rt, "#planning");
    let chosen = get(&rt, &row(&rt, "Interface"));
    assert!(
        chosen.item_selected || {
            let key = chosen.key.clone().unwrap_or_else(|| chosen.path.clone());
            crate::support_states(&rt, &key)
                .iter()
                .any(|s| s.contains("selected"))
        }
    );
}

/// `GAL-062`, J7.3: "Network" and "Capacity" open with the plan of "Project" and its accepted changes.
#[test]
fn gal062_network_and_capacity_show_the_changed_plan() {
    let untouched = at("#network");
    let mut rt = at("#project");
    let before = plan(&rt);
    let bar = rt.elements().into_iter().find(|e| {
        !e.exiting && e.path.contains("/row/") && e.role == "row" && crate::common::is_seen(e) && {
            let task = e.path.rsplit("/row/").next().unwrap();
            let id = rune_kit_extended::model::base::Id::new(task.split('/').next().unwrap());
            before
                .task(&id)
                .is_some_and(|t| !t.is_milestone() && t.parent_id().is_some())
        }
    });
    push(
        &mut rt,
        &bar.expect("no task in the plan of the project").path,
    );
    type_text(&mut rt, "m");
    for _ in 0..3 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    assert!(
        format!("{:?}", plan(&rt).tasks()) != format!("{:?}", before.tasks()),
        "the host of the project takes no change"
    );
    assert!(rt.state.benches().project().unwrap().is_changed());
    go(&mut rt, "#network");
    assert_ne!(
        page_words(&rt),
        page_words(&untouched),
        "the network shows the old plan"
    );
    let capacity = at("#capacity");
    go(&mut rt, "#capacity");
    assert_ne!(
        page_words(&rt),
        page_words(&capacity),
        "the capacity shows the old plan"
    );
}

/// The key of the list with the cards of a column, found by its heading.
fn column(rt: &Window, title: &str) -> [f32; 4] {
    let all = rt.elements().into_iter().filter(|e| {
        !e.exiting
            && e.path
                .rsplit_once("/column/")
                .is_some_and(|(_, id)| !id.contains('/'))
    });
    let found = all.filter(|e| {
        words_in(rt, &e.path).contains(title)
            || e.accessible_name
                .as_deref()
                .is_some_and(|n| n.contains(title))
    });
    found
        .last()
        .unwrap_or_else(|| panic!("no column {title}"))
        .rect
}

fn cards(rt: &Window, title: &str) -> Vec<ElementInfo> {
    let place = column(rt, title);
    let inner = |e: &ElementInfo| {
        let (x, _) = middle(e.rect);
        place[0] <= x && x <= place[0] + place[2]
    };
    let all = rt.elements().into_iter().filter(|e| {
        !e.exiting
            && e.path
                .rsplit_once("/card/")
                .is_some_and(|(_, id)| !id.contains('/'))
    });
    all.filter(inner).collect()
}

fn drag_card(rt: &mut Window, from: &str, to: &str) -> String {
    let card = cards(rt, from)
        .first()
        .expect("the column is empty")
        .clone();
    let place = column(rt, to);
    drag(
        rt,
        middle(card.rect),
        (middle(place).0, place[1] + place[3] * 0.4),
    );
    card.key.clone().unwrap_or(card.path)
}

/// `GAL-061`, `GAL-012`, J7.1: the host accepts a move to "Doing", refuses one from "To do" to "Done" with its reason,
/// and the last move can be undone.
#[test]
fn gal061_the_board_decides_about_moves() {
    let mut rt = at("#board");
    assert_eq!(
        ["To do", "Doing", "Done"]
            .iter()
            .map(|c| cards(&rt, c).len())
            .sum::<usize>(),
        7
    );
    let (todo, doing) = (cards(&rt, "To do").len(), cards(&rt, "Doing").len());
    drag_card(&mut rt, "To do", "Doing");
    assert!(
        words_in(&rt, "board/said").contains("Accepted"),
        "{}",
        words_in(&rt, "board/said")
    );
    assert_eq!(
        (cards(&rt, "To do").len(), cards(&rt, "Doing").len()),
        (todo - 1, doing + 1)
    );
    let done = cards(&rt, "Done").len();
    drag_card(&mut rt, "To do", "Done");
    let said = words_in(&rt, "board/said");
    assert!(said.contains("Refused"), "{said}");
    assert!(said.trim().len() > "Refused".len() + 2, "no reason: {said}");
    assert_eq!(
        (cards(&rt, "To do").len(), cards(&rt, "Done").len()),
        (todo - 1, done)
    );
    push(&mut rt, "board-undo");
    assert_eq!(
        (cards(&rt, "To do").len(), cards(&rt, "Doing").len()),
        (todo, doing)
    );
}

/// `GAL-061`, `GAL-009`: a card moves by keyboard too: M, Right, Enter.
#[test]
fn gal061_a_card_moves_by_keyboard() {
    let mut rt = at("#board");
    let (todo, doing) = (cards(&rt, "To do").len(), cards(&rt, "Doing").len());
    let card = cards(&rt, "To do")[0].path.clone();
    push(&mut rt, &card);
    type_text(&mut rt, "m");
    for key in [Key::Right, Key::Enter] {
        press(&mut rt, key);
    }
    assert!(words_in(&rt, "board/said").contains("Accepted"));
    assert_eq!(
        (cards(&rt, "To do").len(), cards(&rt, "Doing").len()),
        (todo - 1, doing + 1)
    );
}

/// What the cells of the open page tell, without what only the choice of a cell changes.
fn work(rt: &Window) -> Vec<String> {
    let all = inside(rt, &format!("page/{}", rt.state.page().id())).into_iter();
    let cells = all.filter(|e| e.role == "gridcell" && !e.exiting);
    let words = cells.map(|e| e.accessible_name.or(e.text).unwrap_or_default());
    words
        .filter(|w| w.contains(|c: char| c.is_ascii_digit()))
        .collect()
}

/// `GAL-195`, `GAL-194`, J8.4: on "Resources" the page says what changed, keeps the change to its own data,
/// and can bring back what stood there.
#[test]
fn gal195_resources_change_only_their_page() {
    let mut rt = at("#resources");
    let before = page_words(&rt);
    let first = work(&rt);
    assert!(!first.is_empty(), "no cell with work");
    assert!(
        element(&rt, "resources/reset").is_none_or(|e| e.disabled),
        "reset without a change"
    );
    // Work is chosen with the buttons of the view: give it to the person below.
    let down = |rt: &Window, part: &str| {
        let all = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.path.ends_with(&format!("/edit/{part}")));
        all.map(|e| e.path)
    };
    let grid = inside(&rt, "page/resources").into_iter().find(|e| {
        e.role == "gridcell" && {
            e.accessible_name
                .as_deref()
                .unwrap_or_default()
                .chars()
                .any(|c| c.is_ascii_digit())
        }
    });
    push(&mut rt, &grid.expect("no cell with work").path);
    match down(&rt, "move") {
        Some(button) if !get(&rt, &button).disabled => push(&mut rt, &button),
        _ => type_text(&mut rt, "m"),
    }
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_ne!(page_words(&rt), before, "the work is not given away");
    assert_ne!(work(&rt), first, "the cells stay as they were");
    push(&mut rt, "resources/reset");
    assert_eq!(work(&rt), first, "the button does not bring back the start");
    go(&mut rt, "#planning");
    let (fresh, now) = (at("#planning"), page_words(&rt));
    assert_eq!(page_words(&fresh), now, "the change reaches another page");
}

/// Presses the button of a change in the view, or its key where the button has no room.
fn begin(rt: &mut Window, button: &str, key: &str) {
    let tail = format!("/edit/{button}");
    let all = rt.elements().into_iter();
    let found = all
        .filter(|e| !e.exiting && !e.disabled)
        .find(|e| e.path.ends_with(&tail));
    match found {
        Some(found) => push(rt, &found.path),
        None => type_text(rt, key),
    }
}

/// The largest part of the page that takes the keyboard: the component itself.
fn component(rt: &Window, page: &str) -> String {
    let all = inside(rt, &format!("page/{page}")).into_iter();
    let size = |e: &ElementInfo| e.rect[2] * e.rect[3];
    let largest = all
        .filter(|e| e.focusable)
        .max_by(|a, b| size(a).total_cmp(&size(b)));
    largest.expect("nothing takes the keyboard").path
}

/// The change stays on its page, the button that brings back the start is there only after it, and the plan
/// of the other pages stays.
fn stays_on_its_page(page: &str, change: fn(&mut Window)) {
    let mut rt = at(&format!("#{page}"));
    let reset = format!("{page}/reset");
    let rests = |rt: &Window| element(rt, &reset).is_none_or(|e| e.disabled);
    assert!(rests(&rt), "{page}: reset without a change");
    let before = page_words(&rt);
    change(&mut rt);
    assert_ne!(page_words(&rt), before, "{page}: nothing changes");
    assert!(!rests(&rt), "{page}: no button brings back the start");
    push(&mut rt, &reset);
    assert!(rests(&rt), "{page}: the button stays after the reset");
    change(&mut rt);
    go(&mut rt, "#project");
    let fresh = at("#project");
    assert_eq!(
        format!("{:?}", plan(&rt)),
        format!("{:?}", plan(&fresh)),
        "{page}: the change reaches the page Project"
    );
}

/// `GAL-195`, `GAL-194`: on "Network" the host takes a change, here a deleted task, for that page only.
#[test]
fn gal195_the_network_changes_only_its_page() {
    stays_on_its_page("network", |rt| {
        let view = component(rt, "network");
        push(rt, &view);
        // N chooses the next critical task (`task-network@v2`, keys).
        type_text(rt, "n");
        press(rt, Key::Delete);
    });
}

/// `GAL-195`, `GAL-194`: on "Capacity" the host takes moved work for that page only.
#[test]
fn gal195_the_capacity_changes_only_its_page() {
    stays_on_its_page("capacity", |rt| {
        let view = component(rt, "capacity");
        push(rt, &view);
        // N goes to the next work above the limit, Enter to its tasks (`capacity-analysis@v2`, keys).
        type_text(rt, "n");
        press(rt, Key::Enter);
        begin(rt, "move", "v");
        press(rt, Key::Right);
        press(rt, Key::Enter);
    });
}

/// `GAL-195`, `GAL-194`: on "Portfolio" the host takes a moved project for that page only.
#[test]
fn gal195_the_portfolio_changes_only_its_page() {
    stays_on_its_page("portfolio", |rt| {
        let all = inside(rt, "page/portfolio").into_iter();
        let project = all
            .filter(|e| !e.exiting)
            .find(|e| e.key.as_deref().is_some_and(|k| k.contains("/project/")))
            .expect("no project")
            .path;
        push(rt, &project);
        begin(rt, "move", "m");
        press(rt, Key::Right);
        press(rt, Key::Enter);
    });
}

/// `GAL-050`: the views do not answer to Shift with an arrow by moving a task; they page through time.
#[test]
fn gal050_time_is_paged_by_keyboard() {
    let mut rt = at("#planning");
    let path = row(&rt, "Interface");
    push(&mut rt, &path);
    let before = told(&rt, "Interface");
    let shift = rune_kit_extended::rune::Mods {
        shift: true,
        ..Default::default()
    };
    press_with(&mut rt, Key::Right, shift);
    assert_eq!(told(&rt, "Interface"), before, "paging moves the task");
}
