//! `gallery-application@v7`: the pages with tables and the workbenches: the local and the remote grid, the
//! pivot table, and the dashboards "Customers", "Analytics" and "Project".

use rune_kit_extended::rune::{ElementInfo, Key};

use crate::common::{
    Window, all_words, alt, at, command, get, inside, is_there, middle, named, page_words, push,
    push_named, words_in,
};
use crate::support::{press, settle, type_text};

pub fn headers(rt: &Window) -> Vec<ElementInfo> {
    let page = format!("page/{}", rt.state.page().id());
    inside(rt, &page)
        .into_iter()
        .filter(|e| e.role == "columnheader")
        .collect()
}

fn words_of(rt: &Window, e: &ElementInfo) -> String {
    format!(
        "{} {}",
        e.accessible_name.as_deref().unwrap_or_default(),
        words_in(rt, &e.path)
    )
}

/// The cells that are seen below the heading, from above.
pub fn cells_below(rt: &Window, heading: &str) -> Vec<ElementInfo> {
    let all = headers(rt);
    let head = all.iter().find(|h| words_of(rt, h).contains(heading));
    let head = head.unwrap_or_else(|| panic!("no column {heading}"));
    let x = middle(head.rect).0;
    let page = format!("page/{}", rt.state.page().id());
    let mut cells: Vec<ElementInfo> = inside(rt, &page)
        .into_iter()
        .filter(|e| e.role == "gridcell" && e.rect[0] <= x && x <= e.rect[0] + e.rect[2])
        .filter(|e| crate::common::is_seen(e) && e.visible[3] > e.rect[3] * 0.9)
        .filter(|e| e.rect[1] > head.rect[1])
        .collect();
    cells.sort_by(|a, b| a.rect[1].total_cmp(&b.rect[1]));
    assert!(!cells.is_empty(), "no cell below {heading}");
    cells
}

/// Writes into a cell as `data-grid` says: the cursor on it, Enter, the value, Enter.
pub fn edit(rt: &mut Window, cell: &ElementInfo, text: &str) {
    let (x, y) = middle(cell.rect);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
    press(rt, Key::Enter);
    command(rt, 'a');
    type_text(rt, text);
    press(rt, Key::Enter);
}

fn cell_words(rt: &Window, heading: &str, row: usize) -> String {
    words_of(rt, &cells_below(rt, heading)[row])
}

/// `GAL-048`, J5.4: an edit stays while the host accepts changes, and the cell keeps its value when not.
#[test]
fn gal048_the_host_accepts_or_rejects_an_edit() {
    let mut rt = at("#data-grid");
    assert!(crate::common::is_named(
        &rt,
        "orders/accepts",
        "switch",
        "Host accepts changes"
    ));
    let cell = cells_below(&rt, "Customer")[2].clone();
    edit(&mut rt, &cell, "Zebra Works");
    assert!(
        cell_words(&rt, "Customer", 2).contains("Zebra Works"),
        "the edit is lost"
    );
    push(&mut rt, "orders/accepts");
    let cell = cells_below(&rt, "Customer")[2].clone();
    edit(&mut rt, &cell, "Lion Works");
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    let words = cell_words(&rt, "Customer", 2);
    assert!(
        words.contains("Zebra Works") && !words.contains("Lion Works"),
        "{words}"
    );
}

