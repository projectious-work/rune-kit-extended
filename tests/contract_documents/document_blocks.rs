//! `document-blocks@v1`: `DBL-001` to `DBL-018`.
//!
//! The contract does not say whether blocks are numbered from 0 or from 1; these tests read it as the
//! place in their order from 0, as in all lists of this library.

use rune_kit_extended::model::base::{BlockError, BlockFault};
use rune_kit_extended::model::embed::{ChartBlock, EmbedLimits, PlanBlock};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, el, text};
use rune_kit_extended::view::document::{
    BlockFace, BlockKinds, BlockViews, DocumentEvent, DocumentLimits, DocumentState, DocumentView,
};
use rune_kit_extended::view::embed::{PlanEmbed, embed_kinds, embed_views};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::tokens::DocumentTokens;

use crate::common::{
    copied, drag, drawn, fits, light, page, rest, says, select_text, shows, window,
};
use crate::support;

const CHART: &str = r#"{"schema":"rune-kit-extended/chart","version":1,"title":"Sales by month","x":{"kind":"categories","categories":["Jan","Feb","Mar"]},"y":{"kind":"linear"},"series":[{"id":"a","title":"North","mark":"line","values":[1,2,3]}]}"#;

const PLAN: &str = r#"{"schema":"rune-kit-extended/plan","version":1,"title":"House","tasks":[{"id":"g","title":"Shell","group":true},{"id":"a","title":"Walls","parent":"g","progress":0.5,"start":"2026-01-05","end":"2026-01-09"},{"id":"m","title":"Done","milestone":"2026-01-10"}],"dependencies":[{"id":"d","from":"a","to":"m","kind":"finish_start","lag_days":1}]}"#;

fn chart(source: &str) -> Result<ChartBlock, BlockError> {
    ChartBlock::read(source, &EmbedLimits::default())
}

fn plan(source: &str) -> Result<PlanBlock, BlockError> {
    PlanBlock::read(source, &EmbedLimits::default())
}

fn fault<T>(result: Result<T, BlockError>) -> BlockFault {
    match result {
        Err(error) => error.fault,
        Ok(_) => panic!("nothing was refused"),
    }
}

// --- Reading ---

/// `DBL-002`: the objects of `schemas` are read, with what they hold.
#[test]
fn dbl002_a_chart_and_a_plan_are_read() {
    let found = chart(CHART).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.title, "Sales by month");
    assert_eq!(found.spec.all_series().len(), 1);
    let found = plan(PLAN).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.title, "House");
    assert_eq!(found.plan.tasks().len(), 3);
}

