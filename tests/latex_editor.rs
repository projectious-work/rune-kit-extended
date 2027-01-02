//! The editor for LaTeX: problems at their lines, the way between a page and its source, a quick look.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(feature = "latex")]

#[path = "support/editor_window.rs"]
mod window;

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::latex::{LatexNote, LatexNoteKind, PageSync, read_latex_log};
use rune_kit_extended::model::viewers::{PageDocument, PageSize};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Pixels, Runtime, Tx, col, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::latex::{LatexEditor, LatexEvent, LatexState};
use rune_kit_extended::view::viewers::{PageContent, PageView, PageViewEvent, PageViewState};
use window::{COMMAND, chord, click, nodes, press, save, settle, write};

const SIZE: (f32, f32) = (1240.0, 820.0);

struct Host {
    kit: Kit,
    letter: LatexState,
    pages: PageViewState,
    sync: PageSync,
    events: Vec<LatexEvent>,
}

/// A text of 120 lines, in which a command is not known at line 90, and a formula is at line 6.
fn source() -> String {
    let mut lines = vec![String::new(); 120];
    lines[0] = "\\documentclass{article}".into();
    lines[1] = "\\begin{document}".into();
    lines[3] = "\\section{Offer} % the first part".into();
    lines[5] = "The sum is $\\frac{a}{b} + \\sqrt{x}$ today.".into();
    for (at, line) in lines.iter_mut().enumerate().skip(8).step_by(3) {
        *line = format!(
            "Words of line {} that are set as a paragraph of their own.",
            at + 1
        );
    }
    lines[89] = "Here is \\helo a command.".into();
    lines[119] = "\\end{document}".into();
    lines.join("\n")
}

const LOG: &str = "(./offer.tex (./parts/end.tex\n! Missing $ inserted.\nl.7 a_\n       b\n)\nLaTeX Warning: Reference `x' on page 1 undefined on input line 9.\n\n! Undefined control sequence.\nl.90 Here is \\helo\n                  a command.\n)";

/// Line `n` of the source is a box at `n` times 6 points from the top of the page.
fn sync() -> PageSync {
    let mut text = String::from(
        "SyncTeX Version:1\nInput:1:./offer.tex\nOutput:pdf\nMagnification:1000\nUnit:1\nX Offset:0\nY Offset:0\nContent:\n!1\n{1\n",
    );
    let point = 65_781.76_f64;
    for line in 1..=120 {
        let y = (f64::from(line) * 6.0 * point) as i64;
        let (x, wide, high) = (
            (72.0 * point) as i64,
            (300.0 * point) as i64,
            (5.0 * point) as i64,
        );
        text.push_str(&format!("(1,{line}:{x},{y}:{wide},{high},0\n)\n"));
    }
    text.push_str("}1\nPostamble:\nCount:1\n");
    PageSync::parse(&text).unwrap()
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let editor = LatexEditor::new("tex", |s: &mut Host| &mut s.letter)
        .on_event(|s, event, _| {
            if let LatexEvent::ShowOnPage { line } = &event
                && let Some(place) = s.sync.place(s.letter.file(), *line, &[[595.0, 842.0]])
            {
                s.pages.show_place(place.page, place.areas);
            }
            s.events.push(event);
        })
        .build_in(&s.letter, &s.kit, &mut layer);
    let pages = PageView::new("pdf", "Offer.pdf", |s: &Host| &s.pages, |s| &mut s.pages)
        .on_event(|s, event, _| {
            if let PageViewEvent::PagesNeeded { request, pages, .. } = event {
                for page in pages {
                    let picture = Pixels::from_rgba(2, 2, vec![255; 16]);
                    let content = PageContent::new(picture, "The offer");
                    let _ = s
                        .pages
                        .set_page(request, page, Loadable::Ready(content))
                        .unwrap();
                }
            }
        })
        .on_place(|s, page, at, _| {
            if let Some(found) = s.sync.source(page, at, [595.0, 842.0]) {
                s.letter.go_to(found.line);
            }
        })
        .build_in(s, &s.kit, &mut layer);
    col()
        .size(SIZE.0, SIZE.1)
        .fill(s.kit.c.page)
        .child(
            row()
                .grow(1.0)
                .min_h(0.0)
                .self_stretch()
                .gap(16.0)
                .padding(16.0)
                .child(col().w(700.0).self_stretch().min_h(0.0).child(editor))
                .child(pages),
        )
        .children(layer)
}

