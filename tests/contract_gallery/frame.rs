//! `gallery-application@v7`: the window, its navigation, the start page, the head and the addresses.

use rune_kit_extended::rune::{Key, TitlebarAction};
use rune_kit_extended::view::tokens::Design;

use crate::app::{self, Gallery, Page};
use crate::catalog::{
    ADDS, CHART_EXAMPLES, FILLS, GROUPS, PAGES, SAMPLES, STANDARD_GROUPS, STANDARD_PAGES,
};
use crate::common::{
    all_words, at, at_size, command, element, get, go, inside, is_named, is_seen, is_there,
    overlap, page, push, wheel, window, words_in,
};
use crate::support::{focused, press, settle, type_text};

/// The navigation in the order of the contract: start, the groups of this library, those of Rune and at
/// the end the group internals (`part`).
fn order() -> Vec<&'static str> {
    let own = |internals: bool| {
        let named = move |group: &str| (group == "internals") == internals && !group.is_empty();
        PAGES.iter().filter(move |p| named(p.2)).map(|p| p.0)
    };
    let mut all = vec!["start"];
    all.extend(own(false));
    all.extend(STANDARD_PAGES.iter().map(|p| p.id));
    all.extend(own(true));
    all
}

/// `GAL-002`: the gallery knows exactly the pages of `page` and `standard_page`, with their titles.
#[test]
fn gal002_the_pages_are_those_of_the_contract() {
    assert_eq!(app::PAGES.len(), PAGES.len() + STANDARD_PAGES.len());
    for (id, title, group) in PAGES {
        let page = page(id);
        assert_eq!((page.id(), page.title()), (*id, *title));
        assert_eq!(
            page.group().is_some(),
            !group.is_empty(),
            "the group of {id}"
        );
    }
    for entry in STANDARD_PAGES {
        let page = page(entry.id);
        assert_eq!((page.id(), page.title()), (entry.id, entry.title));
        assert!(
            page.group().is_some(),
            "{} stands below no heading",
            entry.id
        );
    }
}

/// `GAL-002`, J1.3: start is open at start; every page has a line with an icon and its title, in the
/// order of the contract, below the headings of the groups.
#[test]
fn gal002_the_navigation_lists_every_page_below_its_group() {
    let mut gallery = Gallery::new();
    gallery.unfold_all();
    let rt = window(gallery, (1200.0, 800.0));
    assert_eq!(rt.state.page().id(), "start");
    assert!(is_there(&rt, "page/start"));
    let mut above = f32::MIN;
    for id in order() {
        let line = get(&rt, &format!("nav/{id}"));
        assert!(line.rect[1] > above, "{id} stands out of order");
        above = line.rect[1];
        let words = words_in(&rt, &format!("nav/{id}"));
        assert!(
            words.contains(page(id).title()),
            "{id} has no title: {words}"
        );
        let drawn = inside(&rt, &format!("nav/{id}"));
        let icon = drawn
            .iter()
            .any(|e| matches!(e.role, "icon" | "image" | "img" | "canvas"));
        assert!(icon, "{id} has no icon");
    }
    let all = GROUPS.iter().chain(STANDARD_GROUPS);
    for (group, title) in all {
        let heading = get(&rt, &format!("nav-group/{group}"));
        assert!(
            words_in(&rt, &format!("nav-group/{group}")).contains(title),
            "the heading of {group}"
        );
        let of_group = PAGES.iter().filter(|p| p.2 == *group).map(|p| p.0);
        let standard = STANDARD_PAGES
            .iter()
            .filter(|p| p.group == *group)
            .map(|p| p.id);
        for id in of_group.chain(standard) {
            let line = get(&rt, &format!("nav/{id}"));
            assert!(
                line.rect[1] > heading.rect[1],
                "{id} stands above its group"
            );
        }
    }
}

/// `GAL-069`, J6.1: the navigation and the start page show two parts: this library first, then Rune.
#[test]
fn gal069_the_groups_stand_in_two_parts() {
    let mut gallery = Gallery::new();
    gallery.unfold_all();
    let rt = window(gallery, (1200.0, 800.0));
    let top = |key: &str| get(&rt, key).rect[1];
    for line in ["nav-group", "tile"] {
        let (own, standard, internals) = if line == "tile" {
            ("tile/workbench", "tile/rune-form", "tile/overview")
        } else {
            (
                "nav-group/workbenches",
                "nav-group/rune-examples",
                "nav-group/internals",
            )
        };
        assert!(
            top(own) < top(standard) && top(standard) < top(internals),
            "{line}"
        );
        let heading = |title: &str, low: f32, high: f32| {
            let all = rt.elements();
            let found = all
                .iter()
                .filter(|e| e.text.as_deref() == Some(title) && !e.exiting);
            found
                .filter(|e| e.rect[1] >= low && e.rect[1] < high)
                .count()
        };
        assert!(
            heading("Rune", top(own), top(standard)) > 0,
            "{line}: no heading Rune between the parts"
        );
        assert!(
            heading("rune-kit-extended", -1.0, top(own)) > 0,
            "{line}: no heading above the own part"
        );
    }
}

