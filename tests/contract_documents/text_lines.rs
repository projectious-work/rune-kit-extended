//! `text-copying@v3` with the feature `algorithms`: `TXC-003`, `TXC-005`, RJ2.

use rune_kit_extended::model::algorithm::{Algorithm, Step, StepKind};
use rune_kit_extended::rune::{Cx, El, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::algorithm::AlgorithmView;

use crate::common::{copied, copy_all, copy_text, drag, drawing, light, page, rest, window_of};

struct Host {
    algorithm: Algorithm,
    kit: Kit,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let shown = AlgorithmView::new(&s.algorithm)
        .numbers(true)
        .ends(true)
        .build("alg", &s.kit);
    page(vec![rest(shown)])
}

fn open(steps: &[Step], width: f32) -> Runtime<Host> {
    let algorithm =
        Algorithm::new("The title", steps).unwrap_or_else(|_| panic!("the steps fit together"));
    let host = Host {
        algorithm,
        kit: light(),
    };
    window_of(host, view, (width, 700.0))
}

/// Two blocks within each other, so the depths are 0, 1, 2, 2, 1, 0.
fn steps() -> Vec<Step> {
    vec![
        Step::new(StepKind::While, "$i < n$"),
        Step::new(StepKind::If, "Beta $a_i = x$"),
        Step::new(StepKind::State, "Gamma $y^2$"),
        Step::new(StepKind::State, "Delta").comment("Remark"),
        Step::new(StepKind::EndIf, ""),
        Step::new(StepKind::EndWhile, ""),
    ]
}

/// The lines of a copy without the title, which may be part of it: the contract names the lines only.
fn lines(copy: &str) -> Vec<&str> {
    copy.lines()
        .filter(|line| !line.trim().is_empty() && !line.contains("The title"))
        .collect()
}

fn depth(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// `TXC-003`, RJ2.1, RJ2.2: the lines are selected together. Each is a line of the copy, with four spaces for each step of
/// depth, its formulas as they are written, and no number.
#[test]
fn txc003_all_lines_with_their_depth() {
    let mut rt = open(&steps(), 900.0);
    let copy = copy_all(&mut rt, "Gamma");
    let lines = lines(&copy);
    let depths: Vec<usize> = lines.iter().map(|line| depth(line)).collect();
    // 4 * 0, 4 * 1, 4 * 2, 4 * 2, 4 * 1, 4 * 0.
    assert_eq!(depths, [0, 4, 8, 8, 4, 0], "{copy}");
    assert!(lines[0].contains("$i < n$"));
    assert!(lines[1].contains("Beta $a_i = x$"));
    assert_eq!(lines[2].trim(), "Gamma $y^2$");
    assert!(lines[3].trim().starts_with("Delta"));
    assert!(lines[3].contains("Remark"), "wide room: on the same line");
    for line in &lines {
        let first = line.trim_start().chars().next();
        assert!(
            first.is_some_and(|c| !c.is_ascii_digit()),
            "{line} has no number"
        );
    }
}

/// `TXC-003`: a drag takes the lines that it goes over, and not the others.
#[test]
fn txc003_some_lines_together() {
    let mut rt = open(&steps(), 900.0);
    let [left, top, _, height] = drawing(&rt, "Gamma")[0];
    let [end_left, end_top, end_width, end_height] = drawing(&rt, "Delta")[0];
    drag(
        &mut rt,
        (left + 0.5, top + height / 2.0),
        (end_left + end_width, end_top + end_height / 2.0),
    );
    let copy = copied(&mut rt);
    let lines = lines(&copy);
    assert_eq!(lines.len(), 2, "{copy}");
    assert_eq!(lines[0].trim(), "Gamma $y^2$");
    assert!(lines[1].trim().starts_with("Delta"));
    assert_eq!(depth(lines[1]), 8, "two steps of depth");
}

/// `TXC-003`: in a narrow room the comment stands below its line, and is a line of the copy with the same depth.
#[test]
fn txc003_a_comment_below_its_line_is_a_line() {
    let long = "Delta with many more words than this narrow room can hold on one line of it";
    let steps = [
        Step::new(StepKind::Loop, ""),
        Step::new(StepKind::State, long).comment("Remark"),
        Step::new(StepKind::EndLoop, ""),
    ];
    let mut rt = open(&steps, 300.0);
    let (line, remark) = (drawing(&rt, "Delta")[0], drawing(&rt, "Remark")[0]);
    assert!(remark[1] > line[1], "the comment stands below");
    let copy = copy_all(&mut rt, "Delta");
    let lines = lines(&copy);
    assert_eq!(lines.len(), 4, "{copy}");
    assert_eq!(lines[1].trim(), long);
    assert!(lines[2].contains("Remark"));
    assert_eq!((depth(lines[1]), depth(lines[2])), (4, 4));
}

/// `TXC-005`, RJ2.2: a name that is drawn shorter is copied as a whole.
#[test]
fn txc005_a_long_name_is_copied_whole() {
    // 400 * 5 = 2,000 letters are more than any line can show.
    let name = "Long_".repeat(400);
    let steps = [
        Step::new(StepKind::Procedure, "x").name(name.as_str()),
        Step::new(StepKind::State, "Gamma"),
        Step::new(StepKind::EndProcedure, ""),
    ];
    let mut rt = open(&steps, 900.0);
    let copy = copy_all(&mut rt, "Gamma");
    let joined: String = copy.split_whitespace().collect();
    assert!(joined.contains(&name), "{} signs came", copy.len());
}

/// `TXC-005`: the same for a long title, which is a text of its own or the first line.
#[test]
fn txc005_a_long_title_is_copied_whole() {
    let title = "Title ".repeat(300);
    let steps = [Step::new(StepKind::State, "Gamma")];
    let algorithm =
        Algorithm::new(title.trim(), &steps).unwrap_or_else(|_| panic!("the title is allowed"));
    let host = Host {
        algorithm,
        kit: light(),
    };
    let mut rt = window_of(host, view, (900.0, 700.0));
    let copy = copy_text(&mut rt, "Title Title");
    assert!(copy.contains(title.trim()), "{} signs came", copy.len());
}
