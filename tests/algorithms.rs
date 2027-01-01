//! Algorithms (`algorithms@v1`) without a window. It also writes pictures to
//! `target/gallery/algorithms/`.
#![cfg(feature = "algorithms")]
// Helpers of a test are test code too. A test may write its pictures and measure time.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]

use std::time::{Duration, Instant};

use rune_kit_extended::model::algorithm::{Algorithm, MOST_BYTES, Step, StepKind};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::algorithm::AlgorithmView;
use rune_kit_extended::view::messages::{AlgorithmMessages, german};

#[path = "support/window.rs"]
mod window;
use window::{nodes, save, settle};

const SEARCH: &str = r"\caption{Binary search}
\Require a sorted list $A$ of $n$ numbers and a number $x$
\Ensure the place of $x$ in $A$, or $0$
\Function{Search}{$A, x$}
  \State $l \gets 1$, $r \gets n$
  \While{$l \le r$}
    \State $m \gets \left\lfloor \frac{l + r}{2} \right\rfloor$ \Comment{the middle}
    \If{$A[m] = x$}
      \State \Return $m$
    \ElsIf{$A[m] < x$}
      \State $l \gets m + 1$ \Comment{go on in the right half}
    \Else
      \State $r \gets m - 1$ \Comment{go on in the left half, which holds every number that is smaller than the middle}
    \EndIf
  \EndWhile
  \State \Return $0$
\EndFunction";

struct App {
    algorithm: Algorithm,
    dark: bool,
    german: bool,
    ends: bool,
}

fn page(app: &App, _: &mut Cx<App>) -> El {
    let mut kit = Kit::neutral(app.dark);
    if app.german {
        kit = german(kit);
    }
    let view = AlgorithmView::new(&app.algorithm)
        .ends(app.ends)
        .current(Some(5));
    col()
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(20.0)
        .child(view.build("a", &kit))
}