/// `GAL-057`: at start the first group shows its pages, and a heading shows and hides them.
#[test]
fn gal057_a_group_opens_and_closes_with_its_heading() {
    let mut rt = window(Gallery::new(), (1200.0, 800.0));
    let shown = |rt: &crate::common::Window, id: &str| {
        element(rt, &format!("nav/{id}")).is_some_and(|e| is_seen(&e))
    };
    assert!(
        shown(&rt, "workbench"),
        "the first group is closed at start"
    );
    assert!(!shown(&rt, "docking"), "the second group is open at start");
    push(&mut rt, "nav-group/workbenches");
    assert!(!shown(&rt, "workbench"), "the heading hides no page");
    push(&mut rt, "nav-group/frame");
    assert!(shown(&rt, "docking"), "the heading shows no page");
}

/// `GAL-057`: opening a page of a closed group shows that group, hides the others and brings the line of
/// the page into sight.
#[test]
fn gal057_the_line_of_the_open_page_stays_in_sight() {
    let mut rt = window(Gallery::new(), (1200.0, 800.0));
    for id in ["feynman", "rune-code", "workbench"] {
        go(&mut rt, &format!("#{id}"));
        let line = get(&rt, &format!("nav/{id}"));
        assert!(is_seen(&line), "the line of {id} is out of sight");
        assert!(
            line.visible[3] >= line.rect[3] - 1.0,
            "the line of {id} is cut"
        );
    }
    assert!(
        !element(&rt, "nav/feynman").is_some_and(|e| is_seen(&e)),
        "another group stays open"
    );
}

/// `GAL-057`, J5.12: every word of the search is in the title, sentence or group of a page or in the name
/// of an example; what is found is listed from every group.
#[test]
fn gal057_the_search_finds_pages_and_examples() {
    let mut rt = window(Gallery::new(), (1200.0, 800.0));
    assert!(
        is_named(&rt, "search", "textbox", "Search pages")
            || words_in(&rt, "search").contains("Search pages")
    );
    push(&mut rt, "search");
    type_text(&mut rt, "heat");
    // "heatmap" is an example of the page statistical ("Orders against plan, in percent" is its chart),
    // and the sentences of statistical and compare hold the word.
    assert!(is_there(&rt, "nav/statistical") && is_there(&rt, "nav/compare"));
    assert!(
        !is_there(&rt, "nav/docking"),
        "a page without the word is listed"
    );
    push(&mut rt, "search/clear");
    assert!(
        is_there(&rt, "nav/start"),
        "the button does not clear the search"
    );

    push(&mut rt, "search");
    // The title holds one word, the group "Tables" the other one.
    type_text(&mut rt, "budget tables");
    assert!(is_there(&rt, "nav/budget") && !is_there(&rt, "nav/pivot"));
    push(&mut rt, "search/clear");
    push(&mut rt, "search");
    let before = all_words(&rt);
    type_text(&mut rt, "qqzzxx");
    let none = PAGES
        .iter()
        .filter(|p| is_there(&rt, &format!("nav/{}", p.0)))
        .count();
    assert_eq!(none, 0);
    let after = all_words(&rt);
    let new = after
        .lines()
        .filter(|l| !before.contains(l) && *l != "qqzzxx");
    assert!(new.count() > 0, "no line says that nothing was found");
}

/// `GAL-073`, J6.1: the word "extended" finds exactly the marked pages.
#[test]
fn gal073_extended_finds_the_marked_pages_only() {
    let mut rt = window(Gallery::new(), (1200.0, 800.0));
    push(&mut rt, "search");
    type_text(&mut rt, "extended");
    for (id, _) in ADDS {
        assert!(is_there(&rt, &format!("nav/{id}")), "{id} is not found");
    }
    for entry in STANDARD_PAGES {
        assert!(
            !is_there(&rt, &format!("nav/{}", entry.id)),
            "{} carries no mark",
            entry.id
        );
    }
    for id in ["overview", "plot", "video", "scenes"] {
        assert!(!is_there(&rt, &format!("nav/{id}")), "{id} carries no mark");
    }
}

