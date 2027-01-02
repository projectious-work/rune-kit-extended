//! `special-inputs@v1`, the view (`SPI-001` to `SPI-009`, `SPI-021`, `SPI-022`, `SPI-030`,
//! `SPI-031`, `SPI-040`).

use rune_kit_extended::model::form::{Mask, Signature};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::{InputMessages, Locale};
use rune_kit_extended::view::patterns::{
    CodeDraft, CodeEvent, CodeInput, MaskDraft, MaskEvent, MaskedInput, Rating, RatingValue,
    SignatureDraft, SignaturePad, SignatureValue,
};

use crate::common::{
    Picture, bounds, button_like, click_at, click_node, drag, drawn, focus_in, focus_node,
    has_state, hold, light, like, middle, only_replaced, outside, page, paste, presses, replaced,
    says, says_like, space, tab_into, window, words,
};
use crate::special_models::ACCOUNT;
use crate::support::{nodes, press, rect, settle, type_text};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Which {
    Rating,
    Mask,
    Code,
    Signature,
}

const ALL: [Which; 4] = [Which::Rating, Which::Mask, Which::Code, Which::Signature];

struct App {
    which: Which,
    kit: Kit,
    handler: bool,
    disabled: bool,
    required: bool,
    stars: Option<u8>,
    rating: Option<u8>,
    ratings: Vec<Option<u8>>,
    mask: Mask,
    draft: MaskDraft,
    masks: Vec<MaskEvent>,
    signs: usize,
    letters: bool,
    code: CodeDraft,
    codes: Vec<CodeEvent>,
    /// The code that the host takes; any other one is emptied.
    accepts: String,
    signature: SignatureDraft,
    signed: usize,
}

impl App {
    fn new(which: Which) -> Self {
        Self {
            which,
            kit: light(),
            handler: true,
            disabled: false,
            required: false,
            stars: None,
            rating: None,
            ratings: Vec::new(),
            mask: Mask::new(ACCOUNT).expect("a mask"),
            draft: MaskDraft::default(),
            masks: Vec::new(),
            signs: 6,
            letters: false,
            code: CodeDraft::default(),
            codes: Vec::new(),
            accepts: String::new(),
            signature: SignatureDraft::default(),
            signed: 0,
        }
    }

    fn completed(&self) -> Vec<&str> {
        let all = self.codes.iter().filter_map(|event| match event {
            CodeEvent::Completed(code) => Some(code.as_str()),
            _ => None,
        });
        all.collect()
    }

    /// The signs and the completeness that were told last.
    fn masked(&self) -> Option<(&str, bool)> {
        self.masks.iter().rev().find_map(|event| match event {
            MaskEvent::Changed { typed, complete } => Some((typed.as_str(), *complete)),
            _ => None,
        })
    }

    fn lines(&self) -> Vec<Vec<[f32; 2]>> {
        match self.signature.value() {
            Some(SignatureValue::Drawn(signature)) => signature.lines().to_vec(),
            _ => Vec::new(),
        }
    }
}

macro_rules! shared {
    ($app:expr, $input:expr) => {{
        let input = $input
            .disabled($app.disabled)
            .hint("A hint of the host")
            .error(None::<String>);
        if $app.required {
            input.required()
        } else {
            input
        }
    }};
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let body = match app.which {
        Which::Rating => {
            let mut input = shared!(app, Rating::new("in", "Thing", app.rating));
            if let Some(stars) = app.stars {
                input = input.stars(stars);
            }
            if app.handler {
                input = input.on_change(|app: &mut App, stars, _| {
                    app.rating = stars;
                    app.ratings.push(stars);
                });
            }
            input.build(&app.kit)
        }
        Which::Mask => {
            let input = MaskedInput::new("in", "Thing", &app.mask, &app.draft);
            let mut input = shared!(app, input.placeholder("DE"));
            if app.handler {
                input = input.on_event(
                    |app: &mut App| &mut app.draft,
                    |app: &mut App, event, _| app.masks.push(event),
                );
            }
            input.build(&app.kit)
        }
        Which::Code => {
            let mut input = shared!(app, CodeInput::new("in", "Thing", app.signs, &app.code));
            if app.letters {
                input = input.letters();
            }
            if app.handler {
                input = input.on_event(|app: &mut App| &mut app.code, on_code);
            }
            input.build(&app.kit)
        }
        Which::Signature => {
            let mut input = shared!(app, SignaturePad::new("in", "Thing", &app.signature));
            if app.handler {
                input = input.on_change(
                    |app: &mut App| &mut app.signature,
                    |app: &mut App, _| app.signed += 1,
                );
            }
            input.build(&app.kit)
        }
    };
    page(body, Vec::new())
}

