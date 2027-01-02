//! `gallery-application@v7`: charts, documents, the chart builder, working together, and the rules for
//! every page: distances, nothing cut off, texts that can be copied, no network.

use rune_kit_extended::rune::ElementInfo;
use rune_kit_extended::view::tokens::Design;

use crate::app::{Appearance, Gallery, Theme};
use crate::catalog::{CHART_EXAMPLES, STANDARD_PAGES};
use crate::common::{
    WINDOW, Window, at, beyond, choose, command, get, go, inside, is_seen, is_there, middle, named,
    on_phone, page_words, push, push_named, window, words_in, write,
};
use crate::support::settle;

fn wait(rt: &mut Window, frames: u32) {
    for _ in 0..frames {
        rt.frame(1.0 / 60.0);
    }
}

/// `GAL-049`: every chart of `charts_page` has its name on its page.
#[test]
fn gal049_each_chart_is_on_its_page() {
    let charts = [
        (
            "sparklines",
            vec!["Visits", "Sign-ups", "Tickets", "Response time"],
        ),
        (
            "charts",
            vec![
                "Revenue and costs per day",
                "Orders by region",
                "Delivery time by distance",
            ],
        ),
        ("live", vec!["Live measurements"]),
        ("price", vec!["SMA 20", "EMA 50"]),
        (
            "statistical",
            vec![
                "Answer times",
                "Delivery days by region",
                "Orders against plan, in percent",
                "Cash in the quarter",
                "Complaints by cause",
            ],
        ),
    ];
    for (page, names) in charts {
        let rt = at(&format!("#{page}"));
        let all = crate::common::told(&rt, "");
        for name in names {
            assert!(all.contains(name), "{page}: no chart {name}");
        }
    }
    assert!(
        CHART_EXAMPLES.iter().any(|c| c.0 == "delivery")
            && CHART_EXAMPLES.iter().any(|c| c.0 == "shares")
    );
}

/// `GAL-054`, J5.5: the live chart moves only between "Start data" and "Stop data" and only on its own page;
/// else it causes no frame.
#[test]
fn gal054_the_live_chart_rests_while_it_is_stopped() {
    let mut rt = at("#live");
    wait(&mut rt, 60);
    assert!(
        !rt.animating(),
        "the chart causes frames before its data start"
    );
    let before = crate::common::told(&rt, "");
    push_named(&mut rt, "Start data");
    wait(&mut rt, 90);
    assert_ne!(crate::common::told(&rt, ""), before, "no data arrive");
    push_named(&mut rt, "Stop data");
    wait(&mut rt, 60);
    let stopped = crate::common::told(&rt, "");
    assert!(!rt.animating(), "the chart causes frames after the stop");
    wait(&mut rt, 60);
    assert_eq!(crate::common::told(&rt, ""), stopped);
    push_named(&mut rt, "Start data");
    go(&mut rt, "#overview");
    wait(&mut rt, 60);
    assert!(!rt.animating(), "the chart causes frames on another page");
}

/// `GAL-051`, J5.8: the search finds a word without its accents; a link is named and not opened, and no
/// picture is loaded.
#[test]
fn gal051_a_link_is_named_and_not_opened() {
    let mut rt = at("#documents");
    let page = inside(&rt, "page/documents");
    let search = page.iter().find(|e| {
        e.focusable
            && e.accessible_name
                .as_deref()
                .is_some_and(|n| n.contains("Search"))
            && e.role != "button"
    });
    let search = search.expect("no search").path.clone();
    write(&mut rt, &search, "muller");
    let count = page_words(&rt);
    write(&mut rt, &search, "qqqq");
    assert_ne!(page_words(&rt), count, "muller finds as little as qqqq");
    write(&mut rt, &search, "");
    let before = words_in(&rt, "document/linked");
    let links: Vec<ElementInfo> = inside(&rt, "page/documents")
        .into_iter()
        .filter(|e| e.role == "link")
        .collect();
    let outside = links.iter().find(|e| {
        e.description
            .as_deref()
            .or(e.help.as_deref())
            .is_some_and(|d| d.contains("http"))
    });
    let link = outside
        .or(links.last())
        .expect("the document has no link")
        .path
        .clone();
    push(&mut rt, &link);
    assert_ne!(
        words_in(&rt, "document/linked"),
        before,
        "the page does not name the target"
    );
    assert!(rt.take_url_requests().is_empty(), "the link is opened");
}

