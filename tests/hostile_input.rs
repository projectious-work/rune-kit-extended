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

use rune_kit_extended::model::base::{BlockFault, Id};
use rune_kit_extended::model::chart::{Formula, FormulaError, Xy, XySeries};
use rune_kit_extended::model::embed::{ChartBlock, EmbedLimits, PlanBlock};
use rune_kit_extended::model::export::{Delimiter, Field, ReadLimits, WriteOptions, read, write};
use rune_kit_extended::model::grid::{
    CellValue, ColumnSpec, Condition, ConditionGroup, Editor, Filter, FilterSpec, Measure,
    PivotAggregate, PivotField, PivotLayout, RowSource, SortSpec, ViewConfig, plan,
};
use rune_kit_extended::rune::{Cx, El, Env, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::{DocumentLimits, DocumentState, DocumentView};
use rune_kit_extended::view::embed::{embed_kinds, embed_views};
use rune_kit_extended::view::grid::{DataGrid, DataGridState, FilterBar, PivotState, PivotView};
use rune_kit_extended::view::patterns::{VersionComparison, VersionLimits};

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

const MARKDOWN: [&str; 45] = [
    "a",
    " ",
    "\n",
    "\r",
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

/// The line breaks of old files are read like all others.
#[test]
fn sec006_a_document_is_read_with_any_line_break() {
    let source = "# One\n\nA *word* here\nand there\n\n# Two\n\n- first\n- second\n";
    let shown = |line_break: &str| {
        let text = source.replace('\n', line_break);
        let mut document = DocumentState::new("d");
        document
            .set_source(text.clone(), &DocumentLimits::default())
            .unwrap();
        document.set_query("there");
        assert_eq!(document.source(), text);
        let titles: Vec<_> = document.outline().iter().map(|h| h.text.clone()).collect();
        assert_eq!(titles, ["One", "Two"]);
        let mut rt = Runtime::new(document, draw, (400.0, 300.0), Env::new(false, 1.0));
        rt.frame(0.0);
        rt.accessibility_json().to_string()
    };
    assert_eq!(shown("\r"), shown("\n"));
    assert_eq!(shown("\r\n"), shown("\n"));

    let begun = std::time::Instant::now();
    let mut document = DocumentState::new("d");
    let long = "\r5 ".repeat(1_000_000 / 3);
    let _ = document.set_source(long, &DocumentLimits::default());
    assert!(begun.elapsed().as_secs() < 10);
}

/// Formulas among very many other parts, and as many as everyday documents have.
#[test]
fn sec006_formulas_among_many_other_parts_do_not_take_long() {
    for part in [
        "[a](b) $x$\n",
        "*a* $x$ ",
        "$$x$$\n\na\n\n",
        "\\(x\\) `a` ",
        "a $x$ b\n",
        "a $x$ b\n\n",
    ] {
        let begun = std::time::Instant::now();
        let mut document = DocumentState::new("d");
        let long = part.repeat(1_000_000 / part.len());
        let read = document.set_source(long, &DocumentLimits::default());
        let took = begun.elapsed().as_secs_f32();
        println!("{part:?}: {took:.1} s, {}", read.is_ok());
        assert!(took < 5.0, "{part:?} took {took} s");
    }
    let page = "See [the plan](https://example.org) for *all* values of $x$ and $y$.\n\n";
    let mut document = DocumentState::new("d");
    let limits = DocumentLimits::default();
    document.set_source(page.repeat(2_000), &limits).unwrap();
}

/// A table whose cells all hold the same text, after their place.
struct Same {
    ids: Vec<Id>,
    text: String,
}

impl Same {
    fn new(rows: usize, text: String) -> Same {
        let ids = (0..rows).map(|row| Id::new(format!("r{row}"))).collect();
        Same { ids, text }
    }
}

impl RowSource for Same {
    fn len(&self) -> usize {
        self.ids.len()
    }

    fn id(&self, row: usize) -> &Id {
        &self.ids[row]
    }

    // Rune keeps the words that it has laid out, so each cell has the letters in another order.
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let column = column.as_str();
        let letters: Vec<char> = self.text.chars().collect();
        let seed = row * 31 + column.len() + usize::from(column.as_bytes()[1]) * 7;
        let text = mixed(&letters, seed as u64, letters.len());
        CellValue::Text(format!("{row}{column}{text}"))
    }
}

/// So many of the letters, in an order of their own for each `seed`.
fn mixed(letters: &[char], seed: u64, count: usize) -> String {
    let mut at = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let letter = |_| {
        at ^= at << 13;
        at ^= at >> 7;
        at ^= at << 17;
        letters[(at % letters.len() as u64) as usize]
    };
    (0..count).map(letter).collect()
}

fn columns(count: usize) -> Vec<ColumnSpec> {
    let column = |at| ColumnSpec {
        id: Id::new(format!("c{at}")),
        title: format!("C{at}"),
        width: 80.0,
        editor: Some(Editor::Text),
        aggregate: None,
    };
    (0..count).map(column).collect()
}

struct Tables {
    rows: Same,
    grid: DataGridState,
    pivot: PivotState,
}

fn draw_grid(app: &Tables, _: &mut Cx<Tables>) -> El {
    let grid = DataGrid::new(
        "grid",
        |a: &Tables| &a.grid,
        |a: &mut Tables| &mut a.grid,
        |a: &Tables| &a.rows,
    );
    grid.build(app, &Kit::neutral(false))
}

fn draw_cards(app: &Tables, _: &mut Cx<Tables>) -> El {
    let grid = DataGrid::new(
        "grid",
        |a: &Tables| &a.grid,
        |a: &mut Tables| &mut a.grid,
        |a: &Tables| &a.rows,
    );
    grid.cards(true).build(app, &Kit::neutral(false))
}

fn draw_filters(app: &Tables, _: &mut Cx<Tables>) -> El {
    let bar = FilterBar::new(
        |a: &Tables| &a.grid,
        |a: &mut Tables| &mut a.grid,
        |a: &Tables| &a.rows,
    );
    bar.values_of([Id::new("c0")])
        .build(app, &Kit::neutral(false))
}

fn draw_pivot(app: &Tables, _: &mut Cx<Tables>) -> El {
    let pivot = PivotView::new(
        "pivot",
        |a: &Tables| &a.pivot,
        |a: &mut Tables| &mut a.pivot,
        |a: &Tables| &a.rows,
    );
    pivot.build(app, &Kit::neutral(false))
}

/// Each text alone is quick enough, or is shown in part. Together they must not stop the window.
#[test]
fn sec006_many_slow_texts_in_one_view_do_not_take_long() {
    let rare: String = ('\u{c80}'..='\u{cff}').cycle().take(600).collect();
    let leaning = "\u{11a86}\u{11a87}\u{11a88}\u{11a89} ".repeat(150);
    for text in ["<-".repeat(4_000), "\u{f76} ".repeat(1_000), rare, leaning] {
        for (view, width) in [
            (draw_grid as fn(&Tables, &mut Cx<Tables>) -> El, 1200.0),
            (draw_cards, 380.0),
            (draw_filters, 1200.0),
            (draw_pivot, 1200.0),
        ] {
            let rows = Same::new(30, text.clone());
            let mut grid = DataGridState::new("g", columns(3));
            grid.refresh(&rows).unwrap();
            let mut pivot = PivotState::new("p", columns(3));
            let layout = PivotLayout {
                rows: vec![PivotField::new("c0")],
                columns: vec![PivotField::new("c1")],
                measures: vec![Measure {
                    column: Id::new("c0"),
                    aggregate: PivotAggregate::Max,
                }],
                ..PivotLayout::default()
            };
            pivot.set_layout(layout, &rows).unwrap();
            let app = Tables { rows, grid, pivot };
            let begun = std::time::Instant::now();
            let mut rt = Runtime::new(app, view, (width, 800.0), Env::new(false, 1.0));
            rt.frame(0.0);
            // A narrow table turns into cards once it knows its width.
            rt.frame(16.0);
            let took = begun.elapsed().as_secs();
            let start: String = text.chars().take(4).collect();
            assert!(took < 20, "{start:?} took {took} s");
        }
    }
}

/// Scrolls through a table whose three columns are this wide, with prepared texts in all cells.
fn scrolls_quickly(part: &str, width: f32, pages: u32) {
    let rows = Same::new(500, part.repeat(400 / part.chars().count()));
    // An arrangement with other widths than those of the host keeps them, also where the columns leave
    // room (`DGR-051`).
    let host = |column| ColumnSpec {
        width: width + 1.0,
        ..column
    };
    let mut grid = DataGridState::new("g", columns(3).into_iter().map(host).collect());
    let mut config = grid.config().clone();
    config.columns = grid.views();
    for view in &mut config.columns {
        view.width = width;
    }
    grid.set_config(config).unwrap();
    grid.refresh(&rows).unwrap();
    let pivot = PivotState::new("p", columns(3));
    let app = Tables { rows, grid, pivot };
    let mut rt = Runtime::new(app, draw_grid, (1200.0, 800.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let begun = std::time::Instant::now();
    for page in 1..=pages {
        rt.wheel(300.0, 400.0, -700.0);
        rt.frame(f64::from(page));
    }
    let took = begun.elapsed().as_secs();
    assert!(took < 20, "{part:?} in {width} points took {took} s");
}

/// A wide cell has room for more marks, and few cells must not cost more than many narrow ones. The exact
/// numbers are checked by `dgr050_a_wide_cell_shows_few_marks_that_count_much`.
#[test]
fn sec006_scrolling_over_marks_in_wide_cells_does_not_take_long() {
    for part in [
        "\u{f40}\u{f71}\u{f41}\u{f72}",
        "\u{f40}\u{f77}\u{f40}",
        "\u{abc0}\u{abe3}",
        "\u{11a0b}\u{11a01}",
    ] {
        scrolls_quickly(part, 395.0, 1);
    }
}

/// A view that scrolls draws its texts again on each step.
#[test]
fn sec006_scrolling_over_marks_does_not_take_long() {
    for part in [
        "\u{f40}\u{f71}\u{f41}\u{f72} ",
        "漢\u{302a}\u{302b}\u{302c}",
        "\u{d9a}\u{ddd}\u{ddd}\u{ddd} ",
        "\u{1780}\u{17c5}\u{17c5}\u{17c5} ",
    ] {
        scrolls_quickly(part, 80.0, 3);

        // Each paragraph is fine, but not those that are in view together, whatever stands beside the view
        // or takes no room.
        let lines = format!("{}{}\n", part.repeat(50), "a".repeat(1_000)).repeat(60);
        let hidden = format!("{part}\u{fe0f}\u{200b}&#8203;&#8203;").repeat(150);
        let odd = format!("{part}\u{fff3}\u{fffc}\u{378}").repeat(150);
        for source in [
            format!("{}\n\n", part.repeat(150)).repeat(100),
            format!("{hidden}\n\n").repeat(100),
            format!("{odd}\n\n").repeat(100),
            format!("```\n{lines}```"),
            format!("```diff\n{lines}```"),
        ] {
            let error = DocumentState::new("d").set_source(source, &DocumentLimits::default());
            assert!(error.unwrap_err().to_string().contains("paragraph_effort"));
        }
    }
}

/// The comparison of two versions draws all lines in view whole.
#[test]
fn sec006_a_version_with_too_many_marks_is_not_compared() {
    let limits = VersionLimits::default();
    let versions = |line: String| {
        let all = |start: &str| (0..300).map(|n| format!("{start}{n} {line}\n")).collect();
        let (earlier, present): (String, String) = (all("a"), all("b"));
        VersionComparison::of_text(&earlier, &present, &limits)
    };
    for line in [
        "\u{f40}\u{f71}\u{f41}\u{f72} ".repeat(50),
        // Rune draws 4,096 bytes of a line, so the letters after them make no room.
        "漢\u{302a}\u{302b}\u{302c}".repeat(340) + &"a".repeat(5_000),
    ] {
        let error = versions(line).unwrap_err().to_string();
        assert!(error.contains("paragraph_effort"), "{error}");
    }
    for line in ["ภาษาไทย เป็นภาษา ", "తెలుగు భాష ", "The office is open. "]
    {
        assert!(versions(line.repeat(20)).is_ok(), "{line}");
    }
}

/// Large documents within `document_bytes`, and letters that few fonts can draw.
#[test]
fn sec006_a_document_that_is_slow_as_a_whole_is_refused() {
    let limits = DocumentLimits::default();
    let mixed_up = |from: char, to: char, letters: usize, count: u64| {
        let all: Vec<char> = (from..=to).collect();
        let paragraph = |seed| format!("{}\n\n", mixed(&all, seed + 1, letters));
        (0..count).map(paragraph).collect::<String>()
    };
    let table = |rows| format!("|a|b|\n|-|-|\n{}", "|**a**|[b](c)|\n".repeat(rows));
    for source in [
        "a:".repeat(4_190_000),
        "*a ".repeat(500_000),
        "漢 ".repeat(200_000),
        table(100_000),
        format!("```\n{}\n```", "漢字中文。".repeat(100_000)),
        mixed_up('\u{c80}', '\u{cff}', 1_500, 20),
        mixed_up('\u{11a80}', '\u{11a89}', 1_000, 20),
        mixed_up('\u{2300}', '\u{23ff}', 4_000, 30),
        mixed_up('\u{430}', '\u{44f}', 4_000, 100),
        // Narrow letters between the marks of another script.
        format!("{}\n\n", "ఙేiఙెుiఖిiచిే iఘెiఖెెiఖుi ".repeat(20)).repeat(100),
        format!("{}\n\n", "ཁཱིiགུiཀཿཱiངཱ iངིུiངུi ".repeat(20)).repeat(100),
    ] {
        let start: String = source.chars().take(12).collect();
        let error = DocumentState::new("d").set_source(source, &limits);
        let error = error.expect_err(&start).to_string();
        assert!(error.contains("paragraph_effort"), "{start}: {error}");
    }
    for source in [
        "The office of Mr. Smith is open. ".repeat(20) + "\n\n",
        "ภาษาไทย เป็นภาษา ".repeat(20) + "\n\n",
        "漢字中文。".repeat(60) + "\n\n",
        "తెలుగు భాష చాలా అందమైన పుస్తకం ".repeat(10) + "\n\n",
        "తెలుగు భాష చాలా అందమైన పుస్తకం ".repeat(50) + "\n\n",
        "လူတိုင်းသည် တူညီ လွတ်လပ်သော ဂုဏ်သိက္ခာဖြင့် လည်းကောင်း၊ ".repeat(25) + "\n\n",
    ] {
        for source in [source.repeat(60), source.repeat(2_000)] {
            let read = DocumentState::new("d").set_source(source, &limits);
            assert!(read.is_ok(), "{read:?}");
        }
    }
    let read = DocumentState::new("d").set_source(table(10_000), &limits);
    assert!(read.is_ok(), "{read:?}");
}

struct Page {
    document: DocumentState,
}

fn draw_page(page: &Page, _: &mut Cx<Page>) -> El {
    let blocks = embed_views(|p: &Page| &p.document, |p: &mut Page| &mut p.document);
    let view = DocumentView::new().blocks(blocks);
    view.build(&page.document, &Kit::neutral(false))
}

/// The summary of a chart names its categories several times for each series.
#[test]
fn sec006_the_summary_of_a_chart_does_not_take_long() {
    let block = |letters: usize, series: usize| {
        let name = "<-".repeat(letters / 2);
        let names: Vec<String> = (0..12).map(|at| format!("\"{at}{name}\"")).collect();
        let series = (0..series).map(|at| {
            let values = ["1"; 12].join(",");
            format!(r#"{{"id":"{at}","title":"{at}","mark":"line","values":[{values}]}}"#)
        });
        format!(
            "```rune-chart\n{{\"schema\":\"rune-kit-extended/chart\",\"version\":1,\"title\":\"t\",\
             \"x\":{{\"kind\":\"categories\",\"categories\":[{}]}},\"y\":{{\"kind\":\"linear\"}},\
             \"series\":[{}]}}\n```\n",
            names.join(","),
            series.collect::<Vec<_>>().join(",")
        )
    };
    let read = |source: String| {
        let mut document = DocumentState::new("d");
        document.set_kinds(embed_kinds(EmbedLimits::default()));
        let limits = DocumentLimits::default();
        document.set_source(source, &limits).unwrap();
        document
    };
    let document = read(block(1_400, 16));
    assert!(document.refusal(0).is_none());
    let begun = std::time::Instant::now();
    let page = Page { document };
    let mut rt = Runtime::new(page, draw_page, (900.0, 700.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let took = begun.elapsed().as_secs();
    assert!(took < 10, "took {took} s");
    // All texts of a block share one limit.
    let refused = read(block(3_000, 1));
    let fault = refused.refusal(0).map(|e| &e.fault);
    assert_eq!(fault, Some(&BlockFault::Limit("paragraph_effort")));
}

#[test]
fn sec006_a_stored_arrangement_has_few_filters_and_is_applied_quickly() {
    let filter = |filter| FilterSpec {
        column: Id::new("c0"),
        filter,
    };
    let value = |at: usize| CellValue::Text(format!("{at}c0x"));
    let refused = |config: ViewConfig| {
        let mut grid = DataGridState::new("g", columns(1));
        let error = grid.set_config(config).unwrap_err().to_string();
        assert!(grid.config().filters.is_empty());
        error
    };
    let with = |filters| ViewConfig {
        filters,
        ..ViewConfig::default()
    };
    assert!(refused(with(vec![filter(Filter::Present); 257])).contains("filters"));
    let many = Filter::Is((0..100_001).map(value).collect());
    assert!(refused(with(vec![filter(many.clone())])).contains("filter_values"));
    let slow = "<-".repeat(30_000);
    assert!(refused(with(vec![filter(Filter::Contains(slow.clone()))])).contains("effort"));
    let search = ViewConfig {
        search: slow,
        ..ViewConfig::default()
    };
    assert!(refused(search).contains("effort"));
    let sort = SortSpec {
        column: Id::new("c0"),
        descending: false,
    };
    let sort = ViewConfig {
        sort: vec![sort; 257],
        ..ViewConfig::default()
    };
    assert!(refused(sort).contains("sort"));
    // The tests of a condition count like filters.
    let tested = |filter_of| ViewConfig {
        condition: ConditionGroup::all([Condition::Test(filter(filter_of))]),
        ..ViewConfig::default()
    };
    let Filter::Is(all) = many.clone() else {
        unreachable!()
    };
    assert!(refused(tested(Filter::IsNot(all))).contains("filter_values"));
    assert!(refused(tested(Filter::NotContains("<-".repeat(30_000)))).contains("effort"));
    let layout = PivotLayout {
        filters: vec![filter(many)],
        ..PivotLayout::default()
    };
    let rows = Same::new(20_000, "x".into());
    let error = PivotState::new("p", columns(1)).set_layout(layout, &rows);
    assert!(error.unwrap_err().to_string().contains("filter_values"));

    // Rows times values would be two billion comparisons.
    let many = || Filter::Is((10_000..110_000).map(value).collect());
    for config in [with(vec![filter(many())]), tested(many())] {
        let begun = std::time::Instant::now();
        assert_eq!(plan(&rows, &columns(1), &config).unwrap().count, 10_000);
        let took = begun.elapsed().as_secs();
        assert!(took < 10, "took {took} s");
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

#[cfg(feature = "drawings")]
mod tikz {
    use rune_kit_extended::model::drawing::{
        MOST_TIKZ_BYTES, Picture, Sketch, Spacing, Tikz, Type,
    };
    use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
    use rune_kit_extended::rune_kit::Kit;
    use rune_kit_extended::view::graph::{DrawingState, DrawingView};

    fn draw(state: &DrawingState, _: &mut Cx<DrawingState>) -> El {
        let view = DrawingView::new("Code", |s: &DrawingState| s, |s: &mut DrawingState| s);
        let view = view.build(state, &Kit::neutral(false));
        col().w_full().h_full().child(view)
    }

    /// Each asks for as much as it can, and what is read is drawn too.
    #[test]
    fn sec006_code_of_tikz_is_refused_or_drawn() {
        let word = "W".repeat(MOST_TIKZ_BYTES - 20);
        let shown = [
            r"\foreach \x in {1,...,1000} \node[draw] at (\x,0) {wide words \x};".to_owned(),
            r"\foreach \x in {1,...,40} \draw plot[samples=900] (\x,{sin(\x*99)});".to_owned(),
            format!(r"\node {{{word}}};"),
            r"\draw (0,0) -- (1e300,1e300) -- (-1e300,0);".to_owned(),
        ];
        for code in shown {
            if let Ok(tikz) = Tikz::parse(&code) {
                let state = DrawingState::new("code", tikz);
                let mut rt = Runtime::new(state, draw, (800.0, 600.0), Env::new(false, 1.0));
                for _ in 0..3 {
                    rt.frame(1.0 / 60.0);
                }
            }
        }
        let refused = [
            r"\foreach \x in {1,...,999999999} \draw (0,0) -- (1,1);".to_owned(),
            r"\foreach \a in {1,...,999} \foreach \b in {1,...,999} \draw (\a,\b) -- (1,1);".into(),
            r"\tikzset{a/.style={b}, b/.style={a}} \draw[a] (0,0) -- (1,1);".into(),
            "{".repeat(MOST_TIKZ_BYTES),
            r"\begin{scope}".repeat(5_000) + &r"\end{scope}".repeat(2_000),
        ];
        for code in refused {
            assert!(Tikz::parse(&code).is_err(), "{}", &code[..40]);
        }
    }

    /// Each of these lies in itself as often as it is asked to.
    fn deep(times: usize) -> Vec<String> {
        let own = |a: &str, m: &str, b: &str| a.repeat(times) + m + &b.repeat(times);
        vec![
            format!(r"\node{} {{x}};", own("[label={", "y", "}]")),
            format!(r"\node[label={}] {{x}};", own("{[label=", "y", "]z}")),
            format!(r"\draw (0,0) -- ({}0,0);", "0,0|-".repeat(times)),
            format!(r"\draw (0,0) -- ({}1,1);", "[]".repeat(times)),
            format!(r"\draw (0,0) -- ({}1,1);", own("[shift={(", "1,1", ")}]")),
            format!(r"\draw (0,0) -- ({});", own("$(", "1,1", ")$")),
            format!(r"\draw[{}] (0,0) -- (1,1);", own("style={", "red", "}")),
            format!(r"\draw[{}] (0,0) -- (1,1);", own("x={([", "red", "]1,1)}")),
            format!(r"\draw[{}circle] (0,0) -- (1,1);", "shape=".repeat(times)),
            format!(
                r"{}\draw (0,0) -- (1,1);{}",
                "{".repeat(times),
                "}".repeat(times)
            ),
            r"\node[label=a] {b};".replace("label=a", &"label=a,".repeat(times)),
        ]
    }

    /// A small stack is enough for whatever lies within each other.
    #[test]
    fn sec006_deep_code_of_tikz_needs_little_stack() {
        let run = || {
            for text in [3, 400, 5_000].into_iter().flat_map(deep) {
                if let Ok(tikz) = Tikz::parse(&text) {
                    let measure = |words: &str, _: Type| [words.len() as f32 * 6.0, 16.0];
                    let number = |value: f64, decimals: usize| format!("{value:.decimals$}");
                    let mut pen = Sketch::new(&measure, &number, Spacing::default());
                    tikz.sketch(&mut pen);
                    let _ = pen.finish();
                }
            }
            for text in deep(3) {
                assert!(Tikz::parse(&text).is_ok(), "{text}");
            }
        };
        let small = std::thread::Builder::new().stack_size(1 << 20);
        small.spawn(run).unwrap().join().unwrap();
    }

    /// Nothing in the code names a file that is read: such a command is only named as left out.
    #[test]
    fn sec006_code_of_tikz_reads_no_files() {
        for command in [
            r"\input{/etc/passwd}",
            r"\include{/etc/passwd}",
            r"\includegraphics{/etc/passwd}",
            r"\node {\input{/etc/passwd}};",
            r"\draw plot file {/etc/passwd};",
            r"\write18{ls}",
        ] {
            let tikz = Tikz::parse(&format!(r"{command} \draw (0,0) -- (1,1);")).unwrap();
            assert!(!tikz.left_out().is_empty(), "{command}");
        }
    }
}