fn host(dark: bool) -> Runtime<Host> {
    let document = PageDocument::new(vec![PageSize::new(595.0, 842.0)]).unwrap();
    let host = Host {
        kit: Kit::neutral(dark),
        letter: LatexState::new("offer.tex", source()),
        pages: PageViewState::new(document),
        sync: sync(),
        events: Vec::new(),
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

fn rect(rt: &mut Runtime<Host>, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("no {key}")).rect
}

fn built(rt: &mut Runtime<Host>) {
    click(rt, "tex/build");
    assert_eq!(rt.state.events.last(), Some(&LatexEvent::Build));
    assert!(rt.state.letter.is_building());
    rt.state.letter.set_notes(read_latex_log(LOG));
    settle(rt);
}

fn names(rt: &mut Runtime<Host>) -> Vec<String> {
    let nodes = nodes(rt);
    let names = nodes.iter().filter_map(|node| node["name"].as_str());
    names.map(str::to_owned).collect()
}

fn shows(rt: &mut Runtime<Host>, words: &str) -> bool {
    names(rt).iter().any(|name| name.contains(words))
}

/// `LTX-030`, `LTX-031`: the problems of a build are in a list and at their lines, a press leads to
/// them, and they move with what is written.
#[test]
fn ltx030_problems_lead_to_their_lines() {
    let mut rt = host(false);
    assert!(!shows(&mut rt, "Undefined control"));
    built(&mut rt);
    save(
        &mut rt,
        "latex",
        "problems.png",
        (2.0 * SIZE.0, 2.0 * SIZE.1),
    );
    assert!(shows(&mut rt, "Errors: 2, warnings: 1"));
    // Errors come in the order of the log; that of the open file is the last one.
    let notes = rt.state.letter.notes().to_vec();
    let at = notes.iter().position(|note| note.line == Some(90)).unwrap();
    click(&mut rt, &format!("tex/problem/{at}"));
    assert_eq!(rt.state.letter.line(), 90);
    save(&mut rt, "latex", "line.png", (2.0 * SIZE.0, 2.0 * SIZE.1));
    // The field has the focus, and a line that is written above moves the problem.
    write(&mut rt, "New");
    assert!(rt.state.letter.text().contains("NewHere is"));
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.letter.notes()[at].line, Some(91));
    assert!(rt.state.letter.is_old());
    assert!(shows(&mut rt, "The pages show an earlier text."));
    // A problem of another file is for the host.
    let other = notes.iter().position(|note| note.line == Some(7)).unwrap();
    click(&mut rt, &format!("tex/problem/{other}"));
    let Some(LatexEvent::OpenFile { file, line }) = rt.state.events.last() else {
        panic!("{:?}", rt.state.events.last());
    };
    assert!(file.ends_with("parts/end.tex"));
    assert_eq!(*line, Some(7));
}

/// `LTX-032`: a line leads to its place on the page, and a place on the page to its line.
#[test]
fn ltx032_a_line_and_its_place_lead_to_each_other() {
    let mut rt = host(false);
    built(&mut rt);
    rt.state.letter.go_to(6);
    settle(&mut rt);
    let mods = Mods {
        shift: true,
        ..COMMAND
    };
    chord(&mut rt, Key::Enter, mods);
    assert_eq!(
        rt.state.events.last(),
        Some(&LatexEvent::ShowOnPage { line: 6 })
    );
    save(&mut rt, "latex", "page.png", (2.0 * SIZE.0, 2.0 * SIZE.1));
    let [x, y, w, h] = rect(&mut rt, "pdf/paper/0");
    // Two presses on the box of line 30.
    let (px, py) = (x + w * 0.3, y + h * (30.0 * 6.0 - 2.5) / 842.0);
    for _ in 0..2 {
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(0.05);
    }
    settle(&mut rt);
    assert_eq!(rt.state.letter.line(), 30);
    save(&mut rt, "latex", "back.png", (2.0 * SIZE.0, 2.0 * SIZE.1));
    // With a key on the pages: the place in the upper part of the window.
    rt.update(|_: &mut Host, tx: &mut Tx| tx.focus("pdf/pages", true));
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    let line = rt.state.letter.line();
    assert!((30..70).contains(&line), "{line}");
    chord(&mut rt, Key::Enter, COMMAND);
    assert!(rt.state.letter.is_building());
}