/// `GAL-057`: the examples of the open page stand below its line.
#[test]
fn gal057_the_examples_of_the_open_page_stand_below_it() {
    let mut rt = at("#states");
    let line = get(&rt, "nav/states").rect;
    let next = get(&rt, "nav/approvals").rect;
    for (_, id, title) in SAMPLES.iter().filter(|s| s.0 == "states") {
        let entry = get(&rt, &format!("nav/states/{id}"));
        assert!(
            entry.rect[1] > line[1] && entry.rect[1] < next[1],
            "{id} stands elsewhere"
        );
        assert!(words_in(&rt, &format!("nav/states/{id}")).contains(title));
    }
    push(&mut rt, "nav/states/session");
    assert_eq!(rt.state.example(), Some("session"));
    go(&mut rt, "#forms");
    assert!(
        !is_there(&rt, "nav/states/session"),
        "the examples of a closed page stay"
    );
}

/// `GAL-057`: 248 points wide, 220 below 900, hidden at start below 760, shown and hidden by its button.
#[test]
fn gal057_the_navigation_has_its_widths_and_its_button() {
    // The list of pages fills the navigation but for its margins, so it is never wider.
    let edge = |size: (f32, f32)| {
        let rt = at_size("#states", size);
        get(&rt, "page/states").rect[0]
    };
    let wide = edge((1200.0, 800.0));
    assert!((wide - 248.0).abs() <= 2.0, "the page begins at {wide}");
    let limit = edge((900.0, 800.0));
    assert!((limit - 248.0).abs() <= 2.0, "the page begins at {limit}");
    for width in [899.0, 760.0] {
        let at = edge((width, 800.0));
        assert!((at - 220.0).abs() <= 2.0, "the page begins at {at}");
    }

    let mut rt = at_size("#states", (759.0, 800.0));
    let shown = |rt: &crate::common::Window| element(rt, "nav/states").is_some_and(|e| is_seen(&e));
    assert!(!shown(&rt), "the navigation shows at 759 points");
    push(&mut rt, "navigation-toggle");
    assert!(shown(&rt), "the button does not show it");
    push(&mut rt, "navigation-toggle");
    assert!(!shown(&rt), "the button does not hide it");
}

/// `GAL-057`: the switch asks Rune for less motion; off, the setting of the system applies.
#[test]
fn gal057_less_motion_asks_rune() {
    let mut rt = window(Gallery::new(), (1200.0, 800.0));
    assert!(!rt.reduced_motion());
    push(&mut rt, "less-motion");
    assert!(rt.reduced_motion(), "the switch changes nothing");
    push(&mut rt, "less-motion");
    assert!(!rt.reduced_motion());
    rt.set_system_reduced_motion(true);
    settle(&mut rt);
    assert!(
        rt.reduced_motion(),
        "off, the setting of the system does not apply"
    );
}

/// `GAL-056`: the header has the role banner, the name with a link to the start page and its controls;
/// it moves the window.
#[test]
fn gal056_the_header_is_the_title_bar() {
    let mut rt = at("#plot");
    let all = rt.elements();
    let banner = all
        .iter()
        .find(|e| e.role == "banner")
        .expect("no banner")
        .clone();
    assert!(
        banner.rect[1] <= 0.5 && banner.rect[2] >= 1199.0,
        "{:?}",
        banner.rect
    );
    for key in [
        "navigation-toggle",
        "home",
        "size/smaller",
        "size/reset",
        "size/larger",
        "theme",
        "appearance/system",
    ] {
        let inner = get(&rt, key).rect;
        assert!(overlap(inner, banner.rect), "{key} is not in the header");
    }
    let words: Vec<_> = all
        .iter()
        .filter(|e| overlap(e.rect, banner.rect))
        .filter_map(|e| e.text.clone())
        .collect();
    assert!(
        words.iter().any(|w| w == "rune-kit-extended") && words.iter().any(|w| w == "Gallery"),
        "{words:?}"
    );

    // A free place of the header: no control within it.
    let y = banner.rect[1] + banner.rect[3] / 2.0;
    let free = (20..1180_u16).map(f32::from).find(|x| {
        let near = [x - 3.0, y - 3.0, 6.0, 6.0];
        !all.iter()
            .any(|e| (e.focusable || e.text.is_some()) && overlap(e.rect, near))
    });
    let x = free.expect("the header has no free place");
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x + 30.0, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rt.take_titlebar_action(),
        Some(TitlebarAction::Drag),
        "the header does not move the window"
    );
    rt.pointer_up(x + 30.0, y);
    settle(&mut rt);
    push(&mut rt, "home");
    assert_eq!(rt.state.page().id(), "start");
}

