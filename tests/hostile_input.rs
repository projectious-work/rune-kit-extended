//! Property tests for everything that reads text from others: it never panics, always ends, keeps
//! its limits and never repeats the text in an error. The inputs are made from a fixed seed.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(
    feature = "embeds",
    feature = "data-grid",
    feature = "workbench",
    feature = "charts-special"
))]

use rune_kit_extended::model::chart::{Formula, FormulaError, Xy, XySeries};
use rune_kit_extended::model::embed::{ChartBlock, EmbedLimits, PlanBlock};
use rune_kit_extended::model::export::{Delimiter, Field, ReadLimits, WriteOptions, read, write};
use rune_kit_extended::rune::{Cx, El, Env, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::{DocumentLimits, DocumentState, DocumentView};

/// A word that must never leave a refused text.
const SECRET: &str = "hunter2";

const CHART: &str = r#"{"schema":"rune-kit-extended/chart","version":1,"title":"hunter2",
"x":{"kind":"categories","categories":["a","b"]},"y":{"title":"EUR","kind":"linear"},
"series":[{"id":"n","title":"hunter2","mark":"line","values":[1.5,null]}]}"#;

const PLAN: &str = r#"{"schema":"rune-kit-extended/plan","version":1,"title":"hunter2","tasks":[
{"id":"g","title":"All","group":true},
{"id":"a","title":"A","parent":"g","start":"2026-01-05","end":"2026-01-09","progress":0.5},
{"id":"m","title":"Done","parent":"g","milestone":"2026-01-12"}],
"dependencies":[{"id":"d","from":"a","to":"m","kind":"finish_start","lag_days":1}]}"#;

/// Xorshift: the same numbers in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 16).unwrap() % end
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }

    fn text(&mut self, parts: &[&str], most: usize) -> String {
        let count = self.below(most) + 1;
        (0..count).map(|_| self.pick(parts)).collect()
    }

    /// `source` with a few places cut, doubled or replaced.
    fn damage(&mut self, source: &str, parts: &[&str]) -> String {
        let mut text: Vec<char> = source.chars().collect();
        for _ in 0..=self.below(3) {
            let from = self.below(text.len() + 1);
            let to = (from + self.below(12)).min(text.len());
            let part: Vec<char> = match self.below(4) {
                0 => Vec::new(),
                1 => text[from..to].repeat(2),
                _ => self.pick(parts).chars().collect(),
            };
            text.splice(from..to, part);
        }
        text.into_iter().collect()
    }
}

const MARKDOWN: [&str; 44] = [
    "a",
    " ",
    "\n",
    "\n\n",
    "    ",
    "\t",
    "*",
    "**",
    "_",
    "~~",
    "`",
    "```\n",
    "~~~\n",
    "[",
    "]",
    "(",
    ")",
    "](",
    "![",
    "<",
    ">",
    "<a href=\"",
    "<!--",
    "-->",
    "&#x202e;",
    "&amp;",
    "\\",
    "|",
    "|-|\n",
    "- ",
    "1. ",
    "> ",
    "# ",
    "- [ ] ",
    "[^1]",
    "[a]: b\n",
    "http://a.b/",
    "www.a.b",
    "$",
    "$$",
    "\u{202e}",
    "\u{5d0}",
    "\u{1f468}\u{200d}\u{1f469}",
    "```rune-chart\n{",
];

const JSON: [&str; 24] = [
    "\"",
    "{",
    "}",
    "[",
    "]",
    ",",
    ":",
    "null",
    "true",
    "-1",
    "0",
    "1e308",
    "1e999",
    "1e-320",
    "\\u0000",
    "\\ud800",
    "\\",
    "\"series\":",
    "\"hunter2\":1,",
    "9999-12-31",
    "0000-01-01",
    "\0",
    "é",
    "\"\"",
];

fn draw(document: &DocumentState, _: &mut Cx<DocumentState>) -> El {
    let view = DocumentView::new().on_event(|_: &mut DocumentState, _, _| {});
    view.build(document, &Kit::neutral(false))
}

