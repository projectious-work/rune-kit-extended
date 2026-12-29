//! Stars, masked texts, one-time codes, signatures and barcodes (`special-inputs`, `barcodes`),
//! without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "special-inputs")]

use rune_kit_extended::model::form::{
    BarcodeModules, LinearKind, Mask, QrLevel, Signature, linear_code, qr_code,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, el};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::messages::InputMessages;
use rune_kit_extended::view::patterns::{
    Barcode, CodeDraft, CodeEvent, CodeInput, MaskDraft, MaskEvent, MaskedInput, Rating,
    RatingValue, SignatureDraft, SignaturePad, SignatureValue,
};
use serde_json::Value;

#[derive(Clone, Copy, PartialEq)]
enum Show {
    Rating,
    Mask,
    Code,
    Signature,
    Qr,
    Bars,
}

struct App {
    kit: Kit,
    show: Show,
    enabled: bool,
    required: bool,
    stars: Option<u8>,
    mask: Mask,
    masked: MaskDraft,
    mask_events: Vec<MaskEvent>,
    code: CodeDraft,
    code_events: Vec<CodeEvent>,
    signature: SignatureDraft,
    signed: Vec<Option<SignatureValue>>,
    qr: BarcodeModules,
    bars: BarcodeModules,
}

fn app(show: Show) -> App {
    App {
        kit: Kit::neutral(false),
        show,
        enabled: true,
        required: false,
        stars: None,
        mask: Mask::new("AA99 9999 99").unwrap(),
        masked: MaskDraft::default(),
        mask_events: Vec::new(),
        code: CodeDraft::default(),
        code_events: Vec::new(),
        signature: SignatureDraft::default(),
        signed: Vec::new(),
        qr: qr_code("https://example.com/t/4711", QrLevel::Medium).unwrap(),
        bars: linear_code(LinearKind::Ean13, "400638133393").unwrap(),
    }
}

/// The input that is shown; one that is not enabled has no handler.
fn shown(app: &App) -> El {
    let kit = &app.kit;
    match app.show {
        Show::Rating => {
            let mut rating = Rating::new("i", "Quality", app.stars);
            if app.required {
                rating = rating.required();
            }
            if app.enabled {
                rating = rating.on_change(|app: &mut App, stars, _| app.stars = stars);
            }
            let average = RatingValue::new(4.26).count(128);
            col()
                .gap(16.0)
                .child(rating.build(kit))
                .child(average.build(kit))
        }
        Show::Mask => {
            let mut input = MaskedInput::new("i", "Account", &app.mask, &app.masked);
            if app.enabled {
                input = input.on_event(
                    |app: &mut App| &mut app.masked,
                    |app, event, _| app.mask_events.push(event),
                );
            }
            input.build(kit)
        }
        Show::Code => {
            let mut input = CodeInput::new("i", "Code", 6, &app.code);
            if app.enabled {
                input = input.on_event(
                    |app: &mut App| &mut app.code,
                    |app, event, _| app.code_events.push(event),
                );
            }
            input.build(kit)
        }
        Show::Signature => {
            let mut pad = SignaturePad::new("i", "Signature", &app.signature);
            if app.enabled {
                pad = pad.on_change(
                    |app: &mut App| &mut app.signature,
                    |app, _| app.signed.push(app.signature.value()),
                );
            }
            pad.build(kit)
        }
        Show::Qr => Barcode::new("Ticket", &app.qr).build(kit),
        Show::Bars => Barcode::new("Article", &app.bars).build(kit),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let page = col()
        .w_full()
        .h_full()
        .padding(16.0)
        .gap(16.0)
        .items_start()
        .fill(app.kit.c.bg_base)
        .child(shown(app).key("shown"))
        .child(el().size(10.0, 10.0).focusable(true).key("after"));
    rune_kit::root(page, Vec::new())
}

const SIZE: (f32, f32) = (390.0, 400.0);

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn type_text(rt: &mut Runtime<App>, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

fn says(rt: &mut Runtime<App>, text: &str) -> bool {
    fn walk(value: &Value, text: &str) -> bool {
        let fields = ["name", "description", "value"];
        let own = |f: &&str| value[*f].as_str().is_some_and(|t| t.contains(text));
        let mut children = value["children"].as_array().into_iter().flatten();
        fields.iter().any(own) || children.any(|c| walk(c, text))
    }
    let tree = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    walk(&tree, text)
}

fn focused(rt: &Runtime<App>) -> String {
    let elements = rt.elements();
    let at = elements.iter().find(|e| e.focused);
    at.map(|e| format!("{} {}", e.path, e.key.clone().unwrap_or_default()))
        .unwrap_or_default()
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let (width, height) = (SIZE.0 as u32, SIZE.1 as u32);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (width, height),
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, width, height));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

/// The pictures to look at, below `target/special-inputs`.
#[test]
// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn pictures_of_each_input() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/special-inputs");
    std::fs::create_dir_all(&folder).unwrap();
    let shows = [
        Show::Rating,
        Show::Mask,
        Show::Code,
        Show::Signature,
        Show::Qr,
        Show::Bars,
    ];
    for (at, show) in shows.into_iter().enumerate() {
        for dark in [false, true] {
            let mut own = app(show);
            own.kit = Kit::neutral(dark);
            own.stars = Some(3);
            own.masked.set(&own.mask, "DE8937");
            let curve = (0..60).map(|i| i as f32 / 60.0);
            let curve = curve.map(|t| [0.1 + 0.7 * t, 0.2 + 0.1 * (t * 25.0).sin() * (1.0 - t)]);
            let drawn = Signature::from_lines(vec![curve.collect(), vec![[0.85, 0.25]]]).unwrap();
            own.signature = SignatureDraft::of(SignatureValue::Drawn(drawn));
            let mut rt = run(own);
            if show == Show::Code {
                press(&mut rt, Key::Tab);
                type_text(&mut rt, "123");
            }
            let pixels = picture(&mut rt);
            let size = (SIZE.0 as u32, SIZE.1 as u32);
            let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels);
            let mode = if dark { "dark" } else { "light" };
            std::fs::write(folder.join(format!("{at}-{mode}.png")), png.unwrap()).unwrap();
        }
    }
}