/// `GAL-048`: the rows can be grouped by city; each group says its city with its count and its sums.
#[test]
fn gal048_the_orders_can_be_grouped() {
    let mut rt = at("#data-grid");
    let cities: Vec<String> = cells_below(&rt, "City")
        .iter()
        .filter_map(|c| words_in(&rt, &c.path).lines().next().map(str::to_owned))
        .filter(|c| !c.trim().is_empty())
        .collect();
    let before = page_words(&rt);
    push(&mut rt, "orders/group");
    assert_ne!(page_words(&rt), before, "the switch changes nothing");
    // The words of each line. That of an order has a date with its year; that of a group has none.
    let all: Vec<ElementInfo> = inside(&rt, "page/data-grid")
        .into_iter()
        .filter(|e| e.text.is_some() && crate::common::is_seen(e))
        .collect();
    let line = |y: f32| -> String {
        let own = all.iter().filter(|e| (middle(e.rect).1 - y).abs() < 6.0);
        own.filter_map(|e| e.text.clone())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let has_year = |words: &str| {
        words
            .split(|c: char| !c.is_ascii_digit())
            .any(|n| n.len() == 4 && n.starts_with("20"))
    };
    let groups: Vec<String> = all
        .iter()
        .filter(|e| {
            cities
                .iter()
                .any(|c| e.text.as_deref().unwrap().contains(c))
        })
        .map(|e| line(middle(e.rect).1))
        .filter(|words| !has_year(words))
        .collect();
    let numbers = |words: &String| {
        let parts = words.split_whitespace();
        parts
            .filter(|w| w.contains(|c: char| c.is_ascii_digit()))
            .count()
    };
    assert!(
        groups.iter().any(|g| numbers(g) >= 2),
        "no group with its count and sums: {groups:?}"
    );
    push(&mut rt, "orders/group");
    assert_eq!(cells_below(&rt, "City").len().min(3), 3);
}

/// `GAL-083`, `grid_page`: each column of both tables is seen as a whole, without scrolling to the side.
#[test]
fn gal083_every_column_is_in_view() {
    for page in ["data-grid", "data-grid-remote"] {
        let rt = at(&format!("#{page}"));
        let all = headers(&rt);
        for name in [
            "Number", "Customer", "City", "Date", "Pieces", "Amount", "Paid",
        ] {
            let head = all.iter().find(|h| words_of(&rt, h).contains(name));
            let head = head.unwrap_or_else(|| panic!("{page}: no column {name}"));
            assert!(
                head.visible[2] >= head.rect[2] - 1.0,
                "{page}: {name} is cut off: {head:?}"
            );
        }
    }
}

/// `GAL-048`, J5.7: the newest answer is shown; an older one that arrives after it is not.
#[test]
fn gal048_an_outdated_answer_is_not_shown() {
    let mut rt = at("#data-grid-remote");
    push_named(&mut rt, "Hold answers back");
    let order = |rt: &Window| -> Vec<String> {
        cells_below(rt, "Number")
            .iter()
            .map(|c| words_of(rt, c))
            .collect()
    };
    for heading in ["Customer", "Amount"] {
        let all = headers(&rt);
        let head = all
            .iter()
            .find(|h| words_of(&rt, h).contains(heading))
            .unwrap()
            .path
            .clone();
        push(&mut rt, &head);
    }
    push_named(&mut rt, "Deliver newest");
    let newest = order(&rt);
    push_named(&mut rt, "Deliver oldest");
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(order(&rt), newest, "the outdated answer is shown");
}

/// `GAL-048`: a block that failed offers to try again.
#[test]
fn gal048_a_failed_block_can_be_tried_again() {
    let mut rt = at("#data-grid-remote");
    push_named(&mut rt, "Hold answers back");
    let head = headers(&rt)
        .iter()
        .find(|h| words_of(&rt, h).contains("City"))
        .unwrap()
        .path
        .clone();
    push(&mut rt, &head);
    push_named(&mut rt, "Fail one");
    assert!(page_words(&rt).contains("Try again"), "{}", page_words(&rt));
}

/// `GAL-195`, `GAL-194`, J8.4: the made-up server takes a changed cell, and the page can bring back what
/// stood there.
#[test]
fn gal195_the_remote_table_takes_a_change() {
    let mut rt = at("#data-grid-remote");
    assert!(
        crate::common::element(&rt, "remote/reset").is_none_or(|e| e.disabled),
        "reset without a change"
    );
    let first = cell_words(&rt, "Customer", 1);
    let cell = cells_below(&rt, "Customer")[1].clone();
    edit(&mut rt, &cell, "Zebra Works");
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    assert!(cell_words(&rt, "Customer", 1).contains("Zebra Works"));
    push(&mut rt, "remote/reset");
    assert_eq!(
        cell_words(&rt, "Customer", 1),
        first,
        "reset does not bring the value back"
    );
}

/// `GAL-061`, J7.2: a field is moved to the columns, and the page says how many orders are behind a number.
#[test]
fn gal061_the_pivot_table_opens_a_number() {
    let mut rt = at("#pivot");
    let more = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.path.ends_with("/field/customer/more"));
    let more = more.expect("the field Customer has no menu").path;
    push(&mut rt, &more);
    let across = rt.elements().into_iter().find(|e| {
        let name = e
            .accessible_name
            .clone()
            .or(e.text.clone())
            .unwrap_or_default()
            .to_lowercase();
        !e.exiting && e.focusable && name.contains("column") && !e.path.ends_with("/more")
    });
    let across = across
        .expect("the menu cannot move the field to the columns")
        .path;
    push(&mut rt, &across);
    let columns = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.path.ends_with("/fields/columns"));
    assert!(words_in(&rt, &columns.expect("no list of columns").path).contains("Customer"));
    let cell = inside(&rt, "page/pivot").into_iter().find(|e| {
        e.role == "gridcell"
            && crate::common::is_seen(e)
            && words_of(&rt, e).chars().any(|c| c.is_ascii_digit())
    });
    let (x, y) = middle(cell.expect("no number").rect);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    let said = words_in(&rt, "pivot/said");
    assert!(
        said.contains("order") && said.chars().any(|c| c.is_ascii_digit()),
        "{said}"
    );
}