#[test]
fn sec006_any_markdown_is_read_searched_and_drawn_or_refused() {
    let mut dice = Dice(0x5eed);
    for round in 0..300 {
        let source = dice.text(&MARKDOWN, 200);
        let mut document = DocumentState::new("d");
        if document
            .set_source(source.clone(), &DocumentLimits::default())
            .is_err()
        {
            assert_eq!(document.source(), "", "round {round}");
            continue;
        }
        document.set_query("a");
        assert_eq!(document.source(), source);
        let mut rt = Runtime::new(document, draw, (400.0, 300.0), Env::new(false, 1.0));
        rt.frame(0.0);
    }
}

/// One pattern again and again. The size is far from quick for anything that grows with its square.
#[test]
fn sec006_no_repeated_pattern_takes_long() {
    let mut dice = Dice(0xbeef);
    let limits = DocumentLimits::default();
    for round in 0..100 {
        let start = dice.text(&MARKDOWN, 2);
        let part = dice.text(&MARKDOWN, 3);
        let source = format!("{start}{}", part.repeat(60_000 / part.len()));
        let begun = std::time::Instant::now();
        let mut document = DocumentState::new("d");
        if document.set_source(source, &limits).is_ok() {
            let mut rt = Runtime::new(document, draw, (400.0, 300.0), Env::new(false, 1.0));
            rt.frame(0.0);
        }
        let took = begun.elapsed().as_secs();
        assert!(took < 20, "round {round}: {start:?} {part:?} took {took} s");
    }
}

#[test]
fn sec006_a_damaged_data_block_is_read_or_refused_without_its_text() {
    let mut dice = Dice(0xc0de);
    let limits = EmbedLimits::default();
    for _ in 0..8_000 {
        let chart = dice.damage(CHART, &JSON);
        let plan = dice.damage(PLAN, &JSON);
        let errors = [
            ChartBlock::read(&chart, &limits).err(),
            PlanBlock::read(&plan, &limits).err(),
        ];
        for error in errors.into_iter().flatten() {
            let said = format!("{error} {error:?}");
            assert!(!said.contains(SECRET), "{said}");
            assert!(error.offset <= chart.len().max(plan.len()));
        }
    }
}

#[test]
fn sec006_no_text_leaves_its_cell_and_none_starts_a_formula() {
    let parts = [
        "a", "=", "+", "-", "@", "\t", "\r", "\n", "\"", ",", ";", "'", " ", "é", "=1+1",
    ];
    let mut dice = Dice(0xf00d);
    for _ in 0..5_000 {
        let cells: Vec<String> = (0..3).map(|_| dice.text(&parts, 5)).collect();
        let fields = [cells.iter().cloned().map(Field::Text).collect::<Vec<_>>()];
        for delimiter in [Delimiter::Csv, Delimiter::Tsv] {
            let text = write(&fields, delimiter, WriteOptions::default());
            let back = read(&text, delimiter, ReadLimits::default()).unwrap();
            assert_eq!(back.len(), 1, "{text:?}");
            for (cell, shown) in cells.iter().zip(&back[0]) {
                assert!(!shown.starts_with(['=', '+', '-', '@', '\t', '\r']));
                assert_eq!(shown.replace('\'', ""), cell.replace('\'', ""));
            }
            // A program set to semicolons cuts elsewhere and keeps quotes inside a field.
            if delimiter == Delimiter::Csv {
                for part in text.split([';', '\r', '\n']).skip(1) {
                    let start = part.trim_start_matches(['"', ' ']);
                    assert!(!start.starts_with(['=', '+', '-', '@', '\t']), "{text:?}");
                }
            }
            assert_eq!(back[0].len(), 3, "{text:?}");
        }
    }
}

#[test]
fn sec006_a_paste_keeps_its_limits() {
    let limits = ReadLimits {
        bytes: 100,
        cells: 10,
    };
    let refused = |text: &str| read(text, Delimiter::Tsv, limits).unwrap_err().to_string();
    assert!(refused(&"a".repeat(101)).contains("paste_bytes"));
    assert!(refused(&"\t".repeat(10)).contains("paste_cells"));
    assert!(refused(&"\n".repeat(11)).contains("paste_cells"));
    let mut dice = Dice(0xfeed);
    for _ in 0..5_000 {
        let text = dice.text(&["a", "\t", "\n", "\r", "\"", "\"\"", "é"], 60);
        if let Ok(rows) = read(&text, Delimiter::Tsv, limits) {
            assert!(rows.iter().map(Vec::len).sum::<usize>() <= 10, "{text:?}");
        }
    }
}