/// `GAL-056`: the header keeps clear of the buttons of the window.
#[test]
fn gal056_the_header_keeps_clear_of_the_windows_buttons() {
    let mut rt = window(Gallery::new(), (1200.0, 800.0));
    let mut insets = rt.chrome_insets();
    insets.leading = 78.0;
    insets.trailing = 138.0;
    rt.set_chrome_insets(insets);
    settle(&mut rt);
    let all = rt.elements();
    let banner = all.iter().find(|e| e.role == "banner").unwrap().rect;
    let controls = all
        .iter()
        .filter(|e| e.focusable && overlap(e.rect, banner) && e.rect[1] < banner[3]);
    for e in controls.filter(|e| e.rect[3] <= banner[3]) {
        assert!(
            e.rect[0] >= 78.0 - 0.5,
            "{:?} stands below the left buttons",
            e.key
        );
        assert!(
            e.rect[0] + e.rect[2] <= 1200.0 - 138.0 + 0.5,
            "{:?} stands below the right buttons",
            e.key
        );
    }
}

/// `GAL-056`: the name is left out below 760 points.
#[test]
fn gal056_a_narrow_header_leaves_the_name_out() {
    let shows = |width: f32| {
        let rt = at_size("#plot", (width, 800.0));
        rt.elements().iter().any(|e| {
            e.text.as_deref() == Some("rune-kit-extended") && e.rect[1] < 60.0 && is_seen(e)
        })
    };
    assert!(shows(760.0));
    assert!(!shows(759.0));
}

/// `GAL-056`, J5.12: the steps of the size, its reset and its keys.
#[test]
fn gal056_the_size_goes_in_steps() {
    let mut rt = window(Gallery::new(), (1200.0, 800.0));
    let now = |rt: &crate::common::Window| rt.state.zoom();
    let is = |rt: &crate::common::Window, wanted: f32| {
        assert!(
            (now(rt) - wanted).abs() < 0.001,
            "{} is not {wanted}",
            now(rt)
        )
    };
    is(&rt, 1.0);
    for step in [1.15, 1.3, 1.5, 1.75, 1.75] {
        if !get(&rt, "size/larger").disabled {
            push(&mut rt, "size/larger");
        }
        is(&rt, step);
    }
    assert!(
        words_in(&rt, "size/reset").contains("175"),
        "the size is not shown in percent"
    );
    push(&mut rt, "size/reset");
    is(&rt, 1.0);
    for step in [0.9, 0.8, 0.8] {
        if !get(&rt, "size/smaller").disabled {
            push(&mut rt, "size/smaller");
        }
        is(&rt, step);
    }
    command(&mut rt, '0');
    is(&rt, 1.0);
    command(&mut rt, '+');
    is(&rt, 1.15);
    command(&mut rt, '-');
    is(&rt, 1.0);
}

/// `GAL-058`, `GAL-068`: the start page has the title, and below each group a tile of each page with an
/// icon, the title and one sentence.
#[test]
fn gal058_the_start_page_has_a_tile_for_each_page() {
    let rt = window(Gallery::new(), (1200.0, 800.0));
    assert!(words_in(&rt, "page-title").contains("rune-kit-extended"));
    let pages = PAGES.iter().filter(|p| !p.2.is_empty()).map(|p| p.0);
    for id in pages.chain(STANDARD_PAGES.iter().map(|p| p.id)) {
        let key = format!("tile/{id}");
        let words = words_in(&rt, &key);
        assert!(words.contains(page(id).title()), "{id}: {words}");
        let sentence = ADDS.iter().find(|a| a.0 == id).map(|a| a.1);
        let sentence = sentence.or_else(|| {
            STANDARD_PAGES
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.sentence)
        });
        assert!(
            words.contains(sentence.unwrap_or_else(|| page(id).lead())),
            "{id} has no sentence: {words}"
        );
        let icon = inside(&rt, &key)
            .iter()
            .any(|e| matches!(e.role, "icon" | "image" | "img" | "canvas"));
        assert!(icon, "the tile of {id} has no icon");
    }
    for (_, title) in GROUPS.iter().chain(STANDARD_GROUPS) {
        assert!(
            !rt.find_all_by_role("heading", title).is_empty(),
            "no heading {title}"
        );
    }
}

