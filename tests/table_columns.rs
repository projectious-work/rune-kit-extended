//! The tables of the gallery (`table-columns@v1`): no text runs into the cell beside it, and the
//! user changes the width of each column. Pictures go to `target/gallery/columns/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, PAGES, Page};
use rune::render::cpu_boot::attach_text;
use rune::{ElementInfo, Env, Key, Runtime};
use window::{press, rect, save, settle};

fn open(page: Page, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(page);
    app::decode_pictures(&mut gallery);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

/// The keys of the elements for which `take` holds.
fn keys(rt: &Runtime<Gallery>, take: impl Fn(&ElementInfo, &str) -> bool) -> Vec<String> {
    let all = rt.elements().into_iter();
    all.filter_map(|e| e.key.clone().filter(|key| take(&e, key)))
        .collect()
}

/// Shows the table in the place of each chart.
fn show_tables(rt: &mut Runtime<Gallery>) {
    for key in keys(rt, |e, key| e.role == "button" && key.ends_with("/table")) {
        let seen = |e: &ElementInfo, k: &str| k == key && e.visible == e.rect;
        if !keys(rt, seen).is_empty() {
            rt.click(&key);
        }
    }
    settle(rt);
    settle(rt);
}

/// What is seen of a text: its letters, as far as no edge cuts them off.
fn seen(e: &ElementInfo) -> Option<[f32; 4]> {
    let [wide, high] = e.text_size?;
    e.text.as_ref().filter(|t| !t.trim().is_empty())?;
    let [x, y, w, h] = e.visible;
    let wide = if e.wrap || e.truncate { wide.min(w) } else { w };
    (w > 1.0 && h > 1.0 && e.opacity > 0.1 && !e.exiting).then_some([x, y, wide, high.min(h)])
}

/// Where a text covers another one on purpose: below the set formula stands the field with its text,
/// the numbers of an isotope stand close above each other, and the hours scroll below the names.
const MEANT: [&str; 3] = ["page%2Fblock-editor", "page%2Fchemistry", "rooms%2Fscroll"];

fn clashes(rt: &Runtime<Gallery>) -> Vec<String> {
    let all = rt.elements();
    let texts: Vec<_> = all
        .iter()
        .enumerate()
        .filter(|(_, e)| !MEANT.iter().any(|part| e.path.contains(part)))
        .filter_map(|(i, e)| Some((i, e, seen(e)?)))
        .collect();
    let within = |mut at: usize, of: usize| {
        while let Some(up) = all[at].parent {
            if up == of {
                return true;
            }
            at = up;
        }
        false
    };
    let mut out = Vec::new();
    for (n, (i, a, ra)) in texts.iter().enumerate() {
        for (j, b, rb) in &texts[n + 1..] {
            let x = (ra[0] + ra[2]).min(rb[0] + rb[2]) - ra[0].max(rb[0]);
            let y = (ra[1] + ra[3]).min(rb[1] + rb[3]) - ra[1].max(rb[1]);
            // The edge around a text on a drawing is made of the same text.
            if x > 1.5 && y > 4.0 && a.text != b.text && !within(*i, *j) && !within(*j, *i) {
                let (a, b, path) = (&a.text, &b.text, &a.path);
                out.push(format!("{a:?} {ra:?} | {b:?} {rb:?} in {path}"));
            }
        }
    }
    out
}

/// No text stands over another one, on every fourth page from `part` on, at three widths, with the
/// charts as drawings and as tables.
fn readable(part: usize) {
    let mut out = Vec::new();
    for size in [(1_280.0, 4_200.0), (760.0, 6_000.0), (360.0, 6_000.0)] {
        for page in PAGES.iter().skip(part).step_by(4) {
            let mut rt = open(*page, false, size);
            let mut found = clashes(&rt);
            show_tables(&mut rt);
            found.extend(clashes(&rt));
            if !found.is_empty() {
                let name = format!("clash-{}-{}", page.id(), size.0);
                save(&mut rt, size, "columns", &name);
            }
            let said = found.iter().take(6);
            out.extend(said.map(|f| format!("{} {}: {f}", page.id(), size.0)));
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

#[test]
fn tcw010_no_text_stands_over_another_1() {
    readable(0);
}

#[test]
fn tcw010_no_text_stands_over_another_2() {
    readable(1);
}

#[test]
fn tcw010_no_text_stands_over_another_3() {
    readable(2);
}

#[test]
fn tcw010_no_text_stands_over_another_4() {
    readable(3);
}

/// The right end of the title that the edge belongs to.
fn end(rt: &Runtime<Gallery>, edge: &str) -> f32 {
    let [x, _, w, _] = rect(rt, edge);
    x + w / 2.0
}

/// Pulls the edge by `way` points.
fn pull(rt: &mut Runtime<Gallery>, edge: &str, way: f32) {
    let [x, y, w, h] = rect(rt, edge);
    // The first points, so that no title beside it takes the pointer.
    let (x, y) = (x + w / 2.0 - 1.0, y + h / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x + way / 2.0, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(x + way, y);
    rt.pointer_up(x + way, y);
    settle(rt);
}

/// What is wrong with the edges of the tables of a page. Each of `tables` has to have one.
fn edges(page: &str, size: (f32, f32), tables: &[&str]) -> Vec<String> {
    let of = PAGES.iter().find(|p| p.id() == page).unwrap();
    let mut rt = open(*of, false, size);
    show_tables(&mut rt);
    let all = keys(&rt, |e, key| e.role == "separator" && key.contains("/edge"));
    let mut out = Vec::new();
    for table in tables {
        let first = all.iter().find(|key| key.starts_with(table));
        let Some(edge) = first else {
            out.push(format!("{page}: {table} has no edge, only {all:?}"));
            continue;
        };
        let begin = end(&rt, edge);
        let mut check = |rt: &Runtime<Gallery>, what: &str, to: f32| {
            let now = end(rt, edge);
            if (now - to).abs() > 1.5 {
                out.push(format!(
                    "{page}: {edge}, {what}: {begin} to {now}, not {to}"
                ));
            }
        };
        pull(&mut rt, edge, 24.0);
        check(&rt, "pulled", begin + 24.0);
        // The pointer left the focus on the edge.
        press(&mut rt, Key::Left);
        check(&rt, "left", begin + 8.0);
        press(&mut rt, Key::Right);
        check(&rt, "right", begin + 24.0);
        press(&mut rt, Key::Enter);
        check(&rt, "back", begin);
    }
    out
}

const WIDE: (f32, f32) = (1_280.0, 4_200.0);

#[test]
fn tcw020_the_user_changes_the_columns_of_the_charts() {
    let pages: [(&str, &[&str]); 8] = [
        ("charts", &["chart-daily/table"]),
        ("price", &[""]),
        ("statistical", &[""]),
        ("delivery", &[""]),
        ("shares", &["shares-treemap/table", "shares-sankey/table"]),
        ("directions", &["special-wind/table"]),
        ("pies", &[""]),
        ("maps", &["maps-europe/table"]),
    ];
    let all: Vec<String> = pages.iter().flat_map(|(p, t)| edges(p, WIDE, t)).collect();
    assert!(all.is_empty(), "{}", all.join("\n"));
}

#[test]
fn tcw021_the_user_changes_the_columns_of_the_other_tables() {
    let pages: [(&str, &[&str]); 9] = [
        ("planning", &[""]),
        ("roadmap", &["roadmap/edge"]),
        ("resources", &[""]),
        ("capacity", &[""]),
        ("portfolio", &[""]),
        ("bookings", &["rooms/edge"]),
        ("pivot", &[""]),
        ("file-manager", &[""]),
        ("block-editor", &[""]),
    ];
    let all: Vec<String> = pages
        .iter()
        .flat_map(|(p, t)| edges(p, (1_280.0, 1_000.0), t))
        .collect();
    assert!(all.is_empty(), "{}", all.join("\n"));
}

/// The search field of a grid stays in its card on a phone.
#[test]
fn tcw005_the_search_field_fits_on_a_phone() {
    for page in [Page::Customers, Page::Analytics] {
        let mut rt = open(page, false, (360.0, 2_400.0));
        let found = keys(&rt, |_, key| key.ends_with("/search"));
        assert!(!found.is_empty(), "{}", page.id());
        for key in found {
            let all = rt.elements();
            let field = all.iter().find(|e| e.key.as_ref() == Some(&key)).unwrap();
            let [x, _, w, _] = all[field.parent.unwrap()].rect;
            let ([fx, _, fw, _], seen) = (field.rect, field.visible);
            assert!(fx + fw <= x + w + 0.5, "{}: {field:?}", page.id());
            assert!((seen[2] - fw).abs() < 0.5, "{}: {field:?}", page.id());
        }
        save(
            &mut rt,
            (360.0, 2_400.0),
            "columns",
            &format!("{}-phone", page.id()),
        );
    }
}

/// Pictures to look at, each with its first column pulled: in a wide window, a dark one and a phone.
#[test]
fn pictures() {
    let pages: [(&str, f32, &str, f32); 9] = [
        ("price", 1_500.0, "", 60.0),
        ("charts", 1_500.0, "chart-daily/table", 60.0),
        ("shares", 2_600.0, "shares-sankey/table", 60.0),
        ("planning", 800.0, "", 60.0),
        ("capacity", 800.0, "", 60.0),
        ("portfolio", 800.0, "", 60.0),
        ("pivot", 800.0, "", 40.0),
        ("file-manager", 800.0, "", -60.0),
        ("block-editor", 1_300.0, "", 80.0),
    ];
    for (page, high, table, way) in pages {
        let of = PAGES.iter().find(|p| p.id() == page).unwrap();
        for (dark, size, name) in [
            (false, (1_280.0, high), "light"),
            (true, (1_280.0, high), "dark"),
            (false, (390.0, high), "phone"),
        ] {
            let mut rt = open(*of, dark, size);
            show_tables(&mut rt);
            let edge = keys(&rt, |e, key| {
                e.role == "separator" && key.contains("/edge") && key.starts_with(table)
            });
            if let Some(edge) = edge.first() {
                pull(&mut rt, edge, way);
            }
            rt.pointer_leave();
            settle(&mut rt);
            save(&mut rt, size, "columns", &format!("{page}-{name}"));
        }
    }
}

/// The columns of a table in the block editor fill it until the user changes one.
#[test]
fn tcw003_the_columns_of_a_text_table_share_its_room() {
    let rt = open(Page::BlockEditor, false, (1_280.0, 1_300.0));
    let table = rect(&rt, "blocks/table/10");
    let last = end(&rt, "blocks/table/10/edge/2");
    assert!((table[0] + table[2] - last).abs() < 3.0, "{table:?} {last}");
}
