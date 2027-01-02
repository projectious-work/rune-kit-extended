//! Rune's standard components and the themes in the gallery (`gallery-application@v6`, GAL-066 to
//! GAL-071, GAL-074, and GAL-043 for each theme). Pictures of every standard page in each theme go to
//! `target/gallery/snapshots/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "theme-projectious",
    feature = "themes"
))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::Path;

use app::catalog::examples;
use app::{Appearance, Gallery, PAGES, Page, Theme};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune_kit_extended::rune::{Color, ElementInfo, Env, Key, KeyEvent, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::theme_projectious::FONTS;
use rune_kit_extended::view::themes::{ThemeAppearance, color_theme, color_themes, family_theme};
use rune_kit_extended::view::tokens::{Density, Design};

const CATALOG: &str = include_str!("../docs/specs/gallery-application/v7/interfaces.toml");
const SIZE: (u32, u32) = (1200, 800);

type Rt = Runtime<Gallery>;

fn window(dark: bool, theme: Theme, size: (u32, u32)) -> Rt {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_theme(theme);
    app::decode_pictures(&mut gallery);
    let size = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    rt.update(move |_, tx| {
        for font in FONTS {
            assert!(!tx.add_static_font(font).is_empty(), "a font loads");
        }
        let (text, code) = theme.families();
        tx.set_font_families(text, code);
    });
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Rt) {
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn open(rt: &mut Rt, address: &str) {
    rt.state.open_address(address);
    rt.invalidate();
    settle(rt);
}

fn click(rt: &mut Rt, key: &str) {
    rt.click(key);
    settle(rt);
}

/// Opens the list of the themes: a field, or an icon button in a narrow window.
fn open_themes(rt: &mut Rt) {
    let all = rt.elements();
    let field = all
        .iter()
        .find(|e| e.role == "combobox" && e.accessible_name.as_deref() == Some("Theme"));
    let path = field.expect("the control").path.clone();
    click(rt, &path);
}

fn press(rt: &mut Rt, key: Key) {
    rt.key(KeyEvent::from(key));
    settle(rt);
}

/// The entries of a list of the catalog, each with its lines.
fn catalog(name: &str) -> Vec<Vec<&'static str>> {
    let head = format!("[[{name}]]\n");
    let entries = CATALOG.split(head.as_str()).skip(1);
    let own = |entry: &'static str| entry.lines().take_while(|line| !line.starts_with('['));
    entries.map(|entry| own(entry).collect()).collect()
}

/// The quoted words of a field.
fn words<'a>(entry: &[&'a str], field: &str) -> Vec<&'a str> {
    let head = format!("{field} = ");
    let line = entry.iter().find_map(|line| line.strip_prefix(&head));
    line.unwrap().split('"').skip(1).step_by(2).collect()
}

fn text<'a>(entry: &[&'a str], field: &str) -> &'a str {
    words(entry, field)[0]
}

fn of<'a>(all: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("no {key}"))
}

/// The elements inside the one at `outer`.
fn inside(all: &[ElementInfo], outer: usize) -> impl Iterator<Item = &ElementInfo> {
    let within = move |at: usize| {
        std::iter::successors(all[at].parent, |&up| all[up].parent).any(|up| up == outer)
    };
    (0..all.len())
        .filter(move |&at| within(at))
        .map(|at| &all[at])
}

#[test]
fn gal067_and_gal068_the_pages_and_examples_are_those_of_the_catalog() {
    let shown: Vec<Page> = PAGES
        .into_iter()
        .filter(|p| p.id().starts_with("rune-"))
        .collect();
    let wanted = catalog("standard_page");
    assert_eq!(shown.len(), 38);
    assert_eq!(shown.len(), wanted.len());
    let mut number = 0;
    for (page, entry) in shown.iter().zip(&wanted) {
        assert_eq!(page.id(), text(entry, "id"));
        assert_eq!(page.title(), text(entry, "title"));
        assert_eq!(page.lead(), text(entry, "sentence"));
        let ids: Vec<&str> = examples(*page).iter().map(|e| e.id).collect();
        assert_eq!(ids, words(entry, "examples"), "{}", page.id());
        assert!(page.adds().is_none(), "Rune's own part has no mark");
        number += ids.len();
    }
    assert_eq!(number, 214);
}