/// `DBL-002`: every kind of axis, mark and reference of `schemas.chart` is read.
#[test]
fn dbl002_each_kind_of_axis_and_mark_is_read() {
    for mark in ["line", "step", "area", "bars", "points"] {
        let source = CHART.replace(
            r#""mark":"line""#,
            &format!(r#""mark":"{mark}","bridged":true"#),
        );
        assert!(chart(&source).is_ok(), "{mark}");
    }
    let points = |kind: &str, x: [&str; 2]| {
        let [a, b] = x;
        format!(
            r#"{{"schema":"rune-kit-extended/chart","version":1,"title":"T","x":{{"title":"X","kind":"{kind}"}},"y":{{"kind":"linear"}},"series":[{{"id":"a","title":"A","mark":"line","points":[[{a},1],[{b},null]]}}],"references":[{{"id":"r","label":"R","along":"x","from":{a},"to":{b}}},{{"id":"s","label":"S","along":"y","from":0,"to":1}}]}}"#
        )
    };
    for source in [
        points("linear", ["1", "2"]),
        points("log", ["1", "2"]),
        points("time", [r#""2026-01-01""#, r#""2026-01-02""#]),
    ] {
        assert!(chart(&source).is_ok(), "{source}");
    }
}

/// `DBL-002`, J2: unknown and repeated fields, another schema and another version are refused.
#[test]
fn dbl002_what_the_schema_does_not_say_is_refused() {
    let unknown = CHART.replace(r#""title":"North""#, r#""title":"North","colour":"red""#);
    assert_eq!(fault(chart(&unknown)), BlockFault::UnknownField);
    let repeated = CHART.replace(r#""version":1"#, r#""version":1,"version":1"#);
    assert_eq!(fault(chart(&repeated)), BlockFault::RepeatedField);
    let twice = CHART.replace(r#""id":"a""#, r#""id":"a","id":"b""#);
    assert_eq!(fault(chart(&twice)), BlockFault::RepeatedField);
    assert_eq!(fault(chart(PLAN)), BlockFault::OtherSchema);
    assert_eq!(fault(plan(CHART)), BlockFault::OtherSchema);
    let next = CHART.replace(r#""version":1"#, r#""version":2"#);
    assert_eq!(fault(chart(&next)), BlockFault::UnsupportedVersion);
    assert_eq!(fault(chart("not json")), BlockFault::NotJson);
}

/// `DBL-002`: a field that the schema needs, another type and a value outside of its range are refused.
#[test]
fn dbl002_missing_and_wrong_values_are_refused() {
    let no_title = CHART.replace(r#""title":"Sales by month","#, "");
    assert_eq!(fault(chart(&no_title)), BlockFault::MissingField);
    let number = CHART.replace(r#""Sales by month""#, "7");
    assert_eq!(fault(chart(&number)), BlockFault::WrongKind);
    for bad in [
        CHART.replace(r#""mark":"line""#, r#""mark":"pie""#),
        CHART.replace("[1,2,3]", "[1,2]"),
        CHART.replace(r#""kind":"categories","#, r#""kind":"linear","#),
    ] {
        assert!(chart(&bad).is_err(), "{bad}");
    }
    for bad in [
        PLAN.replace("0.5", "1.5"),
        PLAN.replace(r#""lag_days":1"#, r#""lag_days":3651"#),
        PLAN.replace(r#""lag_days":1"#, r#""lag_days":0.5"#),
        PLAN.replace("2026-01-05", "2026-02-30"),
        PLAN.replace(
            r#""group":true"#,
            r#""group":true,"milestone":"2026-01-01""#,
        ),
    ] {
        assert!(plan(&bad).is_err(), "{bad}");
    }
    let lag = PLAN.replace(r#""lag_days":1"#, r#""lag_days":3650"#);
    assert!(plan(&lag).is_ok(), "3650 days are allowed");
}

/// `DBL-002`: an unknown field is the reason before a missing one; `schema` and `version` come first.
#[test]
fn dbl002_an_unknown_field_is_named_before_a_missing_one() {
    let both = CHART.replace(r#""title":"Sales by month""#, r#""name":"Sales by month""#);
    assert_eq!(fault(chart(&both)), BlockFault::UnknownField);
    let no_schema = CHART.replace(r#""schema":"rune-kit-extended/chart","#, r#""other":1,"#);
    assert_eq!(fault(chart(&no_schema)), BlockFault::MissingField);
    let no_version = CHART.replace(r#""version":1,"#, r#""other":1,"#);
    assert_eq!(fault(chart(&no_version)), BlockFault::MissingField);
}

/// `DBL-003`, J3: a block of exactly `embed_bytes` is read, one more byte is refused.
#[test]
fn dbl003_a_block_above_embed_bytes_is_refused() {
    let limits = EmbedLimits::default();
    assert_eq!(limits.embed_bytes, 262_144);
    let full = format!("{CHART}{}", " ".repeat(limits.embed_bytes - CHART.len()));
    assert!(chart(&full).is_ok());
    let error = chart(&format!("{full} ")).expect_err("it is refused");
    assert_eq!(error.fault, BlockFault::Limit("embed_bytes"));
    assert_eq!(error.code(), "limit_exceeded");
}

/// `DBL-003`, J3: the default of `embed_depth` is 16 and the one of `embed_items` 50,000. The chart is an
/// object with a list of objects with a list: more than 2 deep. 60,000 values are more than 50,000 items.
#[test]
fn dbl003_depth_and_items_are_limited() {
    let mut limits = EmbedLimits::default();
    assert_eq!((limits.embed_depth, limits.embed_items), (16, 50_000));
    let many = format!("[{}1]", "1,".repeat(59_999));
    let source = CHART.replace("[1,2,3]", &many);
    assert_eq!(fault(chart(&source)), BlockFault::Limit("embed_items"));
    limits.embed_depth = 2;
    let found = ChartBlock::read(CHART, &limits);
    assert_eq!(fault(found), BlockFault::Limit("embed_depth"));
    limits.embed_depth = 4;
    assert!(ChartBlock::read(CHART, &limits).is_ok(), "it is 4 deep");
}

/// `DBL-003`, J3: a block with exactly `embed_items` items is read, one with more is refused. The contract does not say
/// what else than values counts, so the test looks for the count of the chart first. One more month is one more value
/// in two lists.
#[test]
fn dbl003_a_block_at_embed_items_is_read() {
    let read = |source: &str, items: usize| {
        let mut limits = EmbedLimits::default();
        limits.embed_items = items;
        ChartBlock::read(source, &limits)
    };
    let full = (1..1_000).find(|items| read(CHART, *items).is_ok());
    let full = full.expect("the chart has less than 1,000 items");
    assert!(full >= 3, "at least its three values count");
    assert_eq!(
        fault(read(CHART, full - 1)),
        BlockFault::Limit("embed_items")
    );
    let longer = CHART
        .replace(r#""Mar""#, r#""Mar","Apr""#)
        .replace("[1,2,3]", "[1,2,3,4]");
    assert_eq!(fault(read(&longer, full)), BlockFault::Limit("embed_items"));
    assert!(read(&longer, full + 2).is_ok());
}

/// `DBL-003`, J3: a text of nothing but opened brackets ends with a refusal and not with a stop.
#[test]
fn dbl003_endless_nesting_is_refused() {
    let deep = "[".repeat(200_000);
    let source = CHART.replace("[1,2,3]", &deep);
    assert!(matches!(
        fault(chart(&source)),
        BlockFault::Limit(_) | BlockFault::WrongKind
    ));
}

/// J3, security of `document-blocks`: a plan over more than `plan_days` days is refused. The 3,660 days
/// from 2026-01-01 end at 2036-01-09: ten years have 3,652 days with the leap days of 2028 and 2032.
#[test]
fn dbl003_a_plan_over_too_many_days_is_refused() {
    assert_eq!(EmbedLimits::default().plan_days, 3_660);
    let source = |end: &str| {
        format!(
            r#"{{"schema":"rune-kit-extended/plan","version":1,"title":"T","tasks":[{{"id":"a","title":"A","start":"2026-01-01","end":"{end}"}}]}}"#
        )
    };
    assert!(plan(&source("2036-01-09")).is_ok());
    let found = plan(&source("2036-01-10"));
    assert_eq!(fault(found), BlockFault::Limit("plan_days"));
    let found = plan(&source("9999-01-01"));
    assert_eq!(fault(found), BlockFault::Limit("plan_days"));
}

/// `DBL-004`: each reason has its code.
#[test]
fn dbl004_each_reason_has_its_code() {
    for (fault, code) in [
        (BlockFault::NotJson, "invalid_block"),
        (BlockFault::UnknownField, "invalid_block"),
        (BlockFault::RepeatedField, "invalid_block"),
        (BlockFault::MissingField, "invalid_block"),
        (BlockFault::WrongKind, "invalid_block"),
        (BlockFault::BadValue, "invalid_block"),
        (BlockFault::OtherSchema, "invalid_block"),
        (BlockFault::UnsupportedVersion, "unsupported_version"),
        (BlockFault::Limit("embed_items"), "limit_exceeded"),
    ] {
        assert_eq!(BlockError::new(fault, "", 0).code(), code);
    }
}

/// `DBL-004`, J2: a refusal has the path of schema fields and the offset, and no text of the block. The
/// path of an error of syntax is empty.
#[test]
fn dbl004_a_refusal_names_the_place_and_no_text() {
    let source = CHART.replace(r#""mark":"line""#, r#""mark":"topsecret""#);
    let error = chart(&source).expect_err("it is refused");
    assert!(error.path.contains("series"), "{}", error.path);
    assert!(error.path.contains("mark"), "{}", error.path);
    let mark = source.find(r#""mark""#).expect("it is there");
    assert!(
        (mark..=mark + r#""mark":"topsecret""#.len()).contains(&error.offset),
        "{} is at the field from {mark}",
        error.offset
    );
    let unknown = CHART.replace(r#""title":"North""#, r#""title":"North","topsecret":1"#);
    let field = chart(&unknown).expect_err("it is refused");
    for error in [&error, &field] {
        assert!(!format!("{error} {error:?}").contains("topsecret"));
    }
    let broken = CHART.replace("[1,2,3]", "[1,2,topsecret]");
    let error = chart(&broken).expect_err("it is refused");
    assert_eq!(error.fault, BlockFault::NotJson);
    assert_eq!(error.path, "");
    assert!(!format!("{error} {error:?}").contains("topsecret"));
}

// --- In a document ---

/// A kind of the application: a note that can be pressed.
#[derive(Clone)]
struct Note {
    words: String,
    pressed: usize,
}

struct Host {
    doc: DocumentState,
    numbers: Vec<usize>,
}

fn get(s: &Host) -> &DocumentState {
    &s.doc
}

fn get_mut(s: &mut Host) -> &mut DocumentState {
    &mut s.doc
}

/// The reader gets two texts; which of them is the source of the block is not in the contract. The
/// notes of these tests begin with "note".
fn read_note(one: &str, other: &str) -> Result<Note, BlockError> {
    let words = [one, other]
        .into_iter()
        .find(|t| t.starts_with("note"))
        .ok_or_else(|| BlockError::new(BlockFault::BadValue, "", 0))?;
    Ok(Note {
        words: words.trim().to_owned(),
        pressed: 0,
    })
}

thread_local! {
    /// How often the body of a note was built.
    static BODIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn note_views() -> BlockViews<Host> {
    embed_views(get, get_mut).draw::<Note>("rune-note", |place, _| {
        let (get_mut, changed) = (place.get_mut.clone(), place.changed.clone());
        let words = place.content.words.clone();
        let pressed = place.content.pressed;
        let key = format!("{}/press", place.key);
        BlockFace {
            caption: format!("Caption of {words}"),
            summary: format!("Summary of {words}"),
            focus: None,
            height: Some(40.0),
            body: Box::new(move || {
                BODIES.with(|b| b.set(b.get() + 1));
                el().role("button")
                    .label(format!("Pressed {pressed} times {words}"))
                    .w(200.0)
                    .h(30.0)
                    .key(key)
                    .on_press(move |s: &mut Host, tx: &mut rune_kit_extended::rune::Tx| {
                        get_mut(s).pressed += 1;
                        changed(s, tx);
                    })
            }),
        }
    })
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let view = DocumentView::new()
        .blocks(note_views())
        .on_event(|s: &mut Host, event, _| {
            if let DocumentEvent::Block { number } = event {
                s.numbers.push(number);
            }
        });
    page(vec![rest(view.build(&s.doc, &light()))])
}

fn kinds() -> BlockKinds {
    embed_kinds(EmbedLimits::default()).kind("rune-note", read_note)
}

fn document(source: &str) -> DocumentState {
    let mut doc = DocumentState::new("doc");
    doc.set_kinds(kinds());
    doc.set_source(source, &DocumentLimits::default())
        .expect("the source is within the limits");
    doc
}

fn open(source: &str) -> Runtime<Host> {
    let host = Host {
        doc: document(source),
        numbers: Vec::new(),
    };
    window(host, view)
}

fn fence(kind: &str, source: &str) -> String {
    format!("```{kind}\n{source}\n```\n\n")
}

fn filler(count: usize) -> String {
    (0..count).fold(String::new(), |all, n| all + &format!("Filler {n}.\n\n"))
}

fn words() -> Messages {
    light().ext::<Messages>().into_owned()
}

/// `DBL-001`: blocks are read when the source or the kinds are set, before anything is drawn.
#[test]
fn dbl001_blocks_are_read_when_source_or_kinds_are_set() {
    let source = fence("rune-chart", "{}") + &fence("rune-plan", PLAN);
    let doc = document(&source);
    assert_eq!(doc.blocks(), 2);
    assert!(doc.refusal(0).is_some());
    assert!(doc.refusal(1).is_none());
    assert!(
        doc.block::<PlanEmbed>(1)
            .is_some_and(|p| p.title == "House")
    );
    let mut doc = DocumentState::new("doc");
    doc.set_source(source, &DocumentLimits::default()).unwrap();
    assert_eq!(doc.blocks(), 0, "without kinds every block is code");
    doc.set_kinds(kinds());
    assert_eq!(doc.blocks(), 2);
}

/// `DBL-001`, J5: a new version of the source keeps the state of each block whose kind and text are
/// unchanged, also at another place, and no other one.
#[test]
fn dbl001_an_unchanged_block_keeps_its_state() {
    let (a, b) = (fence("rune-note", "note a"), fence("rune-note", "note b"));
    let mut doc = document(&format!("{a}{b}"));
    doc.block_mut::<Note>(0).unwrap().pressed = 5;
    doc.block_mut::<Note>(1).unwrap().pressed = 7;
    let c = fence("rune-note", "note c");
    let source = format!("New text.\n\n{c}{b}Appended.");
    doc.set_source(source, &DocumentLimits::default()).unwrap();
    assert_eq!(doc.block::<Note>(0).unwrap().pressed, 0);
    assert_eq!(doc.block::<Note>(1).unwrap().pressed, 7);
}

/// `DBL-003`: with room for 2 of 5 blocks, as many again are refused with that reason and the last stays
/// code.
#[test]
fn dbl003_too_many_blocks_are_refused_and_then_stay_code() {
    let mut doc = DocumentState::new("doc");
    doc.set_kinds(BlockKinds::new(2).kind("rune-note", read_note));
    let source: String = (1..=5)
        .map(|n| fence("rune-note", &format!("note {n}")))
        .collect();
    doc.set_source(source, &DocumentLimits::default()).unwrap();
    for number in [0, 1] {
        assert!(doc.block::<Note>(number).is_some());
    }
    for number in [2, 3] {
        let error = doc.refusal(number).expect("it is refused");
        assert_eq!(error.fault, BlockFault::Limit("embeds_per_document"));
    }
    assert!(doc.refusal(4).is_none() && doc.block::<Note>(4).is_none());
    assert_eq!(EmbedLimits::default().embeds_per_document, 100);
    let rt = window(
        Host {
            doc,
            numbers: Vec::new(),
        },
        view,
    );
    assert!(drawn(&rt).iter().any(|t| t.trim() == "note 5"));
}

/// `DBL-005`, J4: a kind of the application is drawn in the frame, its refusal looks like the others, and
/// an empty fence stays code.
#[test]
fn dbl005_an_application_registers_its_own_kind() {
    let source = fence("rune-note", "note one")
        + &fence("rune-note", "something else")
        + "```rune-note\n```\n";
    let mut rt = open(&source);
    assert_eq!(rt.state.doc.blocks(), 2);
    assert!(shows(&rt, "Caption of note one"));
    assert!(shows(&rt, "Summary of note one"));
    assert!(support::has(&mut rt, "Pressed 0 times note one"));
    assert!(rt.state.doc.refusal(1).is_some());
    assert!(says(&mut rt, &words().block_bad_value));
    assert!(shows(&rt, "something else"));
}

/// `DBL-010`, J1: a chart and a plan have a caption and a summary; the plan is a tree grid, and the chart
/// is reached by keyboard and has a table.
#[test]
fn dbl010_drawn_blocks_have_caption_summary_and_values() {
    let mut rt = open(&fence("rune-plan", PLAN));
    assert!(shows(&rt, "House"));
    assert!(rt.elements().iter().any(|e| e.role == "treegrid"));
    assert!(
        support::nodes(&mut rt)
            .iter()
            .any(|n| n["name"].as_str().is_some_and(|n| n.contains("Walls")))
    );
    let mut rt = open(&(fence("rune-chart", CHART) + "The text after it."));
    assert!(shows(&rt, "Sales by month"));
    assert!(shows(&rt, "North") || support::has(&mut rt, "North"));
    let m = words();
    let table = support::nodes(&mut rt).into_iter().find_map(|n| {
        let name = n["name"].as_str()?.to_owned();
        (fits(&m.chart_table, &name) && n["role"] == "button").then_some(name)
    });
    let table = table.expect("a button leads to the table");
    rt.click_by_role("button", &table);
    support::settle(&mut rt);
    let all: Vec<&str> = vec!["Jan", "Feb", "Mar"];
    assert!(
        rt.elements()
            .iter()
            .any(|e| matches!(e.role, "table" | "grid"))
    );
    for month in all {
        assert!(shows(&rt, month), "{month} stands in the table");
    }
    assert!(shows(&rt, "The text after it."));
}

/// `DBL-011`, J2: a refused block shows the reason in words and its source, which can be selected; the text
/// after it reads on.
#[test]
fn dbl011_a_refused_block_shows_reason_and_source() {
    let bad = CHART.replace(r#""title":"North""#, r#""title":"North","colour":"red""#);
    let mut rt = open(&(fence("rune-chart", &bad) + "The text after it."));
    assert!(says(&mut rt, &words().block_unknown_field));
    assert!(shows(&rt, "colour"));
    assert!(shows(&rt, "The text after it."));
    assert!(!says(&mut rt, &words().block_shortened));
    select_text(&mut rt, "colour");
    assert!(copied(&mut rt).contains("colour"));
}

/// `DBL-011`: of a longer source the first 4,096 bytes show, then a note.
#[test]
fn dbl011_a_long_source_is_shortened_with_a_note() {
    let long = |size: usize| {
        let head = "{\"wrong\":\"";
        let lines = "line of text\\n\n".repeat(size / 14 + 1);
        format!("{head}{}", &lines[..size - head.len()])
    };
    let note = words().block_shortened;
    let source = format!("{}END", long(4_093));
    let mut rt = open(&fence("rune-chart", &source));
    assert!(drawn(&rt).iter().any(|t| t.contains("END")));
    assert!(!says(&mut rt, &note));
    let source = format!("{}END", long(4_096));
    let mut rt = open(&fence("rune-chart", &source));
    assert!(!shows(&rt, "END"));
    assert!(says(&mut rt, &note));
}

/// `DBL-012`: a block far from the view builds only its caption and summary, no body; near the view it
/// builds it.
#[test]
fn dbl012_a_far_block_builds_no_body() {
    BODIES.with(|b| b.set(0));
    let source = format!("{}{}", filler(300), fence("rune-note", "note far"));
    let mut rt = open(&source);
    assert_eq!(BODIES.with(std::cell::Cell::get), 0);
    assert!(!support::has(&mut rt, "Pressed 0 times note far"));
    for _ in 0..40 {
        rt.wheel(500.0, 300.0, -2_000.0);
        support::settle(&mut rt);
    }
    assert!(support::has(&mut rt, "Pressed 0 times note far"));
}

/// `DBL-012`, J1: a chart far away stays reachable by keyboard: Tab comes to it, and then it shows.
#[test]
fn dbl012_a_far_chart_is_reached_by_keyboard() {
    let source = format!("{}{}", filler(100), fence("rune-chart", CHART));
    let mut rt = open(&source);
    assert!(!drawn(&rt).iter().any(|t| t == "Jan"));
    for _ in 0..3 {
        support::press(&mut rt, Key::Tab);
        support::settle(&mut rt);
        if drawn(&rt).iter().any(|t| t == "Jan") {
            break;
        }
    }
    assert!(!support::focused(&rt).is_empty());
    let shown = rt
        .elements()
        .into_iter()
        .any(|e| e.text.as_deref() == Some("Sales by month") && e.visible[3] > 1.0);
    assert!(shown, "the chart came into view");
}

/// `DBL-012`: a far refused block and a far block of an application without a focus have no tab stop of
/// their own: with these only, Tab finds nothing in the document that a document of text would not have.
#[test]
fn dbl012_far_blocks_without_a_focus_have_no_tab_stop() {
    let stops = |source: &str| {
        let mut rt = open(source);
        let mut all = Vec::new();
        for _ in 0..4 {
            support::press(&mut rt, Key::Tab);
            all.push(support::focused(&rt));
        }
        all
    };
    let text = filler(300);
    let blocks = fence("rune-note", "note far") + &fence("rune-chart", "{}");
    assert_eq!(stops(&format!("{text}{blocks}")), stops(&text));
}

/// `DBL-013`, `DBL-014`, J1: the state of a block belongs to the document: a fold of the plan is reported
/// once with the number of the block, and is there after the view went away and came back.
#[test]
fn dbl013_the_state_of_a_block_outlives_scrolling() {
    let source = format!(
        "{}{}{}",
        fence("rune-note", "note"),
        fence("rune-plan", PLAN),
        filler(300)
    );
    let mut rt = open(&source);
    let group = rune_kit_extended::model::base::Id::new("g");
    let before = rt.state.doc.block::<PlanEmbed>(1).unwrap();
    assert!(!before.gantt.is_folded(&group));
    focus_plan(&mut rt);
    support::press(&mut rt, Key::Home);
    rt.state.numbers.clear();
    support::press(&mut rt, Key::Left);
    let folded = |rt: &Runtime<Host>| {
        let plan = rt.state.doc.block::<PlanEmbed>(1).unwrap();
        plan.gantt.is_folded(&group)
    };
    assert!(folded(&rt), "Left folds the group");
    assert_eq!(rt.state.numbers, [1], "one event with the number");
    for by in [-3_000.0, 3_000.0] {
        for _ in 0..5 {
            rt.wheel(500.0, 690.0, by);
            support::settle(&mut rt);
        }
        assert!(folded(&rt));
    }
    assert!(!shows(&rt, "Walls"), "the plan is drawn as it was left");
}

/// What the chart shows, with the places from its caption on, while nothing has the focus.
fn chart_look(rt: &mut Runtime<Host>) -> Vec<String> {
    rt.update(|_, tx| tx.blur());
    support::settle(rt);
    let all = rt.elements();
    let top = |words: &str| {
        let found = all.iter().find(|e| e.text.as_deref() == Some(words));
        found.unwrap_or_else(|| panic!("{words} is drawn")).rect[1]
    };
    let (start, end) = (top("Sales by month"), top("Filler 0."));
    let inside = all
        .iter()
        .filter(|e| !e.exiting && e.rect[1] >= start && e.rect[1] < end);
    inside
        .filter_map(|e| {
            let text = e.text.as_deref()?;
            let [left, top, width, _] = e.visible;
            Some(format!("{text} {left:.0} {:.0} {width:.0}", top - start))
        })
        .collect()
}

/// `DBL-013`, J1: the user zooms a chart with the keyboard, scrolls far away and back: the part is as left. `+` zooms
/// (`core-charts@v2`, `keys`).
#[test]
fn dbl013_the_part_of_a_chart_outlives_scrolling() {
    let source = format!("{}{}", fence("rune-chart", CHART), filler(300));
    let mut rt = open(&source);
    let before = chart_look(&mut rt);
    for _ in 0..20 {
        support::press(&mut rt, Key::Tab);
        if support::focused(&rt).ends_with("/plot") {
            break;
        }
    }
    assert!(support::focused(&rt).ends_with("/plot"));
    support::type_text(&mut rt, "+++");
    let zoomed = chart_look(&mut rt);
    assert_ne!(zoomed, before, "the chart shows another part");
    for by in [-3_000.0, 3_000.0] {
        for _ in 0..5 {
            rt.wheel(500.0, 690.0, by);
            support::settle(&mut rt);
        }
        let is_there = drawn(&rt).iter().any(|t| t == "Filler 0.");
        assert_eq!(is_there, by > 0.0, "far away, then back");
    }
    assert_eq!(chart_look(&mut rt), zoomed);
}

/// Presses Tab until the focus is in the tree grid of the plan.
fn focus_plan(rt: &mut Runtime<Host>) {
    for _ in 0..20 {
        support::press(rt, Key::Tab);
        let all = rt.elements();
        let mut at = all.iter().position(|e| e.focused);
        while let Some(index) = at {
            if all[index].role == "treegrid" {
                return;
            }
            at = all[index].parent;
        }
    }
    panic!("Tab does not reach the plan");
}

/// `DBL-014`, `DBL-005`: an action on a block of the application gives one event with its number.
#[test]
fn dbl014_an_action_gives_one_event_with_the_number() {
    let source = fence("rune-note", "note a") + &fence("rune-note", "note b");
    let mut rt = open(&source);
    rt.click_by_role("button", "Pressed 0 times note b");
    support::settle(&mut rt);
    assert_eq!(rt.state.numbers, [1]);
    assert_eq!(rt.state.doc.block::<Note>(1).unwrap().pressed, 1);
    assert_eq!(rt.state.doc.block::<Note>(0).unwrap().pressed, 0);
    assert!(support::has(&mut rt, "Pressed 1 times note b"));
}

/// `DBL-015`: the search leaves out the source, the caption, the summary and the content of a block.
#[test]
fn dbl015_the_search_leaves_out_blocks() {
    let source = format!("The House is big.\n\n{}", fence("rune-plan", PLAN));
    let mut doc = document(&source);
    for (query, count) in [("House", 1), ("Walls", 0), ("schema", 0)] {
        doc.set_query(query);
        assert_eq!(doc.matches(), count, "{query}");
    }
}

/// `DBL-016`: an input for a block that is no longer in the source changes nothing that is shown.
#[test]
fn dbl016_an_input_for_a_block_that_is_gone_changes_nothing() {
    type Late = std::rc::Rc<dyn Fn(&mut Host)>;
    thread_local! {
        static LATE: std::cell::RefCell<Option<Late>> = const { std::cell::RefCell::new(None) };
    }
    fn holding(s: &Host, _: &mut Cx<Host>) -> El {
        let blocks = BlockViews::new(get, get_mut).draw::<Note>("rune-note", |place, _| {
            let get_mut = place.get_mut.clone();
            LATE.with(|late| {
                let mut late = late.borrow_mut();
                if late.is_none() {
                    *late = Some(std::rc::Rc::new(move |s: &mut Host| {
                        get_mut(s).pressed += 1
                    }));
                }
            });
            let words = format!("{} {}", place.content.words, place.content.pressed);
            BlockFace {
                caption: words.clone(),
                summary: String::from("summary"),
                focus: None,
                height: None,
                body: Box::new(move || text(words)),
            }
        });
        let view: DocumentView<Host> = DocumentView::new().blocks(blocks);
        page(vec![rest(view.build(&s.doc, &light()))])
    }
    let host = Host {
        doc: document(&fence("rune-note", "note a")),
        numbers: Vec::new(),
    };
    let mut rt = window(host, holding);
    let limits = DocumentLimits::default();
    rt.state
        .doc
        .set_source(fence("rune-note", "note b"), &limits)
        .unwrap();
    support::settle(&mut rt);
    let before = drawn(&rt);
    let late = LATE
        .with(|late| late.borrow().clone())
        .expect("it was drawn");
    for _ in 0..100 {
        late(&mut rt.state);
    }
    support::settle(&mut rt);
    assert_eq!(drawn(&rt), before);
    assert_eq!(rt.state.doc.block::<Note>(0).unwrap().pressed, 0);
}

thread_local! {
    /// How many states of `Counted` there are.
    static COUNTED: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
}

/// The state of a block that counts how many of it there are.
struct Counted(usize);

impl Counted {
    fn new(pressed: usize) -> Self {
        COUNTED.with(|count| count.set(count.get() + 1));
        Self(pressed)
    }
}

impl Clone for Counted {
    fn clone(&self) -> Self {
        Self::new(self.0)
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        // The count may be gone at the end of the thread.
        let _ = COUNTED.try_with(|count| count.set(count.get() - 1));
    }
}

/// `DBL-016`: for inputs to forty blocks that are gone at most one state of their type is kept.
#[test]
fn dbl016_late_inputs_keep_at_most_one_state() {
    type Late = Box<dyn Fn(&mut Host)>;
    thread_local! {
        static LATE: std::cell::RefCell<Vec<Late>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    fn holding(s: &Host, _: &mut Cx<Host>) -> El {
        let blocks = BlockViews::new(get, get_mut).draw::<Counted>("rune-count", |place, _| {
            let get_mut = place.get_mut.clone();
            LATE.with(|late| {
                let input: Late = Box::new(move |s: &mut Host| get_mut(s).0 += 1);
                late.borrow_mut().push(input);
            });
            BlockFace {
                caption: String::from("caption"),
                summary: String::from("summary"),
                focus: None,
                height: None,
                body: Box::new(|| text("body")),
            }
        });
        let view: DocumentView<Host> = DocumentView::new().blocks(blocks);
        page(vec![rest(view.build(&s.doc, &light()))])
    }
    let mut doc = DocumentState::new("doc");
    doc.set_kinds(BlockKinds::new(100).kind("rune-count", |_, _| Ok(Counted::new(0))));
    let limits = DocumentLimits::default();
    let source: String = (0..40)
        .map(|n| fence("rune-count", &format!("count {n}")))
        .collect();
    doc.set_source(source, &limits).unwrap();
    let numbers = Vec::new();
    let mut rt = window(Host { doc, numbers }, holding);
    rt.state.doc.set_source("No block.", &limits).unwrap();
    support::settle(&mut rt);
    let late = LATE.with(std::cell::RefCell::take);
    assert!(late.len() > 1, "several blocks were drawn");
    let before = COUNTED.with(std::cell::Cell::get);
    for input in &late {
        input(&mut rt.state);
    }
    support::settle(&mut rt);
    let after = COUNTED.with(std::cell::Cell::get);
    assert!(after <= before + 1, "{before} states became {after}");
    assert!(shows(&rt, "No block.") && !shows(&rt, "caption"));
}

/// `DBL-017`: the rows of a plan take at most `embed_height`, and a plan with fewer rows takes less.
#[test]
fn dbl017_a_plan_is_as_high_as_its_rows_up_to_a_limit() {
    let tokens = light().ext::<DocumentTokens>().into_owned();
    let height = |rows: usize| {
        let tasks: Vec<String> = (0..rows)
            .map(|n| format!(r#"{{"id":"t{n}","title":"T{n}","milestone":"2026-01-10"}}"#))
            .collect();
        let source = format!(
            r#"{{"schema":"rune-kit-extended/plan","version":1,"title":"P","tasks":[{}]}}"#,
            tasks.join(",")
        );
        let rt = open(&(fence("rune-plan", &source) + "After it."));
        let all = rt.elements();
        let after = all.iter().find(|e| e.text.as_deref() == Some("After it."));
        let grid = all.iter().find(|e| e.role == "treegrid").expect("a grid");
        (grid.rect[3], after.map(|e| e.rect[1]))
    };
    let (two, after_two) = height(2);
    let (six, after_six) = height(6);
    let (many, _) = height(200);
    assert!(two < six, "{two} is less than {six}");
    assert!(after_two < after_six, "the frame is as high as its content");
    assert!(many <= tokens.embed_height + 1.0, "{many} high");
}

/// `DBL-018`: over a chart without the focus the wheel scrolls the document, and a drag in the chart
/// selects no text of the document.
#[test]
fn dbl018_the_wheel_scrolls_the_document_and_a_drag_selects_nothing() {
    let source = format!("Before.\n\n{}{}", fence("rune-chart", CHART), filler(200));
    let mut rt = open(&source);
    let caption = |rt: &Runtime<Host>| {
        let all = rt.elements();
        let found = all
            .iter()
            .find(|e| e.text.as_deref() == Some("Sales by month"));
        found.map_or(f32::MIN, |e| e.rect[1])
    };
    let top = caption(&rt);
    let at = (500.0, top + 150.0);
    drag(&mut rt, at, (560.0, top + 170.0));
    assert!(
        rt.text_selection()
            .is_none_or(|(_, range)| range.is_empty())
    );
    let mut rt = open(&source);
    rt.pointer_move(at.0, at.1);
    rt.wheel(at.0, at.1, -100.0);
    support::settle(&mut rt);
    assert!(
        (caption(&rt) - top).abs() > 20.0,
        "the document moved under the wheel"
    );
}