/// The one panel that is seen, or none while all are.
fn panels(rt: &Window, board: &str, all: &[&str]) -> Vec<String> {
    let seen = all.iter().filter(|p| {
        let key = format!("{board}/panel/{p}/maximize");
        crate::common::element(rt, &key).is_some_and(|e| crate::common::is_seen(&e))
    });
    seen.map(|p| (*p).to_owned()).collect()
}

/// `GAL-075`, J7.9: a panel fills the dashboard by its button, by a double press on its header and by
/// Alt+Enter, and Escape shows all panels as before.
#[test]
fn gal075_a_panel_can_be_maximized() {
    let all = ["orders", "months", "products"];
    let mut rt = at("#analytics");
    assert_eq!(panels(&rt, "analytics-board", &all), all);
    let places =
        |rt: &Window| all.map(|p| get(rt, &format!("analytics-board/panel/{p}/maximize")).rect);
    let before = places(&rt);

    push(&mut rt, "analytics-board/panel/orders/maximize");
    assert_eq!(panels(&rt, "analytics-board", &all), ["orders"]);
    press(&mut rt, Key::Escape);
    assert_eq!(panels(&rt, "analytics-board", &all), all);
    assert_eq!(places(&rt), before, "the panels are not as before");

    // The header is beside the button, towards the title at its left.
    let button = get(&rt, "analytics-board/panel/orders/maximize").rect;
    let at = (button[0] - 120.0, middle(button).1);
    for _ in 0..2 {
        rt.pointer_move(at.0, at.1);
        rt.pointer_down(at.0, at.1);
        rt.pointer_up(at.0, at.1);
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    assert_eq!(
        panels(&rt, "analytics-board", &all),
        ["orders"],
        "a double press does nothing"
    );
    alt(&mut rt, Key::Enter);
    assert_eq!(
        panels(&rt, "analytics-board", &all),
        all,
        "Alt+Enter does not show all again"
    );
    assert_eq!(
        rt.state.page().id(),
        "analytics",
        "the gallery uses the keys for itself"
    );
}

/// `GAL-075`: the dashboards of "Customers" and "Project" offer the same.
#[test]
fn gal075_every_dashboard_can_maximize() {
    for (page, board) in [
        ("workbench", "workbench-board"),
        ("project", "project-board"),
    ] {
        let mut rt = at(&format!("#{page}"));
        let mark = format!("{board}/panel/");
        let buttons = |rt: &Window| -> Vec<String> {
            let all = rt
                .elements()
                .into_iter()
                .filter(|e| e.path.contains(&mark) && e.path.ends_with("/maximize"));
            all.filter(crate::common::is_seen).map(|e| e.path).collect()
        };
        let before = buttons(&rt);
        assert!(before.len() > 1, "{page}: {before:?}");
        push(&mut rt, &before[0]);
        assert_eq!(
            buttons(&rt).len(),
            1,
            "{page}: other panels are still there"
        );
        press(&mut rt, Key::Escape);
        assert_eq!(buttons(&rt).len(), before.len(), "{page}");
    }
}

/// `GAL-044`, `GAL-052`, J5.9: answers of a customer who is no longer selected are thrown away.
#[test]
fn gal052_outdated_answers_are_thrown_away() {
    let mut rt = at("#workbench");
    push(&mut rt, "workbench/hold");
    let select = |rt: &mut Window, row: usize| {
        let (x, y) = middle(cells_below(rt, "Name")[row].rect);
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
        rt.state
            .workbench()
            .and_then(|w| w.linked())
            .cloned()
            .expect("no customer is selected")
    };
    let first = select(&mut rt, 1);
    let second = select(&mut rt, 3);
    assert_ne!(first, second);
    let name = cell_words(&rt, "Name", 1);
    let deliver = |rt: &Window| -> Vec<ElementInfo> {
        let all = rt
            .elements()
            .into_iter()
            .filter(|e| !e.exiting && e.focusable);
        all.filter(|e| {
            let name = e
                .accessible_name
                .as_deref()
                .or(e.text.as_deref())
                .unwrap_or_default();
            name.starts_with("Deliver")
        })
        .collect()
    };
    let waiting = deliver(&rt).len();
    assert!(waiting >= 2, "the requests are not listed");
    let chart = |rt: &Window| {
        rt.state
            .workbench()
            .map(|w| format!("{:?}", w.chart().summary()))
    };
    let before = chart(&rt);
    let oldest = deliver(&rt)[0].path.clone();
    push(&mut rt, &oldest);
    assert_eq!(chart(&rt), before, "the chart shows the answer for {name}");
    assert!(deliver(&rt).len() < waiting, "the answer stays in the list");
    assert_eq!(rt.state.workbench().and_then(|w| w.linked()), Some(&second));
}

/// `GAL-052`: chart and note follow the selected customer.
#[test]
fn gal052_the_chart_follows_the_customer() {
    let mut rt = at("#workbench");
    let mut charts = Vec::new();
    for row in [0, 4] {
        let (x, y) = middle(cells_below(&rt, "Name")[row].rect);
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
        charts.push(
            rt.state
                .workbench()
                .map(|w| format!("{:?}", w.chart().spec())),
        );
    }
    assert_ne!(charts[0], charts[1], "the chart stays the same");
    for panel in ["Records", "Order history", "Note"] {
        assert!(all_words(&rt).contains(panel), "no panel {panel}");
    }
}

/// `GAL-045`, J5.10: a second gallery shows the same made-up data.
#[test]
fn gal045_the_data_are_the_same_on_each_run() {
    for page in ["data-grid", "analytics", "pivot", "board", "planning"] {
        let (one, two) = (at(&format!("#{page}")), at(&format!("#{page}")));
        assert_eq!(page_words(&one), page_words(&two), "{page}");
    }
}

/// `GAL-052`: the tools of the grid open with their button.
#[test]
fn gal052_the_tools_open() {
    let mut rt = at("#workbench");
    assert!(is_there(&rt, "workbench/tools"));
    let before = page_words(&rt);
    push(&mut rt, "workbench/tools");
    assert_ne!(page_words(&rt), before);
    assert!(named(&rt, "Hold answers back").is_some() || is_there(&rt, "workbench/hold"));
}