/// `GAL-175`, J7.13: four tables to choose from, and the map of the guests counts names that are no country.
#[test]
fn gal175_the_chart_builder_has_four_tables() {
    let mut rt = at("#chart-builder");
    let mut seen = Vec::new();
    for table in ["Orders", "Share", "Hotel", "Temperatures"] {
        let found = named(&rt, table).or_else(|| {
            inside(&rt, "page/chart-builder").into_iter().find(|e| {
                let name = e
                    .accessible_name
                    .as_deref()
                    .or(e.text.as_deref())
                    .unwrap_or_default();
                e.focusable && name.contains(table.trim_end_matches('s'))
            })
        });
        push(
            &mut rt,
            &found.unwrap_or_else(|| panic!("no table {table}")).path,
        );
        let words = page_words(&rt);
        assert!(!seen.contains(&words), "{table} shows the table of another");
        seen.push(words);
    }
    choose(&mut rt, "Table", "Hotel");
    choose(&mut rt, "Kind", "Map");
    let words = crate::common::told(&rt, "");
    assert!(words.contains("16"), "the guests of 16 countries: {words}");
}

/// The words of the two windows of "Working together", by the halves of the page.
fn halves(rt: &Window) -> [String; 2] {
    let page = get(rt, "page/working-together").rect;
    let half = page[0] + page[2] / 2.0;
    let all = inside(rt, "page/working-together");
    let side = |left: bool| {
        let own = all
            .iter()
            .filter(|e| (middle(e.rect).0 < half) == left && e.rect[2] < page[2] * 0.6);
        let words = own.filter_map(|e| e.text.clone().or(e.accessible_name.clone()));
        words.collect::<Vec<_>>().join("\n")
    };
    [side(true), side(false)]
}

/// The two text fields of the page, the left one first.
fn writers(rt: &Window) -> [String; 2] {
    let fields: Vec<ElementInfo> = inside(rt, "page/working-together")
        .into_iter()
        .filter(|e| e.edit_range.is_some() || e.role.contains("text"))
        .filter(|e| e.focusable && is_seen(e))
        .collect();
    let page = get(rt, "page/working-together").rect;
    let half = page[0] + page[2] / 2.0;
    let side = |left: bool| {
        fields
            .iter()
            .find(|e| (middle(e.rect).0 < half) == left)
            .expect("no text")
            .path
            .clone()
    };
    [side(true), side(false)]
}

/// Puts the caret into the field and adds the words as one step.
fn add(rt: &mut Window, field: &str, words: &str) {
    push(rt, field);
    rt.paste(words.to_owned());
    settle(rt);
    wait(rt, 30);
}

/// `GAL-180`: what is written in one window shows in the other.
#[test]
fn gal180_two_people_write_the_same_document() {
    let mut rt = at("#working-together");
    let fields = writers(&rt);
    for (field, words) in fields.iter().zip(["Zebra", "Otter"]) {
        add(&mut rt, field, words);
        let [a, b] = halves(&rt);
        assert!(
            a.contains(words) && b.contains(words),
            "{words} does not reach the other window"
        );
    }
}

/// The signs for the place of somebody else in the texts (`co-editing@v2`: `<key>/name/<id>`), left and right.
fn signs(rt: &Window) -> [usize; 2] {
    let page = get(rt, "page/working-together").rect;
    let half = page[0] + page[2] / 2.0;
    let mut out = [0, 0];
    for e in inside(rt, "page/working-together")
        .iter()
        .filter(|e| e.path.contains("/name/") && !e.exiting)
    {
        out[usize::from(middle(e.rect).0 >= half)] += 1;
    }
    out
}