fn on_code(app: &mut App, event: CodeEvent, _: &mut rune_kit_extended::rune::Tx) {
    if let CodeEvent::Completed(code) = &event
        && *code != app.accepts
        && !app.accepts.is_empty()
    {
        app.code.clear();
    }
    app.codes.push(event);
}

const SIZE: (f32, f32) = (700.0, 600.0);

fn show(app: App) -> Runtime<App> {
    window(app, view, SIZE)
}

/// `SPI-001`, `SPI-002`, journey 1: four stars by keyboard, then none.
#[test]
fn spi001_journey1_four_stars_by_keyboard() {
    let mut rt = show(App::new(Which::Rating));
    tab_into(&mut rt, "in");
    press(&mut rt, Key::End);
    assert_eq!(rt.state.ratings, [Some(5)], "5 stars by default, told once");
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.ratings[1..], [Some(4)]);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.ratings[2..], [Some(1), Some(2)]);
    let clear = InputMessages::default().rating_clear;
    for _ in 0..6 {
        press(&mut rt, Key::Tab);
        let node = focus_node(&mut rt);
        if node["role"] == "button" && like(&clear, &words(&node["name"])) {
            break;
        }
    }
    space(&mut rt);
    assert_eq!(rt.state.ratings[4..], [None]);
}

/// `SPI-001`: 2 to 10 stars, and a press chooses, too.
#[test]
fn spi001_two_to_ten_stars_and_a_press() {
    for (asked, last) in [(2, Some(2)), (10, Some(10)), (11, None)] {
        let mut app = App::new(Which::Rating);
        app.stars = Some(asked);
        let mut rt = show(app);
        tab_into(&mut rt, "in");
        press(&mut rt, Key::End);
        let given = rt.state.ratings.last().copied().flatten();
        // What happens with a number beyond the limits is open, but no rating lies beyond them.
        assert!(given.is_none_or(|stars| (2..=10).contains(&stars)));
        assert!(last.is_none() || given == last, "{asked}: {given:?}");
    }
    let mut rt = show(App::new(Which::Rating));
    let texts = InputMessages::default();
    let star = star(&mut rt, &texts, 3).expect("the third star");
    click_node(&mut rt, &star);
    assert_eq!(rt.state.ratings, [Some(3)]);
}

/// The control of one star, named with the text for a number of stars.
fn star(rt: &mut Runtime<App>, texts: &InputMessages, at: u8) -> Option<serde_json::Value> {
    nodes(rt).into_iter().find(|n| {
        let name = words(&n["name"]);
        let role = n["role"].as_str().unwrap_or("");
        let kinds = ["radio-button", "button", "toggle-button", "check-box"];
        kinds.contains(&role) && like(&texts.rating_stars, &name) && name.contains(&at.to_string())
    })
}

/// `SPI-002`: a required rating has no button that removes the stars.
#[test]
fn spi002_a_required_rating_is_not_cleared() {
    let clear = InputMessages::default().rating_clear;
    for required in [false, true] {
        let mut app = App::new(Which::Rating);
        app.rating = Some(3);
        app.required = required;
        let mut rt = show(app);
        let all = nodes(&mut rt);
        let there = all
            .iter()
            .any(|n| n["role"] == "button" && like(&clear, &words(&n["name"])));
        assert_eq!(there, !required);
    }
}