/// GAL-068, GAL-069 and GAL-070: every example draws something, stays inside its frame, or what
/// goes past it can be scrolled to, and also opens alone.
#[test]
fn gal070_every_example_is_drawn_inside_its_frame() {
    let mut wrong = Vec::new();
    for page in PAGES.into_iter().filter(|p| matches!(p, Page::Standard(_))) {
        let mut rt = window(false, Theme::Neutral, SIZE);
        open(&mut rt, page.id());
        let all = rt.elements();
        for example in examples(page) {
            let name = format!("example/{}", example.id);
            let at = all.iter().position(|e| e.key.as_deref() == Some(&name));
            let Some(at) = at else {
                wrong.push(format!("{name} is not on {}", page.id()));
                continue;
            };
            let [left, _, width, _] = all[at].rect;
            let mut drawn = 0;
            for part in inside(&all, at) {
                drawn += 1;
                let [x, _, w, _] = part.rect;
                let up = std::iter::successors(part.parent, |&up| all[up].parent);
                let mut up = up.take_while(|&up| up != at);
                let scrolls = up.any(|up| all[up].scroll_axes[0] || all[up].clips);
                if !scrolls && (x < left - 0.5 || x + w > left + width + 0.5) {
                    wrong.push(format!("{name}: {:?} {x} {w} in {left} {width}", part.path));
                    break;
                }
            }
            if drawn < 3 {
                wrong.push(format!("{name} is empty"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// In a browser Rune keeps 24 diagrams, so the page with more may not draw all of them at once.
#[test]
fn the_page_of_diagrams_draws_those_in_view_in_a_browser() {
    let mut rt = window(false, Theme::Neutral, (1_400, 850));
    rt.state.near_only = true;
    open(&mut rt, "rune-diagrams");
    let drawn = |rt: &Rt| -> Vec<bool> {
        let all = rt.elements();
        let ids = examples(Page::from_id("rune-diagrams").unwrap()).iter();
        let there = |id: &str| {
            let key = format!("example/{id}");
            all.iter().any(|e| e.key.as_deref() == Some(&*key))
        };
        ids.map(|e| there(e.id)).collect()
    };
    let first = drawn(&rt);
    assert!(first[0] && first[1] && !first[12], "{first:?}");
    assert!(first.iter().filter(|d| **d).count() <= 7, "{first:?}");
    rt.update(|_, tx| tx.scroll_into_view("example/rune-markdown--mermaid-large"));
    settle(&mut rt);
    settle(&mut rt);
    let last = drawn(&rt);
    assert!(last[12] && !last[0], "{last:?}");
    assert!(last.iter().filter(|d| **d).count() <= 7, "{last:?}");
}

/// The examples of the open page that are drawn.
fn shown(rt: &Rt) -> Vec<bool> {
    let all = rt.elements();
    let there = |id: &str| {
        let key = format!("name/{id}");
        all.iter().any(|e| e.key.as_deref() == Some(&*key))
    };
    examples(rt.state.page())
        .iter()
        .map(|e| there(e.id))
        .collect()
}

#[test]
fn a_browser_reaches_every_example_of_a_page_and_keeps_its_place() {
    for id in ["forms", "functions", "rune-code"] {
        let mut rt = window(false, Theme::Neutral, (1_400, 850));
        rt.state.near_only = true;
        open(&mut rt, id);
        assert!(shown(&rt)[0] && shown(&rt).contains(&false), "{id}");
        for (at, example) in examples(Page::from_id(id).unwrap()).iter().enumerate() {
            let key = format!("example/{}", example.id);
            rt.update({
                let key = key.clone();
                move |_, tx| tx.scroll_into_view(key)
            });
            settle(&mut rt);
            settle(&mut rt);
            assert!(shown(&rt)[at], "{key}");
            let place = |rt: &Rt| {
                let all = rt.elements();
                let e = all.iter().find(|e| e.key.as_deref() == Some(&*key));
                e.map(|e| (e.rect[1], e.visible[3]))
            };
            let first = place(&rt).unwrap();
            assert!(first.1 > 1.0, "{key} is in view");
            settle(&mut rt);
            assert_eq!(place(&rt), Some(first), "{key} stands still");
        }
    }
}

#[test]
fn a_browser_opens_and_closes_lists_at_once() {
    /// The options and windows in view.
    fn opened(rt: &Rt) -> Vec<(String, Option<String>)> {
        let of = ["option", "listbox", "dialog", "menu", "menuitem"];
        let all = rt.elements().into_iter();
        all.filter(|e| of.contains(&e.role) && e.visible[3] > 1.0)
            .map(|e| (e.role.to_string(), e.accessible_name.clone()))
            .collect()
    }
    for id in ["rune-form", "rune-selects", "rune-dates", "rune-popovers"] {
        let seen = [false, true].map(|only| {
            let mut rt = window(false, Theme::Neutral, (1_400, 850));
            rt.state.near_only = only;
            open(&mut rt, id);
            let all = rt.elements();
            let here = |e: &&ElementInfo| {
                e.key.as_deref().is_some_and(|k| k.ends_with("-trigger"))
                    && e.visible[3] > 1.0
                    // Below the title bar.
                    && (60.0..600.0).contains(&e.rect[1])
            };
            let triggers: Vec<String> = all
                .iter()
                .filter(here)
                .map(|e| e.path.clone())
                .take(3)
                .collect();
            assert!(!triggers.is_empty(), "{id}");
            let mut seen = Vec::new();
            for trigger in &triggers {
                click(&mut rt, trigger);
                seen.push(opened(&rt));
                press(&mut rt, Key::Escape);
                seen.push(opened(&rt));
            }
            seen
        });
        assert_eq!(seen[0], seen[1], "{id}");
        if id == "rune-form" {
            assert!(seen[1][0].len() > seen[1][1].len(), "{:?}", seen[1]);
        }
    }
}

#[test]
fn gal070_the_tables_show_their_rows() {
    let mut rt = window(false, Theme::Neutral, (1200, 6000));
    open(&mut rt, "rune-tables");
    let all = rt.elements();
    let page = Page::from_id("rune-tables").unwrap();
    for example in examples(page) {
        let name = format!("example/{}", example.id);
        let at = all.iter().position(|e| e.key.as_deref() == Some(&name));
        let rows = inside(&all, at.unwrap());
        let rows = rows
            .filter(|e| e.role == "row" && e.visible[3] > 1.0)
            .count();
        assert!(rows >= 3, "{name} shows {rows} rows");
    }
}

#[test]
fn gal071_a_link_is_named_and_opens_nothing() {
    let mut rt = window(false, Theme::Neutral, (1200, 6000));
    open(&mut rt, "rune-markdown/rune-markdown--basic");
    rt.click_by_role("link", "links");
    settle(&mut rt);
    let said = rt.elements();
    let said = said.iter().filter_map(|e| e.text.as_deref());
    assert!(said.into_iter().any(|t| t == "The link leads elsewhere"));
    assert_eq!(rt.state.address(), "rune-markdown/rune-markdown--basic");
}

#[test]
fn gal066_the_header_offers_the_themes_and_keeps_the_state() {
    let choices = catalog("theme_choice");
    let choices: Vec<_> = choices
        .iter()
        .map(|t| (text(t, "id"), text(t, "title")))
        .collect();
    assert_eq!(Theme::ALL.map(|t| (t.id(), t.title())).to_vec(), choices);

    for (width, control) in [(1200, 176.0), (900, 0.0)] {
        let mut rt = window(false, Theme::Neutral, (width, 800));
        assert_eq!(rt.state.theme(), Theme::Neutral);
        open(&mut rt, "navigation");
        click(&mut rt, "pat/pages/next");
        let address = rt.state.address();
        if control > 0.0 {
            assert_eq!(of(&rt.elements(), "theme").rect[2], control);
        }
        for theme in [Theme::Projectious, Theme::ProjectiousDeep, Theme::Neutral] {
            for appearance in Appearance::ALL {
                rt.state.set_appearance(appearance);
                rt.invalidate();
                let ground = rt.state.kit().c.page;
                open_themes(&mut rt);
                click(&mut rt, &format!("theme-list-option-{}", theme.id()));
                assert_eq!(rt.state.theme(), theme);
                let kit = rt.state.kit();
                assert_eq!(kit.dark, appearance == Appearance::Dark);
                assert!(theme != Theme::Projectious || ground != kit.c.page || kit.dark);
                assert_eq!(rt.state.address(), address, "the page stays");
                assert!(rt.find("pat/orders/5").is_some(), "its state too");
                rt.state.set_theme(Theme::Neutral);
                rt.invalidate();
                settle(&mut rt);
            }
        }
    }
}

#[test]
fn gal066_the_theme_is_chosen_by_keyboard_and_search() {
    let mut rt = window(false, Theme::Neutral, SIZE);
    for _ in 0..30 {
        let focused = rt.elements().into_iter().find(|e| e.focused);
        if focused.is_some_and(|e| e.path.contains("theme-list")) {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    press(&mut rt, Key::Down);
    for c in "deep".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    picture(&mut rt, "theme-list-search");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.theme(), Theme::ProjectiousDeep);
}

fn luminance(c: Color) -> f32 {
    0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
}

/// The contrast of a color drawn over a background, both in linear light.
fn contrast(color: Color, on: Color) -> f32 {
    let over = |v: f32, under: f32| v * color.a + under * (1.0 - color.a);
    let top = Color {
        r: over(color.r, on.r),
        g: over(color.g, on.g),
        b: over(color.b, on.b),
        a: 1.0,
    };
    let (a, b) = (luminance(top) + 0.05, luminance(on) + 0.05);
    a.max(b) / a.min(b)
}

fn weak(kit: &Kit) -> Vec<String> {
    let checkbox = kit.metrics.checkbox.and_then(|look| look.unchecked_border);
    let radio = kit
        .metrics
        .radio_look
        .and_then(|look| look.unchecked_border);
    let edges = [
        ("field", kit.elevation.input()[0].color),
        ("button", kit.elevation.button_neutral[0].color),
        ("box", checkbox.unwrap_or(kit.c.border_weak)),
        ("radio button", radio.unwrap_or(kit.c.border_strong)),
    ];
    let mut out = Vec::new();
    for (ground, on) in [("page", kit.c.page), ("card", kit.c.bg_base)] {
        let edges = edges.iter().map(|&(name, color)| (name, color, 3.0));
        for (name, color, least) in edges.chain([("quiet text", kit.c.text_muted, 4.5)]) {
            let found = contrast(color, on);
            if found < least {
                out.push(format!("{name} on the {ground}: {found:.2}"));
            }
        }
    }
    out
}

#[test]
fn gal043_edges_and_quiet_text_can_be_read_in_each_theme() {
    let mut found = Vec::new();
    for theme in Theme::ALL {
        for appearance in Appearance::ALL {
            let mut gallery = Gallery::new();
            gallery.set_appearance(appearance);
            gallery.set_theme(theme);
            let at = format!("{} {}", theme.id(), appearance.id());
            found.extend(
                weak(&gallery.kit())
                    .iter()
                    .map(|line| format!("{at}: {line}")),
            );
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[allow(clippy::disallowed_methods)] // A test writes its pictures.
fn picture(rt: &mut Rt, name: &str) {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let ground = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, SIZE, ground)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/snapshots");
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

/// GAL-013 for the themes of projectious.work; `tests/gallery.rs` draws the neutral one.
fn every_page_in(theme: Theme) {
    for appearance in Appearance::ALL {
        for page in PAGES {
            let mut rt = window(appearance == Appearance::Dark, theme, SIZE);
            open(&mut rt, page.id());
            assert!(rt.find(&format!("page/{}", page.id())).is_some());
            let name = format!("{}-{}-{}", page.id(), theme.id(), appearance.id());
            picture(&mut rt, &name);
        }
    }
}

#[test]
fn gal013_every_page_is_drawn_with_projectious() {
    every_page_in(Theme::Projectious);
}

#[test]
fn gal013_every_page_is_drawn_with_projectious_deep() {
    every_page_in(Theme::ProjectiousDeep);
}

#[test]
fn the_open_list_of_the_themes() {
    for (dark, name) in [(false, "theme-list-light"), (true, "theme-list-dark")] {
        let mut rt = window(dark, Theme::Projectious, SIZE);
        open_themes(&mut rt);
        picture(&mut rt, name);
    }
}

#[test]
fn gal074_the_list_offers_each_family_and_each_further_theme_once() {
    let entries = Theme::entries();
    assert_eq!(entries[..3], Theme::ALL);
    let mut offered = Vec::new();
    for entry in &entries[3..] {
        let one = color_theme(entry.id()).unwrap();
        let both = [ThemeAppearance::Light, ThemeAppearance::Dark]
            .map(|appearance| family_theme(one.family(), appearance));
        let family = both.iter().flatten().any(|t| t.id() == one.id());
        if family {
            assert_eq!(entry.title(), one.family_name());
            let dark = both[1].or(both[0]).unwrap();
            assert_eq!(entry.id(), dark.id(), "the key of a family");
            offered.extend(both.iter().flatten().map(|t| t.id()));
            assert_eq!(entry.only().is_none(), both.iter().all(Option::is_some));
        } else {
            assert_eq!(entry.title(), one.name());
            offered.push(one.id());
            assert!(entry.only().is_some());
        }
    }
    offered.sort_unstable();
    let mut all: Vec<_> = color_themes().iter().map(|t| t.id()).collect();
    all.sort_unstable();
    assert_eq!(offered, all);
}

#[test]
fn gal074_the_search_reads_titles_and_families() {
    let mut rt = window(false, Theme::Neutral, SIZE);
    let found = |rt: &mut Rt, query: &str| -> Vec<&'static str> {
        open_themes(rt);
        for c in query.chars() {
            press(rt, Key::Text(c.to_string()));
        }
        let shown = rt.elements();
        let key = |t: &Theme| format!("theme-list-option-{}", t.id());
        let listed = |t: &Theme| shown.iter().any(|e| e.key.as_deref() == Some(&key(t)));
        let ids = Theme::entries()
            .iter()
            .filter(|t| listed(t))
            .map(|t| t.id())
            .collect();
        press(rt, Key::Escape);
        press(rt, Key::Escape);
        settle(rt);
        ids
    };
    assert_eq!(found(&mut rt, "WORK deep"), ["projectious-deep"]);
    let nord = found(&mut rt, "nord");
    assert!(!nord.is_empty());
    for id in nord {
        let theme = color_theme(id).unwrap();
        let names = format!("{} {}", theme.name(), theme.family_name());
        assert!(names.to_lowercase().contains("nord"), "{names}");
    }
    assert!(found(&mut rt, "no such theme").is_empty());
}

#[test]
fn gal074_a_theme_with_one_appearance_disables_the_choice_and_says_why() {
    for (wanted, dark) in [(Appearance::Dark, false), (Appearance::Light, true)] {
        let theme = Theme::entries()
            .into_iter()
            .find(|t| t.only().is_some_and(|only| only != wanted))
            .unwrap();
        let mut rt = window(!dark, Theme::Neutral, SIZE);
        rt.state.set_appearance(wanted);
        rt.invalidate();
        open_themes(&mut rt);
        let option = format!("theme-list-option-{}", theme.id());
        rt.update({
            let option = option.clone();
            move |_, tx| tx.scroll_into_view(&option)
        });
        settle(&mut rt);
        click(&mut rt, &option);
        assert_eq!(rt.state.theme(), theme);
        assert_eq!(rt.state.kit().dark, dark);
        let page = rt.accessibility_json().to_string();
        let only = if dark { "dark" } else { "light" };
        let reason = format!("{} has only a {only} appearance", theme.title());
        assert!(page.contains(&reason), "{reason}");
        for choice in ["light", "dark", "system"] {
            click(&mut rt, &format!("appearance/{choice}"));
            assert_eq!(rt.state.kit().dark, dark);
        }
        picture(&mut rt, &format!("theme-only-{only}"));
        rt.state.set_theme(Theme::Neutral);
        assert_eq!(rt.state.appearance(), wanted, "the choice comes back");
    }
}

#[test]
fn gal011_gal043_the_start_page_and_the_contrasts_of_each_color_theme() {
    let mut found = Vec::new();
    for theme in color_themes() {
        let appearance = match theme.appearance() {
            ThemeAppearance::Light => Appearance::Light,
            ThemeAppearance::Dark => Appearance::Dark,
        };
        let family = family_theme(theme.family(), theme.appearance());
        let default = family.is_some_and(|t| t.id() == theme.id());
        let entry = Theme::entries().into_iter().find(|entry| {
            entry.id() == theme.id() || default && entry.title() == theme.family_name()
        });
        let entry = entry.unwrap_or_else(|| panic!("{} is offered", theme.id()));
        let rt = window(appearance == Appearance::Dark, entry, SIZE);
        assert!(rt.find("page/start").is_some(), "{}", theme.id());
        let kit = rt.state.kit();
        assert_eq!(kit.c.bg_base, theme.kit().increased_contrast().c.bg_base);
        assert_eq!(kit.ext::<Design>().density, Density::Regular);
        found.extend(
            weak(&kit)
                .iter()
                .map(|line| format!("{}: {line}", theme.id())),
        );
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