/// `GAL-181`: once both have a caret in the text, each window shows a sign with the name of the other, and
/// each has a list of the people.
#[test]
fn gal181_each_window_shows_the_other_person() {
    let mut rt = at("#working-together");
    for field in writers(&rt) {
        add(&mut rt, &field, "Zebra");
    }
    let found = signs(&rt);
    assert!(
        found[0] > 0 && found[1] > 0,
        "a window does not show the other: {found:?}"
    );
    assert!(page_words(&rt).contains("Blue Heron"), "nobody is named");
    let lists = bars(&rt);
    assert!(
        lists.iter().all(|l| !l.is_empty()),
        "no list of the people: {lists:?}"
    );
}

/// The switches that hide the others (`co-editing@v2`: `<key>/show`), left and right, once their lists are open.
fn bars(rt: &Window) -> [Vec<String>; 2] {
    let page = get(rt, "page/working-together").rect;
    let half = page[0] + page[2] / 2.0;
    let of = |rt: &Window, end: &str| {
        let mut out = [Vec::new(), Vec::new()];
        for e in inside(rt, "page/working-together")
            .iter()
            .filter(|e| e.path.ends_with(end) && is_seen(e))
        {
            out[usize::from(middle(e.rect).0 >= half)].push(e.path.clone());
        }
        out
    };
    let found = of(rt, "/show");
    if found.iter().any(|f| !f.is_empty()) {
        return found;
    }
    of(rt, "/people")
}

/// `GAL-182`: while one is away, the windows do not show each other, and then both have all changes.
#[test]
fn gal182_who_comes_back_gets_all_changes() {
    let mut rt = at("#working-together");
    let [left, right] = writers(&rt);
    push_named(&mut rt, "Blue Heron is online");
    add(&mut rt, &left, "Lion");
    add(&mut rt, &right, "Otter");
    let [a, b] = halves(&rt);
    assert!(
        a.contains("Lion") && !b.contains("Lion"),
        "a window that is away gets a change"
    );
    assert!(b.contains("Otter") && !a.contains("Otter"));
    assert_eq!(signs(&rt), [0, 0], "the windows still show each other");
    push_named(&mut rt, "Blue Heron is online");
    wait(&mut rt, 60);
    for half in halves(&rt) {
        assert!(
            half.contains("Lion") && half.contains("Otter"),
            "a change is lost: {half}"
        );
    }
}

/// `GAL-183`: undo in a window takes back what was written there and leaves what the other wrote.
#[test]
fn gal183_each_window_has_its_own_undo() {
    let mut rt = at("#working-together");
    let [left, right] = writers(&rt);
    add(&mut rt, &left, "Lion");
    add(&mut rt, &right, "Otter");
    push(&mut rt, &left);
    command(&mut rt, 'z');
    wait(&mut rt, 30);
    for half in halves(&rt) {
        assert!(
            !half.contains("Lion") && half.contains("Otter"),
            "the undo takes back the wrong step: {half}"
        );
    }
}

/// `GAL-183`: who hides the others does so only in the own window.
#[test]
fn gal183_hiding_the_others_holds_for_one_window() {
    let mut rt = at("#working-together");
    for field in writers(&rt) {
        add(&mut rt, &field, "Zebra");
    }
    let before = signs(&rt);
    assert!(
        before[0] > 0 && before[1] > 0,
        "a window does not show the other: {before:?}"
    );
    let [left, _] = bars(&rt);
    push(&mut rt, left.first().expect("no list of the people"));
    wait(&mut rt, 30);
    if signs(&rt)[0] > 0 {
        // The list was closed: the switch stands in it.
        let [left, _] = bars(&rt);
        push(
            &mut rt,
            left.iter()
                .find(|k| k.ends_with("/show"))
                .expect("nothing hides the others"),
        );
        wait(&mut rt, 30);
    }
    let after = signs(&rt);
    assert!(
        after[0] == 0 && after[1] > 0,
        "hiding has another effect: {before:?} to {after:?}"
    );
}