struct Average(RatingValue, Kit);

fn average(app: &Average, _: &mut Cx<Average>) -> El {
    page(app.0.clone().build(&app.1), Vec::new())
}

/// `SPI-003`: one picture with the value in one decimal place and the number of opinions.
#[test]
fn spi003_an_average_is_one_picture() {
    let german = || light().with_ext(Locale::german());
    for (value, kit, wanted) in [
        (4.26, light(), "4.3"),
        (4.26, german(), "4,3"),
        (3.0, light(), "3.0"),
        (f32::NAN, light(), "0.0"),
        (f32::INFINITY, light(), "0.0"),
    ] {
        let state = Average(RatingValue::new(value).count(128), kit);
        let mut rt = window(state, average, SIZE);
        let all = nodes(&mut rt);
        let pictures: Vec<_> = all.iter().filter(|n| n["role"] == "image").collect();
        assert_eq!(pictures.len(), 1, "{all:#?}");
        let name = words(&pictures[0]["name"]);
        assert!(name.contains(wanted), "{value}: {name}");
        let shown = drawn(&mut rt).join(" ");
        assert!(shown.contains(wanted) && shown.contains("128"), "{shown}");
    }
}

/// `SPI-003`: the stars are rounded to whole ones: 3.6 and 4.4 look as 4, 3.4 does not.
#[test]
fn spi003_the_stars_are_rounded() {
    let picture = |value: f32| {
        let mut rt = window(Average(RatingValue::new(value), light()), average, SIZE);
        let text = crate::common::text_rect(&mut rt, &format!("{value:.1}"));
        (Picture::of(&mut rt, SIZE), text)
    };
    let (four, text) = picture(4.0);
    // All that stands beside the number: the digits have other shapes.
    let beside = |other: &Picture| {
        let [left, _, width, _] = text;
        let before = four.differs(other, [0.0, 0.0, left - 1.0, SIZE.1]);
        before + four.differs(other, [left + width + 1.0, 0.0, SIZE.0, SIZE.1])
    };
    assert_eq!(beside(&picture(3.6).0), 0);
    assert_eq!(beside(&picture(4.4).0), 0);
    assert!(beside(&picture(3.4).0) > 0);
}

/// `SPI-004`, `SPI-022`, journey 2: an account is pasted without spaces and corrected.
#[test]
fn spi004_journey2_an_account() {
    let mut rt = show(App::new(Which::Mask));
    tab_into(&mut rt, "in");
    paste(&mut rt, "DE89370400440532013000");
    assert_eq!(rt.state.draft.text(), "DE89 3704 0044 0532 0130 00");
    assert_eq!(rt.state.masked(), Some(("89370400440532013000", true)));
    // Behind "DE89 37": seven steps from the start.
    press(&mut rt, Key::Home);
    presses(&mut rt, &Key::Right, 7);
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.draft.text(), "DE89 3040 0440 5320 1300 0");
    type_text(&mut rt, "5");
    assert_eq!(rt.state.draft.text(), "DE89 3504 0044 0532 0130 00");
    assert_eq!(rt.state.masked(), Some(("89350400440532013000", true)));
    let incomplete = InputMessages::default().mask_incomplete;
    press(&mut rt, Key::Tab);
    assert!(!says_like(&mut rt, &incomplete));
}

/// `SPI-004`: an incomplete text is named once the field is left, not before.
#[test]
fn spi004_an_incomplete_text_is_named_after_leaving() {
    let incomplete = InputMessages::default().mask_incomplete;
    let mut rt = show(App::new(Which::Mask));
    tab_into(&mut rt, "in");
    type_text(&mut rt, "8937");
    assert_eq!(rt.state.draft.text(), "DE89 37");
    assert_eq!(rt.state.masked(), Some(("8937", false)));
    assert!(!says_like(&mut rt, &incomplete));
    press(&mut rt, Key::Tab);
    assert!(says_like(&mut rt, &incomplete));
}