/// `GAL-072`, `GAL-073`: the mark stands with its words below the heading of this library, and only the
/// accessible names of marked pages hold the word.
#[test]
fn gal072_the_mark_is_part_of_the_names() {
    let mut gallery = Gallery::new();
    gallery.unfold_all();
    let rt = window(gallery, (1200.0, 800.0));
    let words = words_in(&rt, "page/start");
    assert!(
        words.contains("Extended") && words.contains("marks what rune-kit-extended adds to Rune."),
        "no legend"
    );
    for (id, _) in ADDS {
        let name = format!("{}, Extended", page(id).title());
        assert!(
            is_named(&rt, &format!("nav/{id}"), "button", &name),
            "the line of {id}"
        );
        assert!(
            is_named(&rt, &format!("tile/{id}"), "link", &name),
            "the tile of {id}"
        );
    }
    let plain = STANDARD_PAGES
        .iter()
        .map(|p| p.id)
        .chain(["overview", "plot", "video", "scenes"]);
    for id in plain {
        assert!(
            is_named(&rt, &format!("nav/{id}"), "button", page(id).title()),
            "the line of {id}"
        );
        assert!(
            is_named(&rt, &format!("tile/{id}"), "link", page(id).title()),
            "the tile of {id}"
        );
    }
}

/// `GAL-072`: what each page adds is the sentence of `adds`, and no other page has one.
#[test]
fn gal072_each_marked_page_has_its_sentence() {
    for (id, sentence) in ADDS {
        assert_eq!(page(id).adds(), Some(*sentence), "{id}");
    }
    for page in app::PAGES {
        assert_eq!(
            page.adds().is_some(),
            ADDS.iter().any(|a| a.0 == page.id()),
            "{}",
            page.id()
        );
    }
}

/// `GAL-072`: the mark stands beside the title of a page and of its example opened alone, with the
/// sentence of `adds` in place of the page's own; a page of `fills_page` shows its own sentence.
#[test]
fn gal072_the_head_carries_the_mark() {
    let mut rt = at("#forms");
    let head = |rt: &crate::common::Window| words_in(rt, "head");
    let sentence = ADDS.iter().find(|a| a.0 == "forms").unwrap().1;
    for address in ["#forms", "#forms/order"] {
        go(&mut rt, address);
        assert!(head(&rt).contains("Extended"), "{address}: {}", head(&rt));
        assert!(head(&rt).contains(sentence), "{address}: {}", head(&rt));
    }
    go(&mut rt, "#docking");
    assert!(head(&rt).contains("Extended") && head(&rt).contains(page("docking").lead()));
    for address in ["#rune-buttons", "#plot", "#overview"] {
        go(&mut rt, address);
        assert!(
            !head(&rt).contains("Extended"),
            "{address} carries the mark"
        );
    }
}

/// The pages on which the layout is measured: one of each group and of each kind, at most eight in one
/// window.
const HEADS: [&[&str]; 4] = [
    &[
        "workbench",
        "docking",
        "forms",
        "data-grid",
        "export",
        "networks",
        "charts",
    ],
    &[
        "state-machines",
        "planning",
        "formulas",
        "overview",
        "plot",
        "video",
        "scenes",
    ],
    &[
        "rune-form",
        "rune-brand",
        "rune-buttons",
        "rune-switches",
        "rune-tabs",
        "rune-badges",
        "rune-text",
    ],
    &[
        "compare",
        "board",
        "chess",
        "documents",
        "budget",
        "pies",
        "tikz",
    ],
];