/// `SPI-001`, `SPI-002`: stars by keyboard and pointer, and taking them back.
#[test]
fn spi001_stars() {
    let mut rt = run(app(Show::Rating));
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(rt.state.stars, Some(1));
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.stars, Some(3));
    assert!(says(&mut rt, "3 of 5 stars"));
    press(&mut rt, Key::End);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.stars, Some(5));
    click(&mut rt, "i/clear");
    assert_eq!(rt.state.stars, None);
    assert!(focused(&rt).contains("i%2Fstars"), "{}", focused(&rt));
    let mut own = app(Show::Rating);
    (own.required, own.stars) = (true, Some(2));
    let rt = run(own);
    assert!(rt.presented("i/clear").is_none(), "a required one stays");
}

/// `SPI-003`: a judgement to read is one picture with a text.
#[test]
fn spi003_a_judgement_to_read() {
    let mut rt = run(app(Show::Rating));
    assert!(says(&mut rt, "4.3 of 5 stars"));
    for value in [f32::NAN, -3.0, 99.0] {
        let _ = RatingValue::new(value).stars(0).build(&rt.state.kit);
    }
}

/// `SPI-004`: a masked text gets its separators, also from the middle, and says what is missing
/// after it was left.
#[test]
fn spi004_a_masked_text() {
    let mut rt = run(app(Show::Mask));
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "de8-93");
    assert_eq!(rt.state.masked.text(), "DE89 3");
    for _ in 0..4 {
        press(&mut rt, Key::Left);
    }
    // The letter goes where the cursor is, and the cursor stays behind it.
    press(&mut rt, Key::Right);
    type_text(&mut rt, "7");
    assert_eq!(rt.state.masked.text(), "DE87 93");
    type_text(&mut rt, "6");
    assert_eq!(rt.state.masked.text(), "DE87 693");
    assert!(!says(&mut rt, "Something is missing here"));
    press(&mut rt, Key::Tab);
    assert!(says(&mut rt, "Something is missing here"));
    press(&mut rt, Key::Tab);
    let mask = rt.state.mask.clone();
    rt.state.masked.set(&mask, "de8937040");
    settle(&mut rt);
    click(&mut rt, "i/input");
    press(&mut rt, Key::End);
    type_text(&mut rt, "0");
    press(&mut rt, Key::Enter);
    let events = &rt.state.mask_events;
    let last = [
        MaskEvent::Changed {
            typed: "DE89370400".into(),
            complete: true,
        },
        MaskEvent::Submitted,
    ];
    assert!(events.ends_with(&last), "{events:?}");
    press(&mut rt, Key::Backspace);
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.masked.text(), "DE89 3704", "no separator stays");
    assert!(!format!("{:?}", rt.state.masked).contains("3704"));
}