/// `SPI-022`: the cursor stays behind the same letter when separators move.
#[test]
fn spi022_the_cursor_stays_behind_its_letter() {
    let mut app = App::new(Which::Mask);
    app.mask = Mask::new("999 999 999").unwrap();
    let mut rt = show(app);
    tab_into(&mut rt, "in");
    paste(&mut rt, "123456");
    press(&mut rt, Key::Home);
    presses(&mut rt, &Key::Right, 2);
    // Behind 12: two more digits, one of them behind the first separator.
    type_text(&mut rt, "88");
    assert_eq!(rt.state.draft.text(), "128 834 56");
    type_text(&mut rt, "7");
    assert_eq!(rt.state.draft.text(), "128 873 456");
}

/// `SPI-021`: fixed digits are not taken twice from a paste, and typed or set ones count.
#[test]
fn spi021_typed_digits_are_not_fixed_ones() {
    let show = || {
        let mut app = App::new(Which::Mask);
        app.mask = Mask::new(r"+\4\9 999 9999").unwrap();
        let mut rt = show(app);
        tab_into(&mut rt, "in");
        rt
    };
    let mut rt = show();
    paste(&mut rt, "+49 170 1234");
    assert_eq!(rt.state.draft.text(), "+49 170 1234");
    let mut rt = show();
    type_text(&mut rt, "4917012");
    assert_eq!(rt.state.draft.text(), "+49 491 7012");
    let mut draft = MaskDraft::default();
    let phone = Mask::new(r"+\4\9 999 9999").unwrap();
    draft.set(&phone, "4917012");
    assert_eq!(draft.text(), "+49 491 7012");
    draft.clear();
    assert_eq!(draft.text(), "");
}

/// `SPI-004`: Enter is reported as the end of the input.
#[test]
fn spi004_enter_is_reported() {
    let mut rt = show(App::new(Which::Mask));
    tab_into(&mut rt, "in");
    type_text(&mut rt, "89");
    press(&mut rt, Key::Enter);
    assert!(matches!(rt.state.masks.last(), Some(MaskEvent::Submitted)));
}

/// `SPI-005`, journey 3: a wrong code is emptied with the focus kept; the second is taken.
#[test]
fn spi005_journey3_two_codes() {
    let mut app = App::new(Which::Code);
    app.accepts = "424242".to_owned();
    let mut rt = show(app);
    let fields = [
        "text-input",
        "password-input",
        "number-input",
        "spin-button",
    ];
    let count = nodes(&mut rt)
        .iter()
        .filter(|n| fields.contains(&n["role"].as_str().unwrap_or("")))
        .count();
    assert_eq!(count, 1, "one field for all signs");
    tab_into(&mut rt, "in");
    type_text(&mut rt, "12x34-5");
    assert_eq!(rt.state.code.code(), "12345", "digits only");
    assert!(rt.state.completed().is_empty());
    type_text(&mut rt, "6");
    assert_eq!(rt.state.completed(), ["123456"]);
    assert_eq!(rt.state.code.code(), "");
    assert!(focus_in(&rt, "in"));
    type_text(&mut rt, "424242");
    assert_eq!(rt.state.completed(), ["123456", "424242"]);
    type_text(&mut rt, "7");
    assert_eq!(rt.state.code.code(), "424242", "more signs do not fit");
    assert_eq!(rt.state.completed().len(), 2, "told once");
}