/// `LTX-033`, `LTX-020`, `LTX-022`: the formula at the caret shows at once, what stays open is said
/// while it is written, and the list at the caret works with the keys.
#[test]
fn ltx033_a_quick_look_and_help_while_writing() {
    let mut rt = host(true);
    assert!(!shows(&mut rt, "fraction"));
    rt.state.letter.go_to(6);
    settle(&mut rt);
    for _ in 0..13 {
        press(&mut rt, Key::Right);
    }
    assert!(shows(&mut rt, "fraction a over b"), "{:?}", names(&mut rt));
    save(
        &mut rt,
        "latex",
        "formula.png",
        (2.0 * SIZE.0, 2.0 * SIZE.1),
    );
    rt.state.letter.go_to(8);
    settle(&mut rt);
    assert!(shows(&mut rt, "No open brackets"));
    // A sign beside a line takes no focus from the text.
    let note = LatexNote::new(LatexNoteKind::Warning, Some(9), "Something.");
    rt.state.letter.set_notes(vec![note]);
    settle(&mut rt);
    for letter in ["\\", "b", "e", "g", "i", "n", "{", "i", "t"] {
        write(&mut rt, letter);
    }
    save(&mut rt, "latex", "list.png", (2.0 * SIZE.0, 2.0 * SIZE.1));
    assert!(shows(&mut rt, "itemize"));
    press(&mut rt, Key::Tab);
    let text = rt.state.letter.text();
    assert!(
        text.contains("\\begin{itemize}\n  \\item \n\\end{itemize}"),
        "{text}"
    );
    write(&mut rt, "\\textbf{");
    assert!(shows(&mut rt, "Nothing closes this bracket"));
    save(&mut rt, "latex", "open.png", (2.0 * SIZE.0, 2.0 * SIZE.1));
}

/// `LTX-033`: a drawing at the caret shows with the styles from before the document, and the editor
/// says what it leaves out and why it cannot show one.
#[cfg(feature = "drawings")]
#[test]
fn ltx033_a_drawing_shows_at_the_caret() {
    let text = |inner: &str| {
        format!(
            "\\documentclass[11pt]{{article}}\n\\newsavebox\\logo\n\
             \\savebox\\logo{{\\begin{{tikzpicture}}\\node {{LOGO}};\\end{{tikzpicture}}}}\n\\usepackage[T1]{{fontenc}}\n\\usepackage{{tikz}}\n\
             \\tikzset{{box/.style={{draw, fill=blue!20}}}}\n\\title{{An offer}}\n\
             \\begin{{document}}\n\\tikzset{{thick box/.style={{box, thick}}}}\n\\begin{{tikzpicture}}\n{inner}\n\\end{{tikzpicture}}\n\\end{{document}}"
        )
    };
    let mut rt = host(false);
    let mut show = |inner: &str, file: &str| {
        rt.state.letter = LatexState::new("offer.tex", text(inner));
        rt.state.letter.go_to(11);
        settle(&mut rt);
        settle(&mut rt);
        save(&mut rt, "latex", file, (2.0 * SIZE.0, 2.0 * SIZE.1));
        names(&mut rt).join("\n")
    };
    let good =
        "\\node[box] (a) {Start};\n\\node[thick box] (b) at (4,0) {End};\n\\draw[->] (a) -- (b);";
    let said = show(good, "drawing.png");
    assert!(said.contains("Nodes: 2, lines: 1"), "{said}");
    assert!(
        !said.contains("Not all of it") && !said.contains("No quick look"),
        "{said}"
    );
    let said = show(
        "\\node[box] (a) {Start};\n\\draw[->] (a) -- (b",
        "drawing-fault.png",
    );
    assert!(said.contains("No quick look at this drawing: "), "{said}");
    // A high picture leaves the line below it in view.
    let odd = "\\node[box] (a) {Start};\n\\node[box, wobble=3] (b) at (0,-9) {End};\n\\wiggle{3};\n\\draw[->] (a) -- (b);";
    let said = show(odd, "drawing-part.png");
    assert!(said.contains("Not all of it shows here: "), "{said}");
    assert!(
        said.contains("wobble") && said.contains("And 1 more"),
        "{said}"
    );
}

/// `LTX-033`: two drawings with the same code have each the styles that count where it stands.
#[cfg(feature = "drawings")]
#[test]
fn ltx033_the_same_drawing_twice_has_the_styles_of_its_place() {
    let drawing = "\\tikz{\\node[box] {A};}";
    // Before the first one the style is not known.
    let text = ["One", drawing, "\\tikzset{box/.style={draw}}", drawing].join("\n");
    let mut rt = host(false);
    rt.state.letter = LatexState::new("offer.tex", text);
    for (line, all) in [(2, false), (4, true), (2, false)] {
        rt.state.letter.go_to(line);
        settle(&mut rt);
        assert_eq!(shows(&mut rt, "Not all of it shows here"), !all, "{line}");
    }
}

