//! Acceptance tests of `document-blocks@v1`, without a window.
// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "embeds")]

use rune_kit_extended::model::base::{BlockError, BlockFault};
use rune_kit_extended::model::embed::EmbedLimits;
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::ChartState;
use rune_kit_extended::view::document::{
    BlockFace, DocumentEvent, DocumentLimits, DocumentSearch, DocumentState, DocumentView,
};
use rune_kit_extended::view::embed::{PlanEmbed, embed_kinds, embed_views};

const CHART: &str = r#"{"schema":"rune-kit-extended/chart","version":1,"title":"Sales per month",
"x":{"kind":"linear"},"y":{"title":"EUR","kind":"linear"},
"series":[{"id":"n","title":"North","mark":"line","points":[[1,3],[2,8],[3,5],[4,9],[5,7]]}]}"#;

const PLAN: &str = r#"{"schema":"rune-kit-extended/plan","version":1,"title":"Release plan","tasks":[
{"id":"a","title":"Design","start":"2026-01-05","end":"2026-01-16"},
{"id":"b","title":"Build","start":"2026-01-19","end":"2026-02-06"},
{"id":"m","title":"Release","milestone":"2026-02-09"}],
"dependencies":[{"id":"d","from":"a","to":"b"},{"id":"e","from":"b","to":"m"}]}"#;

struct App {
    document: DocumentState,
    events: Vec<DocumentEvent>,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(false);
    let blocks = embed_views(|a: &App| &a.document, |a: &mut App| &mut a.document).draw(
        "rune-note",
        |place: rune_kit_extended::view::document::BlockPlace<App, String>, _| {
            let words = place.content.to_string();
            BlockFace {
                caption: "Note".into(),
                summary: words.clone(),
                focus: None,
                height: None,
                body: Box::new(move || text(words)),
            }
        },
    );
    let document = DocumentView::new()
        .blocks(blocks)
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(&app.document, &kit);
    col()
        .w_full()
        .h_full()
        .child(DocumentSearch::new(|a: &mut App| &mut a.document).build(&app.document, &kit))
        .child(document)
}

fn fence(language: &str, body: &str) -> String {
    format!("```{language}\n{body}\n```\n\n")
}

fn kinds() -> rune_kit_extended::view::document::BlockKinds {
    embed_kinds(EmbedLimits::default()).kind("rune-note", |source, _| {
        if source.len() > 40 {
            return Err(BlockError::new(BlockFault::BadValue, "", 0));
        }
        Ok(source.to_owned())
    })
}

fn state(source: &str) -> DocumentState {
    let mut document = DocumentState::new("doc");
    document.set_kinds(kinds());
    document
        .set_source(source, &DocumentLimits::default())
        .unwrap();
    document
}

fn start(source: &str) -> Runtime<App> {
    let app = App {
        document: state(source),
        events: Vec::new(),
    };
    let mut runtime = Runtime::new(app, view, (900.0, 700.0), Env::new(false, 1.0));
    settle(&mut runtime);
    runtime
}

fn settle(runtime: &mut Runtime<App>) {
    for _ in 0..20 {
        runtime.frame(1.0 / 60.0);
    }
}

fn press(runtime: &mut Runtime<App>, key: Key) {
    runtime.key(KeyEvent {
        key,
        mods: Default::default(),
    });
    settle(runtime);
}

fn focus(runtime: &mut Runtime<App>, key: &'static str) {
    runtime.update(move |_: &mut App, tx| tx.focus(key, true));
    settle(runtime);
}

fn tree(runtime: &mut Runtime<App>) -> String {
    runtime.accessibility_json().to_string()
}

fn report() -> String {
    format!(
        "# Report\n\n{}Between.\n\n{}{}The end.\n",
        fence("rune-chart", CHART),
        fence("rune-plan", PLAN),
        fence(
            "rune-chart",
            &CHART.replace("\"version\":1", "\"version\":1,\"url\":\"x\"")
        ),
    )
}