/// `GAL-080`, `GAL-081`, J7.5: every page begins with the same head at the same place, and has the margin
/// of 32 points (`space.s6`) right and left of it.
#[test]
fn gal080_every_page_begins_with_the_same_head() {
    let order = order();
    let mut place = None;
    for pages in HEADS {
        let mut rt = window(Gallery::new(), (1200.0, 800.0));
        for id in pages {
            go(&mut rt, &format!("#{id}"));
            let title = get(&rt, "page-title");
            assert!(
                words_in(&rt, "page-title").contains(page(id).title()),
                "{id}"
            );
            let (x, y) = (title.rect[0], title.rect[1]);
            let (left, top) = *place.get_or_insert((x, y));
            assert!(
                (x - left).abs() < 0.5 && (y - top).abs() < 0.5,
                "{id}: the title stands at {x}, {y}"
            );
            let area = get(&rt, &format!("page/{id}")).rect;
            assert!(
                (x - area[0] - 32.0).abs() < 1.0,
                "{id}: the margin is {}",
                x - area[0]
            );

            let sentence = if page(id).fills() {
                None
            } else {
                page(id).adds()
            };
            assert!(
                words_in(&rt, "head").contains(sentence.unwrap_or_else(|| page(id).lead())),
                "{id}: no sentence"
            );
            let at = order.iter().position(|p| p == id).unwrap();
            let next = get(&rt, "head-next");
            assert_eq!(next.disabled, at + 1 == order.len(), "{id}");
            if let Some(after) = order.get(at + 1) {
                let name = format!("Next page: {}", page(after).title());
                assert!(is_named(&rt, "head-next", "button", &name), "{id}: {name}");
            }
            let name = format!("Previous page: {}", page(order[at - 1]).title());
            assert!(
                is_named(&rt, "head-previous", "button", &name),
                "{id}: {name}"
            );
            assert!(
                next.rect[0] > x && next.rect[0] + next.rect[2] <= 1200.0 - 32.0 + 1.0,
                "{id}: the buttons"
            );
        }
    }
}

/// `GAL-080`: the start page has the name of the library and no buttons to other pages.
#[test]
fn gal080_the_start_page_has_no_neighbours() {
    let rt = window(Gallery::new(), (1200.0, 800.0));
    assert!(!is_there(&rt, "head-next") && !is_there(&rt, "head-previous"));
    assert!(words_in(&rt, "page-title").contains("rune-kit-extended"));
}

/// `GAL-080`: the workbenches show the button of the commands in the head.
#[test]
fn gal080_the_workbenches_show_the_commands() {
    let mut rt = at("#workbench");
    for id in ["workbench", "analytics", "project"] {
        go(&mut rt, &format!("#{id}"));
        let head = get(&rt, "head").rect;
        assert!(overlap(get(&rt, "bench/commands").rect, head), "{id}");
    }
}

/// `GAL-081`: the margin is `space.s5`, 24 points, where the room beside the navigation is narrower than
/// 900 points, and `space.s4`, 16 points, where it is narrower than 760.
#[test]
fn gal081_the_margin_follows_the_room() {
    // Less the navigation of 248 points: 952, 900, 899, 760 and 759 points of room.
    for (width, margin) in [
        (1200.0, 32.0),
        (1148.0, 32.0),
        (1147.0, 24.0),
        (1008.0, 24.0),
        (1007.0, 16.0),
    ] {
        for id in ["forms", "docking"] {
            let rt = at_size(&format!("#{id}"), (width, 800.0));
            let page = get(&rt, &format!("page/{id}")).rect;
            let left = get(&rt, "page-title").rect[0] - page[0];
            assert!((left - margin).abs() < 1.0, "{id} at {width}: {left}");
        }
    }
}

/// `GAL-059`, J1.4: a component page shows each example in a frame with its name and "Open", and links to
/// its neighbours; the example opens alone, with a button back to the page.
#[test]
fn gal059_each_example_opens_alone() {
    let mut rt = at("#states");
    let samples: Vec<_> = SAMPLES.iter().filter(|s| s.0 == "states").collect();
    for (_, id, title) in &samples {
        assert!(
            words_in(&rt, &format!("example/{id}")).contains(title),
            "{id}"
        );
        assert!(
            is_named(
                &rt,
                &format!("open/{id}"),
                "button",
                &format!("Open {title}")
            ),
            "{id}"
        );
    }
    let (previous, next) = ("Previous page: Command palette", "Next page: Agent actions");
    assert!(is_named(&rt, "page-previous", "link", previous));
    assert!(is_named(&rt, "page-next", "link", next));
    push(&mut rt, "open/session");
    assert_eq!(
        (rt.state.page().id(), rt.state.example()),
        ("states", Some("session"))
    );
    assert!(words_in(&rt, "page-title").contains("Conflicts and session"));
    assert!(is_there(&rt, "example/session") || words_in(&rt, "page/states").len() > 80);
    assert!(!is_there(&rt, "example/motion"), "the other examples stay");
    push(&mut rt, "trail/page");
    assert_eq!((rt.state.page().id(), rt.state.example()), ("states", None));
    push(&mut rt, "page-next");
    assert_eq!(rt.state.page().id(), "approvals");
}