/// Each sign of a book of five thousand lines shows at once.
#[test]
fn a_long_text_is_typed_quickly() {
    let mut rt = host(false);
    let long: String = (0..5_000)
        .map(|n| format!("Line {n} with $a_{{{n}}}$ and \\emph{{words}}.\n"))
        .collect();
    rt.update(move |s: &mut Host, _: &mut Tx| {
        s.letter.open("book.tex", &long);
        s.letter.go_to(2_500);
    });
    settle(&mut rt);
    let begun = std::time::Instant::now();
    for _ in 0..10 {
        rt.key(KeyEvent::from(Key::Text("a".into())));
        rt.frame(1.0 / 60.0);
    }
    let each = begun.elapsed().as_secs_f32() / 10.0;
    println!("a sign takes {each:.3} s");
    assert!(rt.state.letter.text().contains("aaaaaaaaaa"));
    // Without optimization everything takes about ten times as long.
    let most = if cfg!(debug_assertions) { 1.5 } else { 0.15 };
    assert!(each < most, "{each:.3} s");
}

/// `LTX-020`: dense texts are read at once, also where nothing that opens is closed.
#[test]
fn ltx020_dense_texts_are_read_at_once() {
    use rune_kit_extended::model::latex::{check_latex, latex_piece, suggest_latex};

    const LONG: usize = 200_000;
    let dense = [
        "{\n",
        "$\n{",
        "\\def{",
        "\\def",
        "\\newcommand{\\a}[",
        "\\verb",
        "\\tikz a",
        "\\tikz[",
        "\\begin{tikzpicture}",
        "\\begin{a}",
        "\\label{",
    ];
    let texts = dense.iter().map(|part| part.repeat(LONG / part.len()));
    let turned = [
        ("\\begin{tikzpicture}", "\\end{tikzpicture}"),
        ("\\begin{a}", "\\end{b}"),
    ];
    let twice = turned.map(|(a, b)| a.repeat(LONG / 2 / a.len()) + &b.repeat(LONG / 2 / b.len()));
    let labels = format!("$${}$$", "\\label{a}".repeat(LONG / 9));
    let say = |words: &str| words.to_owned();
    for text in texts.chain(twice).chain([labels]) {
        let begun = std::time::Instant::now();
        let _ = (check_latex(&text), latex_piece(&text, text.len() / 2));
        let asks = format!("{text}\\ref{{");
        let _ = suggest_latex(&asks, asks.len(), &say);
        let took = begun.elapsed();
        assert!(took.as_secs() < 5, "{}: {took:?}", &text[..12]);
    }
}

/// `EDB-013`: the list stands at its word beside the numbers of the lines too, also for letters that
/// come without a key, as in a browser and on a phone.
#[test]
fn the_list_stands_at_a_word_typed_without_keys() {
    use rune_kit_extended::rune::Ime;

    let mut places = Vec::new();
    for keys in [true, false] {
        let mut rt = host(false);
        rt.state.letter.go_to(8);
        settle(&mut rt);
        rt.state.letter.set_notes(Vec::new());
        // The press puts the focus into the text, and the caret at the end of the line.
        press(&mut rt, Key::End);
        for letter in ["\\", "b", "e"] {
            if keys {
                write(&mut rt, letter);
            } else {
                rt.ime(Ime::Commit(letter.into()));
                settle(&mut rt);
            }
        }
        let all = rt.elements();
        let list = all.iter().find(|e| e.role == "listbox").unwrap().rect;
        // Right below line 8, and not at the edge of the field.
        let line = all
            .iter()
            .find(|e| e.key.as_deref() == Some("input") && e.rect[3] > 1_000.0);
        let line = line.unwrap().rect;
        let high = line[3] / rt.state.letter.text().split('\n').count() as f32;
        let below = line[1] + 8.0 * high;
        assert!(list[3] > 20.0, "{list:?}");
        assert!((below..below + 24.0).contains(&list[1]), "{list:?} {below}");
        assert!(
            (line[0] - 24.0..line[0] + 40.0).contains(&list[0]),
            "{list:?} {line:?}"
        );
        places.push([list[0], list[1]]);
    }
    let near = (0..2).all(|i| (places[0][i] - places[1][i]).abs() < 2.0);
    assert!(near, "{places:?}");
}

#[test]
fn ltx020_a_source_that_is_too_long_is_not_called_whole() {
    let mut rt = host(false);
    let said = |rt: &mut Runtime<Host>, words: &str| {
        rt.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some(words))
    };
    rt.state.letter = LatexState::new("a.tex", "x\n");
    settle(&mut rt);
    assert!(said(&mut rt, "No open brackets or environments"));
    rt.state.letter = LatexState::new("a.tex", "x\n".repeat(1_000_001));
    settle(&mut rt);
    assert!(rt.state.letter.fault().is_none());
    assert!(!said(&mut rt, "No open brackets or environments"));
}