/// `SPI-005`: 3 to 10 signs, letters only if the host allows them, a paste in one step.
#[test]
fn spi005_three_to_ten_signs() {
    for (asked, signs) in [(3, Some(3)), (10, Some(10)), (2, None), (11, None)] {
        let mut app = App::new(Which::Code);
        app.signs = asked;
        let mut rt = show(app);
        tab_into(&mut rt, "in");
        type_text(&mut rt, "123456789012");
        let completed = rt.state.completed();
        if let Some(signs) = signs {
            assert_eq!(rt.state.code.code(), &"1234567890"[..signs], "{asked}");
            assert_eq!(completed, [&"1234567890"[..signs]]);
        } else {
            // What happens beyond the limits is open, but no code has another length.
            let allowed = |code: &str| (3..=10).contains(&code.len());
            assert!(completed.iter().all(|code| allowed(code)), "{asked}");
            assert!(rt.state.code.code().len() <= 10, "{asked}");
        }
    }
    let mut app = App::new(Which::Code);
    app.signs = 4;
    app.letters = true;
    let mut rt = show(app);
    tab_into(&mut rt, "in");
    paste(&mut rt, "A1 B2");
    assert_eq!(rt.state.completed(), ["A1B2"]);
}

/// `SPI-005`: a box for each sign: as many equal ones side by side as the code has signs.
#[test]
#[allow(clippy::float_cmp)]
fn spi005_a_box_for_each_sign() {
    for signs in [4, 7] {
        let mut app = App::new(Which::Code);
        app.signs = signs;
        let rt = show(app);
        let all = rt.elements().into_iter().filter(|e| !e.exiting);
        let inside: Vec<_> = all
            .filter(|e| format!("/{}/", e.path).contains("/in/"))
            .map(|e| e.rect)
            .collect();
        let row = |[_, top, width, height]: [f32; 4]| {
            let like = inside.iter().filter(|other| {
                (other[1] - top).abs() < 0.5
                    && (other[2] - width).abs() < 0.5
                    && (other[3] - height).abs() < 0.5
            });
            let mut lefts: Vec<f32> = like.map(|other| other[0]).collect();
            lefts.sort_by(f32::total_cmp);
            lefts.dedup();
            let apart = lefts.windows(2).all(|two| two[1] - two[0] >= width - 1.5);
            width > 10.0 && apart && lefts.len() == signs
        };
        assert!(inside.iter().any(|one| row(*one)), "{signs}: {inside:?}");
    }
}

/// A place in the middle of the pad: it takes the most of the height of the input.
fn on_pad(rt: &Runtime<App>, x: f32, y: f32) -> (f32, f32) {
    let (cx, cy) = middle(rect(rt, "in"));
    (cx + x, cy + y)
}

/// `SPI-006`, `SPI-030`, journey 4: two lines, one taken back, then the pad emptied.
#[test]
fn spi006_journey4_lines_are_drawn() {
    let texts = InputMessages::default();
    let mut rt = show(App::new(Which::Signature));
    let before = Picture::of(&mut rt, SIZE);
    let (from, to) = (on_pad(&rt, -60.0, -15.0), on_pad(&rt, 40.0, 15.0));
    hold(&mut rt, from, to);
    let during = Picture::of(&mut rt, SIZE);
    // The stroke crosses this square in its middle, far from the pointer.
    let (x, y) = on_pad(&rt, -20.0, -5.0);
    let square = [x - 10.0, y - 10.0, 20.0, 20.0];
    assert!(
        before.differs(&during, square) > 10,
        "the line is shown at once"
    );
    assert_eq!(rt.state.signed, 0, "told when it ends");
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(rt.state.signed, 1);
    let lines = rt.state.lines();
    assert_eq!(lines.len(), 1);
    // A straight line of ten steps needs its two ends; one more may be left at each end.
    assert!((2..=4).contains(&lines[0].len()), "{lines:?}");
    let (first, last) = (lines[0][0], lines[0][lines[0].len() - 1]);
    let (wide, high) = (last[0] - first[0], last[1] - first[1]);
    assert!(wide > 0.0 && last[0] <= 1.0);
    // 100 points to the right and 30 down are shares of the same width.
    assert!((high / wide - 0.3).abs() < 0.06, "{lines:?}");
    let (from, to) = (on_pad(&rt, -60.0, 15.0), on_pad(&rt, 40.0, -15.0));
    drag(&mut rt, from, to);
    assert_eq!(rt.state.lines().len(), 2);
    let undo = button_like(&mut rt, &texts.signature_undo, "");
    click_node(&mut rt, &undo);
    assert_eq!(rt.state.lines(), lines, "the last line is taken back");
    let clear = button_like(&mut rt, &texts.signature_clear, "");
    click_node(&mut rt, &clear);
    assert!(rt.state.lines().is_empty());
}