#[test]
fn j1_a_report_draws_its_blocks_with_caption_and_summary() {
    let mut runtime = start(&report());
    assert_eq!(runtime.state.document.blocks(), 3);
    assert!(runtime.state.document.block::<ChartState>(0).is_some());
    assert!(runtime.state.document.block::<PlanEmbed>(1).is_some());
    let tree = tree(&mut runtime);
    for name in [
        "Sales per month",
        "North",
        "Release plan",
        "tree-grid",
        "application",
    ] {
        assert!(tree.contains(name), "{name}: {tree}");
    }
}

#[test]
fn j2_a_broken_block_shows_why_and_its_source() {
    let mut runtime = start(&report());
    let error = runtime.state.document.refusal(2).unwrap().clone();
    assert_eq!(error.fault, BlockFault::UnknownField);
    // The refused block is below the first screen.
    runtime.state.document.set_query("end");
    let mut shown = String::new();
    for _ in 0..40 {
        runtime.wheel(450.0, 400.0, -200.0);
        settle(&mut runtime);
        shown = tree(&mut runtime);
        if shown.contains("The end.") {
            break;
        }
    }
    for words in [
        "This block cannot be shown",
        "not expected",
        "\\\"url\\\"",
        "The end.",
    ] {
        assert!(shown.contains(words), "{words}: {shown}");
    }
}

/// `DBL-014`.
#[test]
fn j1_a_chart_takes_the_keyboard_and_keeps_its_viewport_while_scrolled_away() {
    let filler = "A line of text.\n\n".repeat(80);
    let mut runtime = start(&format!("{}{filler}", fence("rune-chart", CHART)));
    focus(&mut runtime, "doc/block/1/plot");
    press(&mut runtime, Key::Text("+".into()));
    let zoomed = runtime
        .state
        .document
        .block::<ChartState>(0)
        .unwrap()
        .plot()
        .viewport();
    let changes = |runtime: &Runtime<App>| {
        let all = runtime.state.events.iter();
        all.filter(|e| matches!(e, DocumentEvent::Block { number: 0 }))
            .count()
    };
    assert_eq!(changes(&runtime), 1, "{:?}", runtime.state.events);
    for _ in 0..30 {
        runtime.wheel(450.0, 400.0, -600.0);
        settle(&mut runtime);
    }
    for _ in 0..30 {
        runtime.wheel(450.0, 400.0, 600.0);
        settle(&mut runtime);
    }
    let after = runtime
        .state
        .document
        .block::<ChartState>(0)
        .unwrap()
        .plot()
        .viewport();
    assert_eq!(after, zoomed);
    assert_eq!(changes(&runtime), 1, "scrolling changes no block");
    // The table gives the values.
    focus(&mut runtime, "doc/block/1/plot");
    press(&mut runtime, Key::Text("t".into()));
    assert!(tree(&mut runtime).contains("column-header"));
}

#[test]
fn dbl012_a_far_block_is_not_built_and_is_reachable_by_keyboard() {
    // One tall paragraph: the document has too few parts for Rune to leave any out.
    let filler = "A line of text.\\\n".repeat(60);
    let mut runtime = start(&format!("{filler}\n{}", fence("rune-chart", CHART)));
    let far = tree(&mut runtime);
    assert!(far.contains("Sales per month"));
    assert!(!far.contains("application"), "{far}");
    for _ in 0..4 {
        press(&mut runtime, Key::Tab);
        if tree(&mut runtime).contains("application") {
            break;
        }
    }
    let near = tree(&mut runtime);
    assert!(near.contains("application"), "{near}");
    press(&mut runtime, Key::Text("+".into()));
    assert!(
        !runtime.state.events.is_empty(),
        "the focus stayed on the chart"
    );
}

#[test]
fn j4_an_application_adds_a_kind_and_refusals_look_the_same() {
    let long = "x".repeat(50);
    let source = format!(
        "{}{}",
        fence("rune-note", "hello"),
        fence("rune-note", &long)
    );
    let mut runtime = start(&source);
    let tree = tree(&mut runtime);
    assert!(
        tree.contains("hello") && tree.contains("cannot be shown"),
        "{tree}"
    );
}