/// `GAL-184`: on a phone there is one window at a time, with a choice of the person.
#[test]
fn gal184_a_phone_shows_one_window() {
    let mut rt = on_phone("#working-together", (390.0, 844.0));
    let before = page_words(&rt);
    let others: Vec<ElementInfo> = inside(&rt, "page/working-together")
        .into_iter()
        .filter(|e| matches!(e.role, "radio" | "tab" | "button") && e.focusable && !e.disabled)
        .filter(|e| {
            e.accessible_name
                .as_deref()
                .or(e.text.as_deref())
                .is_some_and(|n| n.contains("Blue Heron"))
        })
        .collect();
    let other = others
        .first()
        .expect("no choice of the person")
        .path
        .clone();
    push(&mut rt, &other);
    assert_ne!(page_words(&rt), before, "the other window does not show");
}

/// What a person presses or writes into, without what lies within another control.
fn controls(rt: &Window, key: &str) -> Vec<ElementInfo> {
    let roles = [
        "button",
        "switch",
        "checkbox",
        "combobox",
        "slider",
        "link",
        "radiogroup",
    ];
    let all: Vec<ElementInfo> = inside(rt, key)
        .into_iter()
        .filter(|e| roles.contains(&e.role) && is_seen(e) && e.rect[2] > 1.0 && e.rect[3] > 1.0)
        .collect();
    let inner = |e: &ElementInfo| {
        all.iter()
            .any(|o| o.path != e.path && e.path.starts_with(&format!("{}/", o.path)))
    };
    all.iter().filter(|e| !inner(e)).cloned().collect()
}

/// `GAL-064`, J5.10, J3.3: on "Project", the choice "Give task to" and the buttons below it stand at least
/// `space.related` = 8 points apart.
#[test]
fn gal064_the_choice_on_project_stands_clear() {
    let rt = at("#project");
    let all = controls(&rt, "page/project");
    let choice = all.iter().find(|e| {
        e.role == "combobox"
            && e.accessible_name
                .as_deref()
                .is_some_and(|n| n.contains("Give task to"))
    });
    let choice = choice.expect("no choice Give task to").rect;
    let below = all.iter().filter(|e| {
        e.role == "button"
            && e.rect[1] >= choice[1] + choice[3]
            && e.rect[0] < choice[0] + choice[2]
            && choice[0] < e.rect[0] + e.rect[2]
    });
    let gap = below
        .map(|e| e.rect[1] - choice[1] - choice[3])
        .fold(f32::MAX, f32::min);
    assert!(
        gap >= rt.state.kit().ext::<Design>().space.related - 0.5,
        "only {gap} points"
    );
}

/// `GAL-064`: the controls that the gallery puts on its own pages keep that distance beside each other.
#[test]
fn gal064_neighbours_in_a_row_stand_apart() {
    for (page, keys) in [
        (
            "plot",
            [
                "control/mixed/Zoom in",
                "control/mixed/Zoom out",
                "control/mixed/Earlier",
                "control/mixed/Later",
            ],
        ),
        (
            "plot",
            [
                "control/gantt/Previous task",
                "control/gantt/Next task",
                "control/gantt/Move one day earlier",
                "control/gantt/Move one day later",
            ],
        ),
        (
            "states",
            [
                "pat/access/refused",
                "pat/access/ended",
                "pat/access/again",
                "pat/access/hide",
            ],
        ),
    ] {
        let rt = at(&format!("#{page}"));
        let related = rt.state.kit().ext::<Design>().space.related;
        let places: Vec<[f32; 4]> = keys
            .iter()
            .filter(|k| is_there(&rt, k))
            .map(|k| get(&rt, k).rect)
            .collect();
        assert!(places.len() > 1, "{page}: {keys:?}");
        for (i, a) in places.iter().enumerate() {
            for b in &places[i + 1..] {
                let across = (b[0] - a[0] - a[2]).max(a[0] - b[0] - b[2]);
                let down = (b[1] - a[1] - a[3]).max(a[1] - b[1] - b[3]);
                assert!(across.max(down) >= related - 0.5, "{page}: {a:?} and {b:?}");
            }
        }
    }
}

