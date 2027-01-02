//! Pages of the TeX engine as a view (`latex-engine`).
#![cfg(feature = "latex-engine")]
#![allow(clippy::unwrap_used)]

use rune_kit_extended::model::typeset::Sheet;
use rune_kit_extended::model::typeset::engine::drawing::{
    Drawing, Face, Figure, Glyph, Item, Link, Mixing, Page, Paint, Segment, Target, Transform,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::typeset::SheetView;

const WORDS: &str = "Pages of TeX";

/// A page with one line of square letters and a link.
fn drawing() -> Drawing {
    let square = vec![
        Segment::Move([0.05, 0.0]),
        Segment::Line([0.45, 0.0]),
        Segment::Line([0.45, 0.7]),
        Segment::Line([0.05, 0.7]),
        Segment::Close,
    ];
    let glyph = |c: char| Glyph {
        outline: square.clone(),
        text: c.to_string(),
        width: 0.5,
    };
    let letters = WORDS.chars().zip(0_u16..).filter(|(c, _)| *c != ' ');
    let item = |(_, at): (char, u16)| Item {
        shape: Figure::Letter {
            font: 0,
            code: at,
            at: Transform([10.0, 0.0, 0.0, -10.0, 20.0 + 5.0 * f64::from(at), 40.0]),
        },
        paint: Paint::Color([0.0; 3]),
        alpha: 1.0,
        clip: None,
        mask: None,
        group: None,
        mixing: Mixing::Normal,
    };
    Drawing {
        pages: vec![Page {
            width: 200.0,
            height: 100.0,
            items: letters.clone().map(item).collect(),
            links: vec![Link {
                area: [20.0, 60.0, 80.0, 75.0],
                target: Target::Address("https://example.org".to_owned()),
                border: None,
            }],
            ..Page::default()
        }],
        fonts: vec![Face {
            name: "square".to_owned(),
            glyphs: letters.map(|(c, at)| (at, glyph(c))).collect(),
        }],
        ..Drawing::default()
    }
}

struct App {
    sheet: Sheet,
    opened: Vec<String>,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    SheetView::new(&app.sheet)
        .scale(2.0)
        .label("Page 1")
        .on_link(|app: &mut App, target, _| {
            if let Target::Address(address) = target {
                app.opened.push(address.clone());
            }
        })
        .build("page", &Kit::neutral(false))
}

fn run() -> Runtime<App> {
    let app = App {
        sheet: Sheet::all(&drawing()).remove(0),
        opened: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, (400.0, 200.0), Env::new(false, 1.0));
    rt.frame(1.0 / 60.0);
    rt
}

fn press<S: 'static>(rt: &mut Runtime<S>, [x, y]: [f32; 2], times: usize) {
    for _ in 0..times {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
}

fn copied<S: 'static>(rt: &mut Runtime<S>) -> String {
    let mut keys = KeyEvent::from(Key::Command('c'));
    keys.mods.cmd = true;
    rt.key(keys);
    rt.frame(1.0 / 60.0);
    let copy = rt.take_copy_request();
    copy.map_or_else(String::new, |copy| copy.content().text().to_owned())
}

#[test]
fn a_line_is_selected_where_its_letters_stand() {
    let mut rt = run();
    press(&mut rt, [60.0, 74.0], 3);
    assert_eq!(copied(&mut rt), WORDS);
    // The text lies over the letters from the first to the last.
    let elements = rt.elements();
    let line = elements.iter().find(|e| e.key.as_deref() == Some("line/0"));
    let [x, _, w, _] = line.unwrap().rect;
    assert!((x - 40.0).abs() < 1.0 && (w - 120.0).abs() < 2.0, "{x} {w}");
}

#[test]
fn a_link_tells_where_it_leads() {
    let mut rt = run();
    press(&mut rt, [80.0, 135.0], 1);
    assert_eq!(rt.state.opened, ["https://example.org"]);
}

#[test]
fn a_voice_finds_the_text_and_the_link() {
    let rt = run();
    let tree = rt.accessibility_json().to_string();
    for part in ["Page 1", WORDS, "https://example.org"] {
        assert!(tree.contains(part), "{part}: {tree}");
    }
}

#[cfg(feature = "viewers")]
#[test]
fn the_page_view_shows_drawn_pages() {
    use rune_kit_extended::model::base::Loadable;
    use rune_kit_extended::model::viewers::{PageDocument, PageSize};
    use rune_kit_extended::view::viewers::{PageContent, PageView, PageViewEvent, PageViewState};

    struct Reader {
        sheet: Sheet,
        pages: PageViewState,
    }
    fn view(app: &Reader, _: &mut Cx<Reader>) -> El {
        PageView::new(
            "tex",
            "article.tex",
            |app: &Reader| &app.pages,
            |app: &mut Reader| &mut app.pages,
        )
        .on_event(|app, event, _| {
            if let PageViewEvent::PagesNeeded { request, pages, .. } = event {
                for page in pages {
                    let sheet = app.sheet.clone();
                    let content = PageContent::drawn(sheet.text(), move |key, share, kit| {
                        SheetView::new(&sheet).scale(share).build(key, kit)
                    });
                    let _ = app.pages.set_page(request, page, Loadable::Ready(content));
                }
            }
        })
        .build(app, &Kit::neutral(false))
    }
    let document = PageDocument::new(vec![PageSize::new(200.0, 100.0); 3]).unwrap();
    let app = Reader {
        sheet: Sheet::all(&drawing()).remove(0),
        pages: PageViewState::new(document),
    };
    let mut rt = Runtime::new(app, view, (600.0, 500.0), Env::new(false, 1.0));
    for _ in 0..5 {
        rt.frame(1.0 / 60.0);
    }
    let elements = rt.elements();
    let line = elements
        .iter()
        .find(|e| e.key.as_deref().is_some_and(|k| k.contains("line/0")))
        .unwrap()
        .rect;
    drop(elements);
    press(&mut rt, [line[0] + 5.0, line[1] + line[3] / 2.0], 3);
    assert_eq!(copied(&mut rt), WORDS);
}