#[test]
fn j5_a_new_version_keeps_the_state_of_unchanged_blocks() {
    let source = report();
    let mut document = state(&source);
    let chart = document.block_mut::<ChartState>(0).unwrap();
    chart.set_table(true);
    let limits = DocumentLimits::default();
    document
        .set_source(format!("A new start.\n\n{source}"), &limits)
        .unwrap();
    assert!(document.block::<ChartState>(0).unwrap().shows_table());
    let changed = source.replacen("Sales per month", "Sales per week", 1);
    document.set_source(changed, &limits).unwrap();
    assert!(!document.block::<ChartState>(0).unwrap().shows_table());
}

#[test]
fn dbl003_more_blocks_than_the_limit_are_refused() {
    let mut document = DocumentState::new("doc");
    let limits = EmbedLimits::default();
    let few = rune_kit_extended::view::document::BlockKinds::new(1)
        .kind("rune-note", |source, _| {
            Ok::<_, BlockError>(source.to_owned())
        });
    document.set_kinds(few);
    let source = fence("rune-note", "a") + &fence("rune-note", "b") + &fence("rune-note", "c");
    document
        .set_source(source, &DocumentLimits::default())
        .unwrap();
    assert_eq!(limits.embeds_per_document, 100);
    assert!(document.refusal(0).is_none());
    assert_eq!(
        document.refusal(1).unwrap().fault,
        BlockFault::Limit("embeds_per_document")
    );
    assert_eq!(document.blocks(), 2, "the third stays code");
}

#[test]
fn dbl001_fences_are_found_wherever_the_markdown_has_them() {
    let note = |body: &str| fence("rune-note", body);
    let cases = [
        note("plain"),
        "~~~rune-note\ntilde\n~~~\n".into(),
        "````rune-note extra\nfour\n````\n".into(),
        "> ```rune-note\n> quoted\n> ```\n".into(),
        "- item\n\n  ```rune-note\n  listed\n  ```\n".into(),
        format!("same\n\n    same\n\n{}", note("same")),
        "```diff\n+a\n```\n\n```mermaid\ngraph TD\n```\n\n```rune-note\nafter\n```\n".into(),
        note("\n\nblank lines first\nand a second line"),
    ];
    for source in cases {
        let mut runtime = start(&source);
        assert_eq!(runtime.state.document.blocks(), 1, "{source}");
        let text = runtime.state.document.block::<String>(0).unwrap().clone();
        let tree = tree(&mut runtime);
        assert!(tree.contains("Note"), "{source}: {tree}");
        assert!(!text.contains('>') && !text.contains("```"), "{text:?}");
    }
    // A fence with no registered language and one without any stay code.
    let other = "```rust\nfn a() {}\n```\n\n```\nrune-note\n```\n";
    assert_eq!(state(other).blocks(), 0);
}

#[test]
fn dbl015_the_search_leaves_out_the_source_of_blocks() {
    let mut document = state(&format!("North is here.\n\n{}", fence("rune-chart", CHART)));
    document.set_query("North");
    assert_eq!(document.matches(), 1);
}

#[test]
fn dbl002_an_unknown_field_is_named_before_a_missing_one() {
    let block = r#"{"schema":"rune-kit-extended/chart","version":1,"title":"T","url":"x"}"#;
    let document = state(&fence("rune-chart", block));
    assert_eq!(document.refusal(0).unwrap().fault, BlockFault::UnknownField);
}

fn rect(runtime: &Runtime<App>, key: &str) -> [f32; 4] {
    runtime
        .presented(key)
        .unwrap_or_else(|| panic!("no {key}"))
        .0
}

fn offset(runtime: &Runtime<App>) -> f64 {
    runtime.scroll_offset_f64("doc").unwrap().1
}

fn middle(runtime: &Runtime<App>, key: &str) -> (f32, f32) {
    let [left, top, width, height] = rect(runtime, key);
    (left + width / 2.0, top + height / 2.0)
}