/// `SPI-005`: a one-time code is complete with its last digit, and more does not fit.
#[test]
fn spi005_a_one_time_code() {
    let mut rt = run(app(Show::Code));
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "12a34");
    assert_eq!(rt.state.code.code(), "1234");
    assert!(
        rt.state
            .code_events
            .iter()
            .all(|e| *e == CodeEvent::Changed)
    );
    type_text(&mut rt, "56");
    let done = CodeEvent::Completed("123456".into());
    assert_eq!(rt.state.code_events.last(), Some(&done));
    assert!(!format!("{done:?}").contains("123456"));
    let told = rt.state.code_events.len();
    type_text(&mut rt, "7");
    assert_eq!(rt.state.code.code(), "123456");
    assert_eq!(rt.state.code_events.len(), told, "a code is reported once");
    rt.state.code.clear();
    settle(&mut rt);
    type_text(&mut rt, "123456");
    assert_eq!(rt.state.code_events.last(), Some(&done), "a second try");
    rt.state.code.clear();
    settle(&mut rt);
    type_text(&mut rt, "9");
    assert_eq!(
        rt.state.code.code(),
        "9",
        "the focus stays for the next try"
    );
}

/// `SPI-006`: drawing, taking a line back and emptying the pad.
#[test]
fn spi006_signing_by_hand() {
    let mut rt = run(app(Show::Signature));
    assert!(says(&mut rt, "Not signed yet"));
    let [x, y, w, h] = rect(&rt, "i/pad");
    assert!((h / w - 0.4).abs() < 0.02 && w <= 358.0, "{w} {h}");
    for down in [0.2, 0.6] {
        rt.pointer_down(x + 20.0, y + h * down);
        for step in 1..10 {
            rt.pointer_move(x + 20.0 + step as f32 * 10.0, y + h * down);
        }
        assert_eq!(rt.state.signed.len(), usize::from(down > 0.3));
        rt.pointer_up(x + 110.0, y + h * down);
        settle(&mut rt);
    }
    let Some(Some(SignatureValue::Drawn(drawn))) = rt.state.signed.last().cloned() else {
        panic!("{:?}", rt.state.signed);
    };
    assert_eq!(drawn.lines().len(), 2);
    let [first, ..] = drawn.lines()[0].as_slice() else {
        panic!()
    };
    assert!((first[0] - 20.0 / w).abs() < 0.01, "{first:?}");
    assert!(says(&mut rt, "Signed"));
    click(&mut rt, "i/undo");
    let lines = |rt: &Runtime<App>| match rt.state.signature.value() {
        Some(SignatureValue::Drawn(drawn)) => drawn.lines().len(),
        _ => 0,
    };
    assert_eq!(lines(&rt), 1);
    click(&mut rt, "i/clear");
    assert_eq!(rt.state.signature.value(), None);
    click(&mut rt, "i/clear");
    assert_eq!(
        rt.state.signed.len(),
        4,
        "an empty pad has nothing to clear"
    );
}

/// `SPI-007`: who cannot draw signs by name, with the keyboard alone.
#[test]
fn spi007_signing_by_name() {
    let mut rt = run(app(Show::Signature));
    press(&mut rt, Key::Tab);
    assert!(focused(&rt).contains("i%2Fswitch"), "{}", focused(&rt));
    press(&mut rt, Key::Enter);
    assert!(focused(&rt).contains("i%2Fswitch"));
    click(&mut rt, "i/name");
    type_text(&mut rt, " Ada");
    let name = SignatureValue::Typed("Ada".into());
    assert_eq!(rt.state.signed.last(), Some(&Some(name.clone())));
    assert_eq!(SignatureDraft::of(name.clone()).value(), Some(name));
    let drawn = Signature::from_lines(vec![vec![[0.1, 0.1], [0.5, 0.2]]]).unwrap();
    let drawn = SignatureValue::Drawn(drawn);
    assert_eq!(SignatureDraft::of(drawn.clone()).value(), Some(drawn));
}