fn open(app: App, size: (f32, f32)) -> Runtime<App> {
    let mut rt = Runtime::new(app, page, size, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn app(text: &str) -> App {
    App {
        algorithm: Algorithm::parse(text).unwrap(),
        dark: false,
        german: false,
        ends: true,
    }
}

fn labels(rt: &mut Runtime<App>) -> Vec<String> {
    let all = nodes(rt).into_iter();
    all.filter_map(|n| n["name"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn alg040_a_voice_reads_number_level_and_line() {
    let said = labels(&mut open(app(SEARCH), (900.0, 700.0)));
    for expected in [
        "Binary search",
        "Input: a sorted list A of n numbers and a number x",
        "Line 4, level 2, current line, m from",
        "Line 5, level 2, if A",
        "Line 14, end function",
    ] {
        assert!(
            said.iter().any(|l| l.starts_with(expected)),
            "{expected}: {said:#?}"
        );
    }
}

#[test]
fn alg041_the_words_follow_the_language_of_the_kit() {
    let mut german = app(SEARCH);
    german.german = true;
    german.ends = false;
    let said = labels(&mut open(german, (900.0, 700.0)));
    assert!(
        said.iter()
            .any(|l| l.starts_with("Zeile 1, Funktion Search(")),
        "{said:#?}"
    );
    assert!(!said.iter().any(|l| l.contains("Ende falls")), "{said:#?}");
    let error = Algorithm::parse("\\State a\n\\EndIf").unwrap_err();
    let words = AlgorithmMessages::german();
    let told = "Zeile 2: „Ende falls“ gehört zu keinem offenen Block.";
    assert_eq!(words.fault(&error), told);
}

#[test]
fn alg013_hostile_texts_do_not_hold_the_window() {
    let many = |piece: &str| piece.repeat(MOST_BYTES / piece.len() - 1);
    let marks = many("a\u{301}\u{302}\u{303}");
    let formulas = many(r"$\frac{a}{b}$");
    let lines = r"\If{$a$}\State $x_{1}^{2}$\Comment{b}\EndIf ".repeat(160);
    let wide = "\\State ".to_owned() + &"W".repeat(MOST_BYTES - 10);
    let codes = many("\u{202e}\u{200b}");
    for text in [&marks, &formulas, &lines, &wide, &codes] {
        let start = Instant::now();
        let _rt = open(app(text), (900.0, 700.0));
        let took = start.elapsed();
        assert!(took < Duration::from_secs(4), "{took:?}: {:.20}", text);
    }
}

#[test]
fn alg021_a_formula_that_cannot_be_read_stays_as_it_is_written() {
    let steps = [Step::new(StepKind::State, r"set $\nonsense{x}$ now")];
    let mut app = app(SEARCH);
    app.algorithm = Algorithm::new("", &steps).unwrap();
    let said = labels(&mut open(app, (900.0, 300.0)));
    let expected = r"Line 1, set $\nonsense{x}$ now";
    assert!(said.iter().any(|l| l == expected), "{said:#?}");
}

#[cfg(feature = "export")]
#[test]
fn alg022_an_algorithm_goes_into_a_table_with_all_its_lines() {
    use rune_kit_extended::model::export::SheetCell;
    use rune_kit_extended::model::time::Zone;
    use rune_kit_extended::view::export::Exportable;

    let algorithm = Algorithm::parse(SEARCH).unwrap();
    let kit = Kit::neutral(false);
    assert_eq!(algorithm.export_name(&kit), "Binary search");
    let sheet = algorithm.export_sheet(&Zone::utc(), &kit).unwrap();
    assert_eq!(sheet.rows.len(), 16);
    let text = |words: &str| SheetCell::Text(words.into());
    assert_eq!(sheet.rows[0][0], SheetCell::Empty);
    let statement = text(r"if $A[m] = x$ then");
    let line = [SheetCell::Integer(5), SheetCell::Integer(2), statement];
    assert_eq!(sheet.rows[6][..3], line);
    assert_eq!(sheet.rows[9][3], text("go on in the right half"));
}

#[test]
fn alg020_pictures() {
    for (name, size, dark, german) in [
        ("light", (760.0, 560.0), false, false),
        ("dark-german", (760.0, 560.0), true, true),
        ("narrow", (360.0, 760.0), false, false),
    ] {
        let mut app = app(SEARCH);
        (app.dark, app.german) = (dark, german);
        save(&mut open(app, size), size, "algorithms", name);
    }
}

/// The lines are copied as they are written, without their numbers and with the depth of each.
#[test]
fn txc003_the_lines_are_copied_with_their_formulas_as_source() {
    let app = App {
        algorithm: Algorithm::parse(SEARCH).unwrap(),
        dark: false,
        german: false,
        ends: true,
    };
    let mut rt = open(app, (900.0, 900.0));
    let all = rt.elements();
    let line = all.iter().find(|e| {
        let words = e.text.as_deref().unwrap_or_default();
        words.contains("$m$")
    });
    let [x, y, _, h] = line.unwrap().rect;
    rt.pointer_down(x + 5.0, y + h / 2.0);
    rt.pointer_up(x + 5.0, y + h / 2.0);
    let mut keys = |letter| {
        let mut keys = KeyEvent::from(Key::Command(letter));
        keys.mods.cmd = true;
        rt.key(keys);
        settle(&mut rt);
    };
    keys('a');
    keys('c');
    let copy = rt.take_copy_request().unwrap();
    let copied = copy.content().text();
    assert!(
        copied.starts_with("Input: a sorted list $A$ of $n$ numbers and a number $x$\n"),
        "{copied}"
    );
    assert!(copied.contains("\n            return $m$\n"), "{copied}");
    assert!(
        copied.contains(r"$m \gets \left\lfloor \frac{l + r}{2} \right\rfloor$"),
        "{copied}"
    );
}

/// A comment that has no room beside its line is copied below it, as far in.
#[test]
fn txc003_a_comment_below_its_line_is_copied_as_far_in() {
    let copy = |width: f32| {
        let mut rt = open(app(SEARCH), (width, 1200.0));
        let all = rt.elements();
        let line = all.iter().find(|e| {
            let words = e.text.as_deref().unwrap_or_default();
            words.contains("$m$")
        });
        let [x, y, _, h] = line.unwrap().rect;
        rt.pointer_down(x + 5.0, y + h / 2.0);
        rt.pointer_up(x + 5.0, y + h / 2.0);
        for letter in ['a', 'c'] {
            let mut keys = KeyEvent::from(Key::Command(letter));
            keys.mods.cmd = true;
            rt.key(keys);
            settle(&mut rt);
        }
        let copy = rt.take_copy_request().unwrap();
        copy.content().text().to_owned()
    };
    let wide = copy(1400.0);
    assert!(wide.contains("$\t        \u{25b7} the middle\n"), "{wide}");
    let narrow = copy(380.0);
    let below = "$r \\gets m - 1$\n            \u{25b7} go on in the left half";
    assert!(narrow.contains(below), "{narrow}");
}

/// A line that is too much work is drawn shorter, and copied whole.
#[test]
fn txc005_a_line_that_is_drawn_shorter_is_copied_whole() {
    let marks = format!("a{} end", "\u{300}\u{316}".repeat(4_000));
    let app = App {
        algorithm: Algorithm::parse(&format!("\\State {marks}")).unwrap(),
        dark: false,
        german: false,
        ends: true,
    };
    let mut rt = open(app, (900.0, 900.0));
    let all = rt.elements();
    let line = all.iter().find(|e| e.text.as_deref() == Some(&marks));
    let [x, y, _, h] = line.unwrap().rect;
    assert!(h < 100.0, "{h}");
    for _ in 0..3 {
        rt.pointer_down(x + 5.0, y + h / 2.0);
        rt.pointer_up(x + 5.0, y + h / 2.0);
    }
    settle(&mut rt);
    let selected: Vec<_> = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.selected)
        .collect();
    assert_eq!(selected, [marks]);
}