#[test]
fn dbl017_the_frame_of_a_plan_is_as_high_as_its_rows_up_to_a_bound() {
    let task = |n: usize| {
        format!(r#"{{"id":"t{n}","title":"T","start":"2026-01-05","end":"2026-01-09"}}"#)
    };
    let plan = |count: usize| {
        let tasks: Vec<String> = (0..count).map(task).collect();
        let body = format!(
            r#"{{"schema":"rune-kit-extended/plan","version":1,"title":"P","tasks":[{}]}}"#,
            tasks.join(",")
        );
        start(&fence("rune-plan", &body))
    };
    let (short, long, longer) = (plan(2), plan(40), plan(80));
    let height = |runtime: &Runtime<App>| rect(runtime, "doc/block/1")[3];
    let rows = |runtime: &Runtime<App>| rect(runtime, "doc/block/1/grid")[3];
    assert!(rows(&short) < 100.0, "{}", rows(&short));
    assert_eq!(rows(&long), 360.0);
    assert_eq!(height(&long), height(&longer));
    assert!(height(&short) < height(&long) - 200.0);
}

#[test]
fn dbl018_the_wheel_over_a_block_without_focus_scrolls_the_document() {
    let filler = "A line of text.\n\n".repeat(40);
    for (block, part) in [
        (fence("rune-chart", CHART), "doc/block/1/surface/area"),
        (fence("rune-plan", PLAN), "doc/block/1/axis"),
        (fence("rune-plan", PLAN), "doc/block/1/grid"),
    ] {
        let mut runtime = start(&format!("{block}{filler}"));
        let (mut x, y) = middle(&runtime, part);
        // The left of the grid is the tree of tasks, which has its own wheel handler.
        if part.ends_with("grid") {
            x = rect(&runtime, part)[0] + 40.0;
        }
        runtime.wheel(x, y, -100.0);
        settle(&mut runtime);
        assert!(offset(&runtime) > 0.0, "{part}");
        assert!(runtime.state.events.is_empty(), "{part}");
    }
}

#[test]
fn dbl018_a_drag_in_a_chart_selects_no_text() {
    let mut runtime = start(&format!(
        "Words before the chart.\n\n{}Words after the chart.\n",
        fence("rune-chart", CHART)
    ));
    let drag = |runtime: &mut Runtime<App>, from: (f32, f32), to: (f32, f32)| {
        runtime.pointer_down(from.0, from.1);
        settle(runtime);
        runtime.pointer_move(to.0, to.1);
        settle(runtime);
        runtime.pointer_up(to.0, to.1);
        settle(runtime);
    };
    let (x, y) = middle(&runtime, "doc/block/1/surface/area");
    let [left, top, ..] = rect(&runtime, "doc/block/1");
    // From the plot to the text above and below the block.
    for to in [(left + 2.0, top - 20.0), (left + 300.0, 690.0)] {
        drag(&mut runtime, (x, y), to);
        let selected = runtime.selected_text().unwrap_or_default();
        assert!(selected.is_empty(), "{selected:?}");
    }
    // The same drag from the text does select, so the check above can fail.
    let first = (left + 2.0, top - 20.0);
    drag(&mut runtime, first, (left + 300.0, first.1));
    assert!(!runtime.selected_text().unwrap_or_default().is_empty());
}

#[test]
fn dbl011_of_a_long_refused_block_only_the_start_is_drawn() {
    let body = format!("{}TAIL", "a".repeat(5_000));
    let mut runtime = start(&fence("rune-note", &body));
    let tree = tree(&mut runtime);
    assert!(
        tree.contains("Only the start of the source is shown"),
        "{tree:.300}"
    );
    assert!(tree.contains(&"a".repeat(4_096)));
    assert!(!tree.contains(&"a".repeat(4_097)) && !tree.contains("TAIL"));
}

#[test]
fn dbl005_an_empty_fence_of_a_registered_kind_stays_code() {
    assert_eq!(state("```rune-note\n```\n").blocks(), 0);
    assert_eq!(
        state("```rune-chart\n```\n\n```rune-note\nx\n```\n").blocks(),
        1
    );
}