/// `SPI-008`: without a handler nothing takes input, and the texts can be German.
#[test]
fn spi008_disabled_and_german() {
    for (show, target) in [
        (Show::Rating, "i/stars"),
        (Show::Mask, "i/input"),
        (Show::Code, "i/boxes"),
        (Show::Signature, "i/switch"),
    ] {
        let mut own = app(show);
        own.enabled = false;
        own.kit = Kit::neutral(false).with_ext(InputMessages::german());
        let mut rt = run(own);
        click(&mut rt, target);
        type_text(&mut rt, "1 ");
        assert!(rt.state.stars.is_none() && rt.state.signed.is_empty());
        assert!(rt.state.mask_events.is_empty() && rt.state.code_events.is_empty());
        if show == Show::Signature {
            assert!(says(&mut rt, "Noch nicht unterschrieben"));
        }
    }
}

/// `SPI-040`: what was typed or drawn stays out of debug output.
#[test]
fn spi040_debug_output_holds_no_secret() {
    let mut rt = run(app(Show::Code));
    click(&mut rt, "i/boxes");
    type_text(&mut rt, "471100");
    assert_eq!(rt.state.code.code(), "471100");
    let said = format!("{:?} {:?}", rt.state.code, rt.state.code_events);
    assert!(!said.contains("4711"), "{said}");
    let typed = "DE89".to_owned();
    let said = format!(
        "{:?}",
        MaskEvent::Changed {
            typed,
            complete: false
        }
    );
    assert!(!said.contains("DE89"), "{said}");
    let drawn = Signature::from_lines(vec![vec![[0.125, 0.25], [0.5, 0.375]]]).unwrap();
    let values = [
        SignatureValue::Drawn(drawn),
        SignatureValue::Typed("Ada Alder".into()),
    ];
    for value in values {
        let said = format!("{value:?} {:?}", SignatureDraft::of(value.clone()));
        assert!(!said.contains("0.125") && !said.contains("Alder"), "{said}");
    }
}

/// `SPI-009`: on touch every part is large enough for a finger.
#[test]
fn spi009_sizes_on_touch() {
    for (show, key) in [
        (Show::Rating, "i/stars-item-3"),
        (Show::Mask, "i/input"),
        (Show::Code, "i/boxes"),
        (Show::Signature, "i/switch"),
    ] {
        let mut own = app(show);
        own.kit = Kit::neutral(false).with_touch_controls(true);
        let rt = run(own);
        let keys = rt.elements().into_iter().filter_map(|e| e.key);
        let keys: Vec<_> = keys.collect();
        assert!(keys.iter().any(|k| k == key), "{keys:?}");
        let [x, _, w, h] = rect(&rt, key);
        assert!(w >= 44.0 && h >= 44.0, "{key} {w} {h}");
        assert!(x + w <= SIZE.0, "{key} {x} {w}");
    }
    // The room under the signs belongs to the field, too.
    let mut rt = run(app(Show::Code));
    let [x, y, _, h] = rect(&rt, "i/boxes");
    rt.pointer_down(x + 4.0, y + h - 3.0);
    rt.pointer_up(x + 4.0, y + h - 3.0);
    type_text(&mut rt, "1");
    assert_eq!(rt.state.code.code(), "1");
}

/// `BAR-010`, `BAR-011`: the picture shows each module where it belongs, dark on light also in a
/// dark theme, and the light zone around them.
#[test]
fn bar010_the_picture_shows_the_modules() {
    for dark in [false, true] {
        for (show, module) in [(Show::Qr, 4), (Show::Bars, 2)] {
            let mut own = app(show);
            own.kit = Kit::neutral(dark);
            let mut rt = run(own);
            let pixels = picture(&mut rt);
            let state = &rt.state;
            let code = if show == Show::Qr {
                &state.qr
            } else {
                &state.bars
            };
            let quiet = code.quiet_zone() as i32;
            let bright = |x: i32, y: i32| {
                let at = |v: i32| (16 + (v + quiet) * module + module / 2) as usize;
                pixels[(at(y) * SIZE.0 as usize + at(x)) * 4]
            };
            let rows = if show == Show::Qr { code.height() } else { 33 };
            for y in -quiet..rows as i32 {
                for x in -quiet..code.width() as i32 + quiet {
                    let row = if show == Show::Qr { y } else { y.min(0) };
                    let (column, row) = (usize::try_from(x), usize::try_from(row));
                    let is_dark = matches!((column, row), (Ok(x), Ok(y)) if code.is_dark(x, y));
                    let light = bright(x, y);
                    assert!(
                        if is_dark { light < 40 } else { light > 215 },
                        "{x} {y} {light}"
                    );
                }
            }
        }
    }
    let mut rt = run(app(Show::Bars));
    assert!(says(&mut rt, "Article"));
}