/// `GAL-065`: at the size of the window no control of a page is cut off or reaches into the margin, which is
/// `space.s6` = 32 points here, except in a scrolling area.
#[test]
fn gal065_no_control_reaches_into_the_margin() {
    for page in [
        "data-grid",
        "planning",
        "board",
        "approvals",
        "state-machines",
        "plot",
        "workbench",
    ] {
        let rt = at(&format!("#{page}"));
        let left = get(&rt, "page-title").rect[0] - 1.0;
        let found = beyond(&rt, &format!("page/{page}"), left, WINDOW.0 - 32.0 + 0.5);
        assert!(found.is_empty(), "{page}: {found:?}");
    }
}

/// `GAL-070`, J6.4: each example with a table shows its rows.
#[test]
fn gal070_the_tables_show_their_rows() {
    let tables = STANDARD_PAGES
        .iter()
        .find(|p| p.id == "rune-tables")
        .unwrap();
    for example in tables.examples {
        let rt = at(&format!("#rune-tables/{}", example));
        let rows = inside(&rt, "page/rune-tables").into_iter().filter(|e| {
            matches!(
                e.role,
                "row" | "gridcell" | "cell" | "listitem" | "list-item"
            ) && is_seen(e)
        });
        assert!(rows.count() > 1, "{} shows no row", example);
    }
}

/// `GAL-071`, J6.4: a link in "Markdown" is reported and not opened.
#[test]
fn gal071_a_standard_link_is_reported() {
    let mut rt = at("#rune-markdown");
    let link = inside(&rt, "page/rune-markdown")
        .into_iter()
        .find(|e| e.role == "link");
    let link = link.expect("no link on the page");
    push(&mut rt, &link.path);
    assert!(rt.take_url_requests().is_empty(), "the link is opened");
    let news = rt.state.newest_message().unwrap_or_default();
    let words = crate::common::all_words(&rt);
    assert!(
        news.contains("http") || words.contains("http"),
        "the target is not reported: {news}"
    );
}

/// `GAL-067`, `GAL-068`, J6.3: the search finds the page with the switches; one is turned on by pointer and
/// by keyboard.
#[test]
fn gal067_a_switch_answers_to_pointer_and_keyboard() {
    let rt_page = STANDARD_PAGES
        .iter()
        .find(|p| p.title == "Switches")
        .expect("no page Switches")
        .id;
    let mut rt = at(&format!("#{rt_page}"));
    let switch = inside(&rt, &format!("page/{rt_page}"))
        .into_iter()
        .find(|e| e.role == "switch" && !e.disabled)
        .expect("no switch")
        .path;
    let state = |rt: &Window| {
        let e = get(rt, &switch);
        let own = e.key.clone().unwrap_or_default();
        crate::support_states(rt, &own)
    };
    let first = state(&rt);
    push(&mut rt, &switch);
    let second = state(&rt);
    assert_ne!(first, second, "the pointer does nothing");
    crate::support::press(&mut rt, rune_kit_extended::rune::Key::Text(" ".to_owned()));
    assert_eq!(state(&rt), first, "the keyboard does nothing");
}

/// `GAL-082`, J7.6: on a page that fills the window, switch, group and last event stand in one line.
#[test]
fn gal082_the_controls_stand_in_one_row() {
    let rt = at("#data-grid");
    let (accepts, group, said) = (
        get(&rt, "orders/accepts").rect,
        get(&rt, "orders/group").rect,
        get(&rt, "orders/said").rect,
    );
    for other in [group, said] {
        assert!(
            (middle(accepts).1 - middle(other).1).abs() < accepts[3],
            "{accepts:?} and {other:?}"
        );
    }
    assert!(
        accepts[0] < said[0] && group[0] < said[0],
        "what happened last is not at the end"
    );
}