/// `SPI-007`, journey 4: the name by keyboard alone.
#[test]
fn spi007_journey4_a_name_by_keyboard() {
    let texts = InputMessages::default();
    let mut rt = show(App::new(Which::Signature));
    for _ in 0..10 {
        press(&mut rt, Key::Tab);
        let node = focus_node(&mut rt);
        if node["role"] == "button" && like(&texts.signature_type, &words(&node["name"])) {
            break;
        }
    }
    press(&mut rt, Key::Enter);
    for _ in 0..10 {
        if focus_node(&mut rt)["role"] == "text-input" {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    type_text(&mut rt, "Ada");
    let typed = |app: &App| match app.signature.value() {
        Some(SignatureValue::Typed(name)) => name,
        _ => String::new(),
    };
    assert_eq!(typed(&rt.state), "Ada");
    assert!(rt.state.signed > 0);
    let draw = button_like(&mut rt, &texts.signature_draw, "");
    click_node(&mut rt, &draw);
    let all = nodes(&mut rt);
    assert!(
        !all.iter().any(|n| n["role"] == "text-input"),
        "the pad again"
    );
}

/// `SPI-031`: a pad with 200 lines takes no more.
#[test]
fn spi031_a_full_pad_takes_no_more() {
    let line = vec![[0.1, 0.1], [0.2, 0.1]];
    let full = Signature::from_lines(vec![line; 200]).unwrap();
    let mut app = App::new(Which::Signature);
    app.signature = SignatureDraft::of(SignatureValue::Drawn(full));
    let mut rt = show(app);
    let (from, to) = (on_pad(&rt, -60.0, 0.0), on_pad(&rt, 40.0, 10.0));
    drag(&mut rt, from, to);
    assert!(rt.state.lines().len() <= 200);
}

/// `SPI-031`: a pad with 10,000 points, or nearly so many, never gets more of them.
#[test]
fn spi031_a_pad_has_a_limit_of_points() {
    for points in [200, 199] {
        // 50 lines; a zigzag, in which no point can be left out.
        let line: Vec<_> = (0_u16..points)
            .map(|at| [f32::from(at) / 400.0, 0.1 + f32::from(at % 2) / 10.0])
            .collect();
        let full = Signature::from_lines(vec![line; 50]).unwrap();
        let mut app = App::new(Which::Signature);
        app.signature = SignatureDraft::of(SignatureValue::Drawn(full));
        let mut rt = show(app);
        for turn in 0_u8..12 {
            let x = f32::from(turn) * 4.0;
            let (from, to) = (on_pad(&rt, x - 60.0, -20.0), on_pad(&rt, x, 20.0));
            drag(&mut rt, from, to);
        }
        let count: usize = rt.state.lines().iter().map(Vec::len).sum();
        assert!(count <= 10_000, "{count}");
        assert!(
            count >= 50 * usize::from(points),
            "nothing is lost: {count}"
        );
    }
}

/// `SPI-008`: without a handler, or disabled by the host, nothing is taken.
#[test]
fn spi008_disabled_inputs_take_nothing() {
    for which in ALL {
        for handler in [false, true] {
            let mut app = App::new(which);
            (app.handler, app.disabled) = (handler, handler);
            app.rating = Some(2);
            let mut rt = show(app);
            let all = nodes(&mut rt);
            assert!(
                all.iter().any(|n| has_state(n, "disabled")),
                "{which:?}: {all:#?}"
            );
            let at = middle(rect(&rt, "in"));
            drag(&mut rt, at, (at.0 + 30.0, at.1 + 10.0));
            click_at(&mut rt, at);
            press(&mut rt, Key::Tab);
            assert!(!focus_in(&rt, "in"), "{which:?}");
            type_text(&mut rt, "12");
            paste(&mut rt, "123456");
            press(&mut rt, Key::Right);
            let app = &rt.state;
            let told = app.ratings.len() + app.masks.len() + app.codes.len() + app.signed;
            assert_eq!(told, 0, "{which:?}");
            assert_eq!((app.draft.text(), app.code.code()), ("", ""));
            assert!(app.signature.value().is_none());
        }
    }
}

/// `SPI-008`: the texts come from `InputMessages`, the label and the hint from the host.
#[test]
fn spi008_texts_come_from_the_input_messages() {
    let mut texts = InputMessages::default();
    let before = replaced!(
        texts,
        mask_incomplete,
        rating_clear,
        rating_stars,
        signature_clear,
        signature_draw,
        signature_empty,
        signature_hint,
        signature_name,
        signature_there,
        signature_type,
        signature_undo
    );
    for which in [Which::Rating, Which::Mask, Which::Signature] {
        let mut app = App::new(which);
        app.kit = light().with_ext(texts.clone());
        app.rating = Some(2);
        let mut rt = show(app);
        assert!(says(&mut rt, "Thing") && says(&mut rt, "A hint of the host"));
        tab_into(&mut rt, "in");
        if which == Which::Mask {
            type_text(&mut rt, "1");
            press(&mut rt, Key::Tab);
        }
        only_replaced(&mut rt, &before);
    }
}

fn phone(app: &App, cx: &mut Cx<App>) -> El {
    col().w(390.0).child(view(app, cx))
}

/// `SPI-009`: on touch each part is 44 points wide and high, and at 390 points all is inside.
#[test]
fn spi009_parts_are_large_on_touch() {
    for which in ALL {
        let mut app = App::new(which);
        app.kit = light().with_touch_controls(true);
        app.rating = Some(2);
        app.signature = SignatureDraft::of(SignatureValue::Drawn(
            Signature::from_lines(vec![vec![[0.1, 0.1], [0.2, 0.1]]]).unwrap(),
        ));
        let mut rt = window(app, phone, (390.0, 800.0));
        rt.set_touch_controls(true);
        settle(&mut rt);
        assert_eq!(outside(&rt, 390.0), Vec::<String>::new(), "{which:?}");
        for node in nodes(&mut rt) {
            let parts = ["button", "radio-button", "text-input", "toggle-button"];
            if parts.contains(&node["role"].as_str().unwrap_or("")) {
                let [_, _, width, height] = bounds(&node);
                assert!(width >= 43.9 && height >= 43.9, "{which:?}: {node}");
            }
        }
    }
}

/// `SPI-040`: debug output of the drafts names nothing that was typed or drawn.
#[test]
fn spi040_debug_output_is_silent() {
    let mut app = App::new(Which::Code);
    app.signs = 6;
    let mut rt = show(app);
    tab_into(&mut rt, "in");
    type_text(&mut rt, "48151");
    assert_eq!(rt.state.code.code(), "48151");
    assert!(!format!("{:?}", rt.state.code).contains("48151"));
    let mut draft = MaskDraft::default();
    draft.set(&Mask::new("99999").unwrap(), "48151");
    assert!(!format!("{draft:?}").contains("48151"));
    let name = SignatureValue::Typed("Ada".to_owned());
    assert!(!format!("{name:?}").contains("Ada"));
    assert!(!format!("{:?}", SignatureDraft::of(name)).contains("Ada"));
    assert!(!format!("{:?}", CodeEvent::Completed("48151".to_owned())).contains("48151"));
}