/// `GAL-059`: the pages of `fills_page` are those that fill the window.
#[test]
fn gal059_the_pages_that_fill_are_those_of_the_contract() {
    for page in app::PAGES {
        assert_eq!(page.fills(), FILLS.contains(&page.id()), "{}", page.id());
    }
}

/// `GAL-059`: a page of `fills_page` fills the height and does not scroll as a whole.
#[test]
fn gal059_a_page_that_fills_does_not_scroll() {
    let mut rt = at("#data-grid");
    for id in [
        "data-grid",
        "planning",
        "docking",
        "board",
        "logs",
        "state-machines",
        "tikz",
    ] {
        go(&mut rt, &format!("#{id}"));
        let area = get(&rt, &format!("page/{id}")).rect;
        assert!(
            (area[1] + area[3] - 800.0).abs() < 2.0,
            "{id} ends at {}",
            area[1] + area[3]
        );
        let title = get(&rt, "page-title").rect;
        wheel(&mut rt, (title[0] + 4.0, title[1] + 4.0), 0.0, -400.0);
        let after = get(&rt, "page-title").rect;
        assert!((after[1] - title[1]).abs() < 0.5, "{id} scrolls as a whole");
    }
}

/// `GAL-046`, `GAL-049`, `GAL-067`: each page has the examples of the contract, in its order, with their
/// titles.
#[test]
fn gal046_each_page_has_its_examples() {
    let of = |id: &str| -> Vec<(&'static str, &'static str)> {
        app::catalog::examples(page(id))
            .iter()
            .map(|e| (e.id, e.title))
            .collect()
    };
    let mut pages: Vec<&str> = SAMPLES.iter().map(|s| s.0).collect();
    pages.dedup();
    for id in pages
        .into_iter()
        .filter(|p| !CHART_EXAMPLES.iter().any(|c| c.0 == *p))
    {
        for (_, sample, title) in SAMPLES.iter().filter(|s| s.0 == id) {
            assert!(
                of(id).contains(&(*sample, *title)),
                "{id}/{sample} {title}: {:?}",
                of(id)
            );
        }
        assert_eq!(
            of(id).len(),
            SAMPLES.iter().filter(|s| s.0 == id).count(),
            "{id}: {:?}",
            of(id)
        );
    }
    for (id, examples) in CHART_EXAMPLES {
        let ids: Vec<_> = of(id).iter().map(|e| e.0).collect();
        for example in *examples {
            assert!(ids.contains(example), "{id}/{example}: {ids:?}");
        }
    }
    for entry in STANDARD_PAGES {
        let ids: Vec<_> = of(entry.id).iter().map(|e| e.0).collect();
        assert_eq!(ids, entry.examples, "{}", entry.id);
    }
}

/// `GAL-060`, `GAL-068`, J6.5: the address names page and example, and opens them; an unknown page
/// changes nothing, an unknown example opens the page.
#[test]
fn gal060_the_address_opens_page_and_example() {
    let mut gallery = Gallery::new();
    for (address, id, example) in [
        ("#plot", "plot", None),
        ("#charts/daily", "charts", Some("daily")),
        ("#no-such-page", "charts", Some("daily")),
        ("#forms/no-such-example", "forms", None),
        ("#rune-buttons", "rune-buttons", None),
        (
            "#rune-switches/ui-switch--basic",
            "rune-switches",
            Some("ui-switch--basic"),
        ),
    ] {
        gallery.open_address(address);
        assert_eq!(
            (gallery.page().id(), gallery.example()),
            (id, example),
            "{address}"
        );
        let named = example.map_or_else(|| id.to_owned(), |e| format!("{id}/{e}"));
        assert_eq!(
            gallery.address().trim_start_matches('#'),
            named,
            "{address}"
        );
    }
    assert!(gallery.address().starts_with('#'), "{}", gallery.address());
}

/// `GAL-068`: a standard page is found by the search, opens from its tile and carries its sentence.
#[test]
fn gal068_a_standard_page_opens_like_the_others() {
    let mut rt = window(Gallery::new(), (1200.0, 800.0));
    push(&mut rt, "search");
    type_text(&mut rt, "switch");
    push(&mut rt, "nav/rune-switches");
    assert_eq!(rt.state.page().id(), "rune-switches");
    assert!(words_in(&rt, "head").contains("Turn a setting on or off at once."));
    push(&mut rt, "home");
    push(&mut rt, "tile/rune-tables");
    assert_eq!(rt.state.page().id(), "rune-tables");
    for example in STANDARD_PAGES
        .iter()
        .find(|p| p.id == "rune-tables")
        .unwrap()
        .examples
    {
        assert!(
            is_there(&rt, &format!("open/{example}")),
            "{example} cannot be opened alone"
        );
    }
}

