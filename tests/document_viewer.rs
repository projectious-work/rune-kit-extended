//! The document viewer (`document-viewer@v4`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "document-view")]

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Color, Cx, El, Env, Image, ImageCache, Key, KeyEvent, Mods, Runtime, col, row, text,
};
use rune_kit_extended::rune_kit::{Kit, MarkdownRenderers};
use rune_kit_extended::view::document::{
    DocumentEvent, DocumentLimits, DocumentOutline, DocumentSearch, DocumentState, DocumentView,
    LinkTarget,
};
use rune_kit_extended::view::tokens::DocumentTokens;
use serde_json::Value;

const SIZE: (u32, u32) = (900, 500);

struct App {
    document: DocumentState,
    dark: bool,
    data: Loadable<()>,
    renderers: MarkdownRenderers,
    asked: Rc<RefCell<Vec<String>>>,
    events: Vec<DocumentEvent>,
    /// The picture that the host gives for every image, and the most bytes of it.
    image: Option<Image>,
    image_bytes: usize,
    image_pixels: usize,
}

fn app(source: &str) -> App {
    let mut document = DocumentState::new("doc");
    document
        .set_source(source, &DocumentLimits::default())
        .unwrap();
    App {
        document,
        dark: false,
        data: Loadable::Ready(()),
        renderers: MarkdownRenderers::new(),
        asked: Rc::default(),
        events: Vec::new(),
        image: None,
        image_bytes: DocumentLimits::default().image_bytes,
        image_pixels: DocumentLimits::default().image_pixels,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let asked = Rc::clone(&app.asked);
    let image = app.image.clone();
    let document = DocumentView::new()
        .limits(DocumentLimits {
            image_bytes: app.image_bytes,
            image_pixels: app.image_pixels,
            ..DocumentLimits::default()
        })
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .images(move |source| {
            asked.borrow_mut().push(source.into());
            image.clone()
        })
        .renderers(app.renderers.clone())
        .data(app.data.clone());
    row()
        .size(SIZE.0 as f32, SIZE.1 as f32)
        .fill(kit.c.bg_base)
        .children([
            col().w(220.0).padding(12.0).child(
                DocumentOutline::new(|a: &mut App| &mut a.document).build(&app.document, &kit),
            ),
            col().grow(1.0).self_stretch().min_h(0.0).children([
                DocumentSearch::new(|a: &mut App| &mut a.document).build(&app.document, &kit),
                document.build(&app.document, &kit),
            ]),
        ])
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(
        app,
        view,
        (SIZE.0 as f32, SIZE.1 as f32),
        Env::new(false, 1.0),
    );
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn nodes(rt: &mut Runtime<App>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if map.contains_key("role") {
                    out.push(value.clone());
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

fn names(rt: &mut Runtime<App>, role: &str) -> Vec<String> {
    let all = nodes(rt);
    let all = all.iter().filter(|n| n["role"] == role);
    all.map(|n| n["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn all_text(rt: &mut Runtime<App>) -> String {
    nodes(rt).iter().map(|n| n.to_string()).collect()
}

/// A document of many blocks, longer than any window.
fn long() -> String {
    (0..60)
        .map(|i| format!("# Part {i}\n\nSome words of part {i}, and *Mül*ler.\n\n"))
        .collect()
}

/// Whether the element is within the window.
fn visible(rt: &Runtime<App>, key: &str) -> bool {
    rt.presented(key)
        .is_some_and(|p| p.0[1] >= 0.0 && p.0[1] + p.0[3] <= SIZE.1 as f32)
}

#[test]
fn doc002_and_doc011_the_outline_leads_to_the_headings() {
    let mut rt = run(app("# One\n\n## Two *b*\n\n> # Quoted\n\n### Three\n"));
    let entries: Vec<_> = rt
        .state
        .document
        .outline()
        .iter()
        .map(|h| (h.level, h.text.as_str()))
        .collect();
    assert_eq!(entries, [(1, "One"), (2, "Two b"), (3, "Three")]);
    assert_eq!(names(&mut rt, "navigation"), ["Contents"]);

    let mut rt = run(app(&long()));
    let last = rt.state.document.outline().last().unwrap().key.clone();
    assert!(!visible(&rt, &last), "the last part is far below");
    rt.click("doc/outline/3");
    settle(&mut rt);
    let third = rt.state.document.outline()[3].key.clone();
    assert!(visible(&rt, &third));
    rt.update(|a: &mut App, tx| a.document.go_to(59, tx));
    settle(&mut rt);
    assert!(
        visible(&rt, &last),
        "{:?}",
        rt.presented(&last).map(|p| p.0)
    );
}

#[test]
fn doc013_the_outline_works_by_keyboard() {
    let mut rt = run(app(&long()));
    click(&mut rt, "doc/outline/0");
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Enter);
    let current = nodes(&mut rt)
        .iter()
        .filter(|n| n["current"] == "location")
        .count();
    assert_eq!(current, 1, "one entry is marked");
    let marked = nodes(&mut rt)
        .into_iter()
        .find(|n| n["current"] == "location")
        .unwrap();
    assert_eq!(marked["name"], "Part 1");
}

#[test]
fn doc003_to_doc005_search_finds_what_is_drawn() {
    let mut rt = run(app(&long()));
    click(&mut rt, "doc/query");
    for c in "muller".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    assert_eq!(rt.state.document.matches(), 60);
    assert!(all_text(&mut rt).contains("1 of 60"));
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.document.current(), Some(1));
    for _ in 0..2 {
        click(&mut rt, "doc/previous");
    }
    assert_eq!(
        rt.state.document.current(),
        Some(59),
        "it wraps at the start"
    );
    // A mark is no element; its paragraph is one.
    assert!(visible(&rt, "b119"), "the last match is shown");
    let pixels = picture(&mut rt);
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/document");
    save(&folder, "last-match.png", &png.unwrap());
    click(&mut rt, "doc/next");
    assert_eq!(rt.state.document.current(), Some(0));
    click(&mut rt, "doc/previous");
    rt.state
        .document
        .set_source("Müller, *MÜL*LER", &DocumentLimits::default())
        .unwrap();
    assert_eq!(
        (rt.state.document.matches(), rt.state.document.current()),
        (2, Some(1))
    );
    rt.state.document.set_query("");
    assert_eq!(
        (rt.state.document.matches(), rt.state.document.current()),
        (0, None)
    );
}

#[test]
fn doc014_the_source_can_be_copied() {
    let mut rt = run(app("# One\n\n*two*"));
    click(&mut rt, "doc/copy");
    let copied = rt.take_copy_request().unwrap();
    assert_eq!(copied.content().text(), "# One\n\n*two*");
}

#[test]
fn doc020_and_doc021_links_are_only_reported() {
    let source = "[web](https://a.example/x) [file](guide.md) [here](#part) \
        [bad](javascript:alert) [worse](JavaScript:alert) [disk](file:///etc/passwd) [host](//evil.example)";
    let mut rt = run(app(source));
    let mut links = names(&mut rt, "link");
    links.retain(|name| !name.is_empty());
    assert_eq!(links, ["web", "file", "here"], "the others are plain text");
    let text = all_text(&mut rt);
    assert!(
        ["bad", "worse", "disk", "host"]
            .iter()
            .all(|word| text.contains(word))
    );
    click(&mut rt, "doc/copy");
    for _ in 0..3 {
        press(&mut rt, Key::Tab);
        press(&mut rt, Key::Enter);
    }
    let link = |target| DocumentEvent::Link(target);
    assert_eq!(
        rt.state.events,
        [
            link(LinkTarget::Address("https://a.example/x".into())),
            link(LinkTarget::Relative("guide.md".into())),
            link(LinkTarget::Anchor("part".into())),
        ]
    );
}

#[test]
fn doc022_an_image_is_a_placeholder_until_the_host_gives_it() {
    let mut rt = run(app(
        "before\n\n![A tree](https://track.example/x.png)\n\nafter",
    ));
    assert!(names(&mut rt, "image").contains(&"A tree".to_owned()));
    let asked = rt.state.asked.borrow();
    assert!(!asked.is_empty() && asked.iter().all(|s| s == "https://track.example/x.png"));
}

#[test]
fn doc024_and_doc025_html_is_text_and_blocks_have_their_renderer() {
    let source = "<script>alert(1)</script>\n\n```note\nhello\n```\n";
    let mut rt = run(app(source));
    assert!(all_text(&mut rt).contains("<script>"));
    assert!(rt.find("own").is_none(), "without a renderer it is code");
    let renderers = MarkdownRenderers::new().with_fence("note", |source, _| {
        Some(text(format!("note: {source}")).key("own"))
    });
    let rt = run(App {
        renderers,
        ..app(source)
    });
    assert!(rt.find("own").is_some());
}

#[test]
fn doc001_limits_keep_the_old_document() {
    let mut document = app("# Old").document;
    let limits = DocumentLimits {
        document_bytes: 1_000,
        ..DocumentLimits::default()
    };
    let deep = format!("{} x", ">".repeat(33));
    for (source, limit) in [
        ("x".repeat(1_001), "document_bytes"),
        (deep, "markdown_nesting"),
    ] {
        let error = document.set_source(source, &limits).unwrap_err();
        assert_eq!(error.code(), "limit_exceeded");
        assert!(error.to_string().contains(limit));
        assert_eq!((document.source(), document.outline().len()), ("# Old", 1));
    }
    assert!(
        document
            .set_source(format!("{} x", ">".repeat(32)), &limits)
            .is_ok()
    );
}

/// Each source took from ten seconds to several minutes before.
#[test]
fn doc008_a_document_cannot_stop_the_application() {
    let mut document = app("# Old").document;
    let signs = "<-".repeat(200_000);
    let closed = format!("{}{}", "http://".repeat(500), ")".repeat(8_000));
    for source in [
        "http://a.b".repeat(400_000),
        // The parser puts these two addresses together only later.
        "www&#46;a".repeat(100_000),
        closed.clone(),
        format!("> - {closed}"),
        "\u{202e}".repeat(200_000),
        "&#x202e;".repeat(200_000),
        signs.clone(),
        "a->b ".repeat(200_000),
        "*_".repeat(25_000),
        // Shorter than `diagram_bytes`, which would refuse it first.
        format!(
            "```mermaid\nflowchart LR\n  A[\"{}\"] --> B\n```",
            "<-".repeat(60_000)
        ),
        format!("> ```\n> {}\n> ```", "\u{200d}\t".repeat(100_000)),
        format!("# {signs}"),
        format!("1. > {signs}"),
        format!("|a|\n|-|\n|{signs}|"),
        format!("![{signs}](x)"),
        // Each paragraph is quick, but Rune reads all of them at once.
        format!("{}\n\n", "http://".repeat(5_700)).repeat(30),
        // Marks without the letter that they belong to.
        "\u{f76} ".repeat(2_000),
        format!("- {}\n", "a\u{dd2}".repeat(300)).repeat(50),
        // A list is built whole.
        "- a\n".repeat(200_000),
        "- - a\n".repeat(30_000),
        "> a\n>\n".repeat(60_000),
        "a\n\n".repeat(1_000_000),
        "# a\n".repeat(150_000),
    ] {
        let start: String = source.chars().take(12).collect();
        let error = document.set_source(source, &DocumentLimits::default());
        let error = error.expect_err(&start).to_string();
        assert!(error.contains("paragraph_effort"), "{start}: {error}");
        assert_eq!((document.source(), document.outline().len()), ("# Old", 1));
    }
    // Code is quick to draw, and long prose stays readable.
    let code = format!("```\n{signs}\n```\n\n");
    let steps = "  A[\"Read <-> write\"] -->|\"a -> b\"| B\n".repeat(5_000);
    let code = format!("{code}```mermaid\nflowchart LR\n{steps}```\n\n");
    let prose = "See https://example.com/a_(b) -> or (c); it is fine.\n".repeat(190);
    let list = "- An item with a [link](https://example.com) -> and **more**.\n".repeat(5_000);
    let long = format!("{code}{list}\n{}", format!("{prose}\n").repeat(500));
    assert!(
        document
            .set_source(long, &DocumentLimits::default())
            .is_ok()
    );
}

#[test]
fn doc015_states_have_their_presets() {
    for (data, word) in [
        (Loadable::Loading, "Loading"),
        (Loadable::Failed("no access".into()), "no access"),
        (Loadable::Ready(()), "Nothing here yet"),
    ] {
        let mut rt = run(App { data, ..app(" \n") });
        assert!(all_text(&mut rt).contains(word), "{word}");
    }
}

/// The picture as RGBA bytes.
fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn doc010_the_document_is_drawn_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/document");
    let source = "# Release notes\n\nThe **grid** keeps [your selection](https://a.example) when rows move, and `Ctrl+C` \
        copies it.\n\n## What is new\n\n- Müller asked for sums\n- Search without accents\n\n> A quote from the team.\n\n\
        | City | Amount |\n|---|---:|\n| Bonn | 7.10 |\n| Ulm | 12.50 |\n\n![A chart of sales](x.png)\n\n### Details\n\n\
        ```rust\nlet sum = 0.1 + 0.2;\n```\n";
    for dark in [false, true] {
        let mut rt = run(App {
            dark,
            ..app(source)
        });
        rt.state.document.set_query("s");
        click(&mut rt, "doc/outline/1");
        click(&mut rt, "doc/next");
        let pixels = picture(&mut rt);
        let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
        save(
            &folder,
            &format!("{}.png", if dark { "dark" } else { "light" }),
            &png.unwrap(),
        );
    }
}

/// A document of this many headings.
fn headings(count: usize) -> String {
    (0..count).map(|i| format!("# H{i}\n\n")).collect()
}

#[test]
fn doc002_a_long_outline_builds_only_what_is_in_view() {
    let built = |count: usize| {
        let mut rt = run(app(&headings(count)));
        assert!(rt.find("doc/outline/0").is_some(), "{count}");
        names(&mut rt, "link").len()
    };
    let (some, many) = (built(1_000), built(20_000));
    assert!(some < 60, "{some}");
    assert!(many <= some + 2, "{many} entries instead of {some}");
    // The keyboard goes on past what was built at first.
    let mut rt = run(app(&headings(1_000)));
    click(&mut rt, "doc/outline/0");
    for _ in 0..40 {
        press(&mut rt, Key::Tab);
    }
    press(&mut rt, Key::Enter);
    let marked = nodes(&mut rt)
        .into_iter()
        .find(|n| n["current"] == "location")
        .unwrap();
    assert_eq!(marked["name"], "H40");
}

#[test]
fn doc012_a_match_far_among_many_is_marked_and_shown() {
    // One paragraph far higher than the window: only the mark itself says where to scroll.
    let mut rt = run(app(&"e and some more words. ".repeat(2_000)));
    rt.state.document.set_query("e");
    settle(&mut rt);
    rt.update(|a: &mut App, tx| a.document.previous(tx));
    settle(&mut rt);
    assert_eq!(
        rt.state.document.current(),
        Some(rt.state.document.matches() - 1)
    );
    let block = rt.presented("b0").unwrap().0;
    let bottom = block[1] + block[3];
    assert!(
        block[1] < -1000.0 && bottom <= SIZE.1 as f32 + 1.0,
        "the end of the paragraph is in view: {block:?}"
    );
}

#[test]
fn doc023_an_image_is_drawn_only_within_its_limit() {
    let cache = ImageCache::new(std::sync::Arc::new(|| {}));
    let pixels = [255, 0, 0, 255].repeat(64 * 64);
    let image = cache.rgba(64, 64, pixels);
    let bytes = image.decoded_bytes();
    assert!(bytes > 0, "the size is known");
    let red = |limit: usize, pixels: usize| {
        let mut app = app("![A tree](tree.png)");
        app.image = Some(image.clone());
        app.image_bytes = limit;
        app.image_pixels = pixels;
        let mut rt = run(app);
        let drawn = picture(&mut rt);
        let pixels = drawn.as_chunks::<4>().0.iter();
        pixels
            .filter(|p| p[0] > 240 && p[1] < 15 && p[2] < 15)
            .count()
    };
    assert!(red(bytes, 64 * 64) > 1_000, "within both limits");
    assert_eq!(red(bytes - 1, 64 * 64), 0, "above the limit of bytes");
    assert_eq!(red(bytes, 64 * 64 - 1), 0, "above the limit of pixels");
    // The default of bytes holds the default of pixels at 4 bytes with its smaller levels.
    let limits = DocumentLimits::default();
    assert_eq!(limits.image_pixels, 40_000_000);
    assert!(limits.image_bytes >= limits.image_pixels * 4 * 4 / 3);
}

#[test]
fn doc014_text_can_be_selected_and_copied() {
    let mut rt = run(app("Some words to select."));
    let [x, y, w, h] = rt.presented("b0").unwrap().0;
    rt.pointer_down(x + 1.0, y + h / 2.0);
    settle(&mut rt);
    rt.pointer_move(x + w - 1.0, y + h / 2.0);
    settle(&mut rt);
    rt.pointer_up(x + w - 1.0, y + h / 2.0);
    settle(&mut rt);
    rt.key(KeyEvent {
        key: Key::Command('c'),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    settle(&mut rt);
    let copied = rt.take_copy_request().unwrap();
    assert_eq!(copied.content().text(), "Some words to select.");
}

/// How many pixels have the background of a match, and how many the frame of the current one.
fn marked_pixels(rt: &mut Runtime<App>) -> (usize, usize) {
    let kit = Kit::neutral(false);
    let tokens = kit.ext::<DocumentTokens>();
    let drawn = picture(rt);
    let count = |color: Color| {
        let color = color.premul_srgb(1.0).map(|c| (c * 255.0).round() as u8);
        let near = |p: &&[u8; 4]| p.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= 2);
        drawn.as_chunks::<4>().0.iter().filter(near).count()
    };
    (count(tokens.search_match), count(tokens.search_current))
}

#[test]
fn doc012_a_match_in_the_description_of_an_image_is_marked() {
    for source in [
        "![A picture that is missing](x.png)",
        "- one\n- two\n\n  ![A picture that is missing](x.png)",
        "> ![A picture that is missing](x.png)",
    ] {
        let mut rt = run(app(source));
        assert_eq!(marked_pixels(&mut rt), (0, 0), "{source}");
        rt.state.document.set_query("PICTURE");
        settle(&mut rt);
        assert_eq!(rt.state.document.matches(), 1);
        let (match_, current) = marked_pixels(&mut rt);
        assert!(match_ > 100 && current > 50, "{source}: {match_} {current}");
        let names = names(&mut rt, "image");
        assert_eq!(names, ["A picture that is missing"], "{source}");
    }
}

#[test]
fn doc012_only_one_of_two_equal_images_has_the_current_match() {
    let image = "![A picture](x.png)";
    let source = format!("picture\n\n{image}\n\n![Other](x.png)\n\n{image}");
    let mut rt = run(app(&source));
    rt.state.document.set_query("picture");
    settle(&mut rt);
    assert_eq!(rt.state.document.matches(), 3);
    let mut seen = Vec::new();
    for _ in 0..3 {
        let (_, current) = marked_pixels(&mut rt);
        seen.push((current, picture(&mut rt)));
        rt.update(|a: &mut App, tx| a.document.next(tx));
        settle(&mut rt);
    }
    // The same word has the same frame, each time in another place.
    assert!(seen[0].0 > 50);
    assert!(
        seen.iter()
            .all(|(n, _)| n.abs_diff(seen[0].0) < seen[0].0 / 4)
    );
    assert!(seen[0].1 != seen[1].1 && seen[1].1 != seen[2].1);
}

#[test]
fn doc023_a_picture_of_the_host_stays_while_the_search_finds_its_description() {
    let cache = ImageCache::new(std::sync::Arc::new(|| {}));
    let mut app = app("![A tree](tree.png)");
    app.image = Some(cache.rgba(64, 64, [255, 0, 0, 255].repeat(64 * 64)));
    let mut rt = run(app);
    let before = picture(&mut rt);
    let red = |drawn: &[u8]| {
        let pixels = drawn.as_chunks::<4>().0.iter();
        pixels.filter(|p| p[0] > 240 && p[1] < 15).count()
    };
    rt.state.document.set_query("tree");
    settle(&mut rt);
    assert!(red(&before) > 1_000);
    assert_eq!(red(&picture(&mut rt)), red(&before));
}