/// `GAL-197`, J8.6: title and sentence of a page can be selected and copied.
#[test]
fn gal197_title_and_sentence_can_be_copied() {
    for page in ["forms", "data-grid", "rune-buttons", "overview"] {
        let mut rt = at(&format!("#{page}"));
        let texts: Vec<ElementInfo> = inside(&rt, "head")
            .into_iter()
            .filter(|e| {
                e.text
                    .as_deref()
                    .is_some_and(|t| t.len() > 3 && t != "Extended")
                    && is_seen(e)
            })
            .filter(|e| {
                !e.path.contains("previous") && !e.path.contains("next") && e.rect[0] < 700.0
            })
            .collect();
        let (title, sentence) = (texts.first().expect("no title"), texts.last().unwrap());
        for text in [title, sentence] {
            let words = text.text.clone().unwrap();
            let y = text.rect[1] + text.rect[3].min(20.0) / 2.0;
            let x = text.rect[0];
            rt.pointer_move(x + 1.0, y);
            rt.pointer_down(x + 1.0, y);
            rt.pointer_move(x + text.rect[2] - 1.0, text.rect[1] + text.rect[3] - 4.0);
            rt.pointer_up(x + text.rect[2] - 1.0, text.rect[1] + text.rect[3] - 4.0);
            settle(&mut rt);
            let found = rt.selected_text().unwrap_or_default();
            assert!(
                found.len() > 2 && words.contains(found.trim()),
                "{page}: {found:?} of {words:?}"
            );
        }
    }
}

/// `GAL-011`, J3.1: pages of each group are drawn with their role and name in each theme of `theme_choice` and
/// each appearance.
#[test]
fn gal011_pages_are_drawn_in_each_theme() {
    for theme in Theme::ALL {
        for appearance in Appearance::ALL {
            let mut gallery = Gallery::new();
            gallery.set_theme(theme);
            gallery.set_appearance(appearance);
            let mut rt = window(gallery, WINDOW);
            for page in ["forms", "charts", "data-grid", "planning", "rune-buttons"] {
                go(&mut rt, &format!("#{page}"));
                let title = crate::common::page(page).title();
                assert!(
                    !rt.find_all_by_role("region", title).is_empty(),
                    "{page} in {}",
                    theme.id()
                );
            }
        }
    }
}

/// `GAL-011`, `GAL-074`: the start page is drawn in each color theme.
#[test]
fn gal011_the_start_page_is_drawn_in_each_color_theme() {
    let mut rt = window(Gallery::new(), WINDOW);
    for theme in Theme::entries() {
        rt.state.set_theme(theme);
        settle(&mut rt);
        assert!(is_there(&rt, "tile/forms"), "{}", theme.id());
    }
}

/// `GAL-026`: no page asks the system to open an address while it is opened and looked at.
#[test]
fn gal026_no_page_opens_an_address() {
    let mut rt = window(Gallery::new(), WINDOW);
    for page in [
        "start",
        "maps",
        "documents",
        "images",
        "video",
        "chess",
        "rune-markdown",
    ] {
        go(&mut rt, &format!("#{page}"));
        assert!(rt.take_url_requests().is_empty(), "{page}");
    }
}

/// `GAL-110`: the historic game on "Chess" is from before 1900.
#[test]
fn gal110_the_game_is_from_before_1900() {
    let rt = at("#chess/game");
    let words = page_words(&rt);
    let years = words
        .split(|c: char| !c.is_ascii_digit())
        .filter(|w| w.len() == 4);
    let years: Vec<u32> = years
        .filter_map(|w| w.parse().ok())
        .filter(|y| (1500..2100).contains(y))
        .collect();
    assert!(years.contains(&1858), "sample: a game of 1858, {years:?}");
    assert!(years.iter().all(|y| *y < 1900), "{years:?}");
}