/// `GAL-009`: roles and names of the frame as `accessibility` gives them.
#[test]
fn gal009_the_frame_has_its_roles_and_names() {
    let mut rt = at("#forms");
    let all = [
        ("list", "Pages"),
        ("navigation", "Gallery"),
        ("combobox", "Theme"),
        ("radiogroup", "Appearance"),
        ("group", "Size"),
    ];
    for (role, name) in all {
        assert!(
            !rt.find_all_by_role(role, name).is_empty(),
            "no {role} named {name}"
        );
    }
    for (id, title) in GROUPS.iter().chain(STANDARD_GROUPS) {
        assert!(
            is_named(&rt, &format!("nav-group/{id}"), "heading", title),
            "the heading {title}"
        );
    }
    assert!(
        !rt.find_all_by_role("region", "Forms").is_empty(),
        "the page is no region"
    );
    let chosen = |rt: &crate::common::Window, key: &str| {
        inside(rt, key).iter().any(|e| e.item_selected)
            || crate::support_states(rt, key).contains(&"selected".to_owned())
    };
    assert!(chosen(&rt, "nav/forms") && !chosen(&rt, "nav/properties"));
    push(&mut rt, "open/order");
    assert!(chosen(&rt, "nav/forms/order"));
}

/// `GAL-009`, `GAL-012`: in the navigation, Down and Up open the page below and above.
#[test]
fn gal012_the_arrows_open_page_after_page() {
    let mut rt = at("#rune-buttons");
    push(&mut rt, "nav/rune-buttons");
    let all = order();
    let mut at = all.iter().position(|p| *p == "rune-buttons").unwrap();
    for _ in 0..4 {
        // Only examples of the open page stand between two pages.
        for _ in 0..30 {
            press(&mut rt, Key::Down);
            if rt.state.page().id() != all[at] {
                break;
            }
        }
        at += 1;
        assert_eq!(rt.state.page().id(), all[at]);
    }
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.page().id(), all[at - 1]);
}

/// `GAL-009`: Tab goes through header, search, navigation, options and page, in this order.
#[test]
fn gal009_tab_goes_through_the_window() {
    let mut rt = at("#overview");
    let mut seen = Vec::new();
    for _ in 0..40 {
        press(&mut rt, Key::Tab);
        let now = focused(&rt);
        if seen.contains(&now) {
            break;
        }
        seen.push(now);
    }
    let place = |wanted: &dyn Fn(&str) -> bool| seen.iter().position(|k| wanted(k));
    let header = place(&|k| k == "navigation-toggle" || k == "home");
    let search = place(&|k| k == "search");
    let pages = place(&|k| k.starts_with("nav/") || k.starts_with("nav-group/"));
    let options = place(&|k| k == "less-motion");
    let page = place(&|k| k == "head-previous" || k == "head-next");
    let all = [header, search, pages, options, page];
    assert!(all.iter().all(Option::is_some), "{seen:?}");
    assert!(all.windows(2).all(|w| w[0] < w[1]), "{seen:?}");
}

/// `GAL-081`, `GAL-080`: the title has the style h2, 26 points, of the design layer.
#[test]
fn gal080_the_title_has_the_style_h2() {
    let rt = at("#forms");
    let design = rt.state.kit().ext::<Design>().into_owned();
    let drawn = inside(&rt, "page-title");
    let size = drawn
        .iter()
        .filter_map(|e| e.text_style.as_ref())
        .map(|s| s.size)
        .fold(0.0, f32::max);
    assert!(
        (size - design.text.h2.size).abs() < 0.1,
        "{size} is not {}",
        design.text.h2.size
    );
}

/// `GAL-007`, J1.7: the page without a component shows the notice with its roadmap items and nothing else.
#[test]
fn gal007_the_planned_page_shows_its_notice() {
    let rt = at("#scenes");
    let words = words_in(&rt, "page/scenes");
    assert!(words.contains("Not built yet"), "{words}");
    assert!(
        words.contains("Planned: F-49, F-50, F-51, F-52, F-53, F-54."),
        "{words}"
    );
    let planned: Vec<_> = app::PAGES
        .iter()
        .filter(|p| matches!(p, Page::Planned(_)))
        .map(|p| p.id())
        .collect();
    assert_eq!(planned, ["scenes"], "a built page shows the notice");
}