#[cfg(feature = "serde")]
#[test]
fn sec006_a_damaged_stored_arrangement_is_checked_or_refused() {
    use rune_kit_extended::model::base::Id;
    use rune_kit_extended::model::grid::ViewConfig;
    use rune_kit_extended::view::workbench::{DashboardLayout, MAX_PANELS};

    let grid = r#"{"schema_version":1,"sort":[{"column":"a","descending":true}],"filters":[],
        "search":"x","group":["a"],"columns":[{"id":"a","visible":true,"width":90.0,"frozen":false}]}"#;
    let known: Vec<Id> = ["a", "b", "c"].map(Id::new).to_vec();
    let panels = serde_json::to_string(&DashboardLayout::columns(known.clone())).unwrap();
    assert!(
        serde_json::from_str::<ViewConfig>(grid).is_ok(),
        "the start is good"
    );
    let mut dice = Dice(0xdeaf);
    for _ in 0..8_000 {
        if let Ok(config) = serde_json::from_str::<ViewConfig>(&dice.damage(grid, &JSON))
            && config.check().is_ok()
        {
            assert!(config.columns.iter().all(|c| c.width.is_finite()));
        }
        if let Ok(layout) = serde_json::from_str::<DashboardLayout>(&dice.damage(&panels, &JSON))
            && layout.check(&known).is_ok()
        {
            assert!(layout.panels().len() <= MAX_PANELS);
        }
    }
    // Too many parts are refused, and nesting cannot reach the stack.
    let part = r#"{"split":{"axis":"horizontal","ratio":0.5}},"#.repeat(100_000);
    let long = format!(r#"{{"schema_version":1,"nodes":[{part}{{"panel":"a"}}],"closed":[]}}"#);
    let long = serde_json::from_str::<DashboardLayout>(&long);
    assert!(long.is_err_and(|e| !e.to_string().contains("axis")));
}

#[test]
fn sec006_any_formula_is_computed_or_refused_with_its_place() {
    let parts = [
        "x",
        "hunter2",
        "sin",
        "sqrt(",
        "min(",
        "log ",
        "(",
        ")",
        ",",
        "+",
        "-",
        "*",
        "/",
        "^",
        "1e308",
        "1e",
        "0",
        ".",
        "2",
        "\u{b2}",
        "\u{3c0}",
        "e",
        " ",
        "\n",
        "\u{202e}",
        "\0",
        "\u{1f600}",
        "x x",
        "=",
        "$(",
        "'",
    ];
    let mut dice = Dice(31);
    let mut read = 0;
    for _ in 0..20_000 {
        let text = dice.text(&parts, 24);
        match Formula::new(&text) {
            Ok(formula) => {
                read += 1;
                for x in [0.0, -1.5, 1e300, f64::NAN, f64::INFINITY] {
                    let _ = formula.at(x);
                }
                if read % 50 == 0 {
                    // Whatever it computes, it can be drawn.
                    let drawn = Xy::new(vec![XySeries::formula("own", formula)]);
                    assert!(drawn.is_ok_and(|d| d.home().iter().flatten().all(|v| v.is_finite())));
                }
            }
            Err(error) => {
                assert!(!error.to_string().contains(SECRET));
                if let FormulaError::UnknownName { at } | FormulaError::Unexpected { at } = error {
                    assert!(at <= text.chars().count(), "{text:?} {at}");
                }
            }
        }
    }
    assert!(read > 200, "{read}");
}

#[test]
fn sec006_a_formula_keeps_its_limits() {
    let deep = |n: usize| format!("{}x{}", "(".repeat(n), ")".repeat(n));
    assert!(Formula::new(&deep(50)).is_ok());
    assert_eq!(Formula::new(&deep(200)), Err(FormulaError::TooDeep));
    assert!(Formula::new(&"-".repeat(400)).is_err());
    assert!(Formula::new(&format!("{}x", "-".repeat(400))).is_ok_and(|f| f.at(1.0) == 1.0));
    assert_eq!(Formula::new(&"x^".repeat(200)), Err(FormulaError::TooDeep));
    assert_eq!(Formula::new(&"x".repeat(501)), Err(FormulaError::TooLong));
    assert_eq!(
        Formula::new(&"(".repeat(50_000_000)),
        Err(FormulaError::TooLong)
    );
}
