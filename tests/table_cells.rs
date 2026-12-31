//! Blocks of cells, formats, titles above columns and pinned rows (`range-entry`, `grid-formats`,
//! `chart-from-cells`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "data-grid")]

#[path = "support/table.rs"]
#[allow(dead_code, reason = "each test uses a part of it")]
mod support;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    CellBlock, CellChange, CellValue, ColumnView, Filter, FormatRule, FormatStyle, Mark, ViewConfig,
};
use rune_kit_extended::rune::{ClipboardContent, Color, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{ColumnGroup, DataGridEvent, DataGridState, PINNED_ROWS};
use rune_kit_extended::view::tokens::GridFormatTokens;
use support::*;

fn blocks() -> App {
    app(DataGridState::with_blocks)
}

fn block(from: (&str, &str), to: (&str, &str)) -> CellBlock {
    let cell = |(row, column): (&str, &str)| (Id::new(row), Id::new(column));
    CellBlock {
        from: cell(from),
        to: cell(to),
    }
}

fn select(rt: &mut Runtime<App>, from: (&str, &str), to: (&str, &str)) {
    click(rt, &format!("r/0/{}/{}", from.0, from.1));
    assert!(rt.state.grid.select_block(&block(from, to)));
    settle(rt);
    events(rt);
}

/// The changes of the only proposal, each as row, column and value.
fn proposed(rt: &mut Runtime<App>) -> Vec<String> {
    let edits = events(rt).into_iter().filter_map(|event| match event {
        DataGridEvent::Edited(changes) => Some(changes),
        _ => None,
    });
    let edits: Vec<Vec<CellChange>> = edits.collect();
    assert!(edits.len() <= 1, "one proposal for one step");
    let line = |c: &CellChange| format!("{}{}={}", c.row, c.column, c.after);
    edits
        .first()
        .map_or(Vec::new(), |all| all.iter().map(line).collect())
}

#[test]
fn rge010_shift_and_the_arrow_keys_select_a_block() {
    let mut rt = run(blocks());
    click(&mut rt, "r/0/b/c0");
    events(&mut rt);
    press(&mut rt, Key::Right, shift());
    press(&mut rt, Key::Down, shift());
    let wanted = block(("b", "c0"), ("c", "c1"));
    assert_eq!(rt.state.grid.block(), Some(wanted.clone()));
    assert_eq!(
        events(&mut rt).last(),
        Some(&DataGridEvent::BlockChanged(wanted))
    );
    assert!(says(&mut rt, "2 × 2 cells"));
    press(&mut rt, Key::Down, PLAIN);
    assert_eq!(rt.state.grid.block(), Some(block(("c", "c0"), ("c", "c0"))));
    press(&mut rt, Key::Command('a'), command());
    assert_eq!(rt.state.grid.block(), Some(block(("a", "c0"), ("f", "c2"))));
    press(&mut rt, Key::Escape, PLAIN);
    assert_eq!(rt.state.grid.block(), Some(block(("a", "c0"), ("a", "c0"))));
}

fn middle(rt: &Runtime<App>, key: &str) -> (f32, f32) {
    let [x, y, w, h] = rt.presented(key).unwrap().0;
    (x + w / 2.0, y + h / 2.0)
}

fn drag(rt: &mut Runtime<App>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    settle(rt);
    for part in [0.3, 0.7, 1.0] {
        let at = |a: f32, b: f32| a + (b - a) * part;
        rt.pointer_move(at(from.0, to.0), at(from.1, to.1));
        settle(rt);
    }
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

#[test]
fn rge011_a_drag_selects_a_block_and_the_handle_fills() {
    let mut rt = run(blocks());
    let (from, to) = (middle(&rt, "r/0/b/c1"), middle(&rt, "r/0/c/c2"));
    drag(&mut rt, from, to);
    assert_eq!(rt.state.grid.block(), Some(block(("b", "c1"), ("c", "c2"))));
    assert!(says(&mut rt, "Filled: 4"));
    events(&mut rt);
    let [x, y, w, h] = rt.presented("r/0/c/c2/fill").unwrap().0;
    let to = middle(&rt, "r/0/e/c2");
    drag(&mut rt, (x + w - 2.0, y + h - 2.0), to);
    let wanted = ["dc1=30", "ec1=40", "dc2=2026-01-07", "ec2=2026-01-08"];
    assert_eq!(
        proposed(&mut rt),
        wanted,
        "numbers and dates go on by their step"
    );
    assert_eq!(rt.state.grid.block(), Some(block(("b", "c1"), ("e", "c2"))));
}

#[test]
fn rge012_a_press_with_shift_or_after_the_button_moves_the_corner() {
    let mut rt = run(blocks());
    click(&mut rt, "r/0/b/c1");
    click(&mut rt, "grid/block/extend");
    click(&mut rt, "r/0/e/c1");
    assert_eq!(rt.state.grid.block(), Some(block(("b", "c1"), ("e", "c1"))));
    click(&mut rt, "r/0/c/c1");
    let one = block(("c", "c1"), ("c", "c1"));
    assert_eq!(
        rt.state.grid.block(),
        Some(one),
        "the button holds for one press"
    );
}

#[test]
fn rge013_keys_fill_and_empty_the_block() {
    let mut rt = run(blocks());
    select(&mut rt, ("b", "c1"), ("e", "c1"));
    press(&mut rt, Key::Command('d'), command());
    assert_eq!(proposed(&mut rt), ["cc1=10", "dc1=10", "ec1=10"]);
    press(&mut rt, Key::Delete, PLAIN);
    assert_eq!(proposed(&mut rt), ["bc1=", "cc1=", "dc1=", "ec1="]);
    // One row is filled from the row above it.
    select(&mut rt, ("c", "c2"), ("c", "c2"));
    click(&mut rt, "grid/block/down");
    assert_eq!(proposed(&mut rt), ["cc2=2026-01-05"]);
    // A date is no amount.
    select(&mut rt, ("e", "c0"), ("e", "c1"));
    click(&mut rt, "grid/block/right");
    assert!(proposed(&mut rt).is_empty());
    assert!(rt.find("grid/notice").is_some());
}

#[test]
fn rge018_a_block_beyond_the_limit_is_not_emptied() {
    let mut app = blocks();
    let more = (0..33_400).map(|at| Row {
        id: Id::new(format!("x{at}")),
        above: None,
        values: vec![
            CellValue::Text("x".into()),
            CellValue::Integer(1),
            CellValue::Missing,
        ],
    });
    app.rows.0.extend(more);
    let App { grid, rows, .. } = &mut app;
    grid.refresh(rows).unwrap();
    let mut rt = run(app);
    select(&mut rt, ("a", "c0"), ("a", "c0"));
    let all = block(("a", "c0"), ("x33399", "c2"));
    assert!(rt.state.grid.select_block(&all));
    settle(&mut rt);
    press(&mut rt, Key::Delete, PLAIN);
    assert!(proposed(&mut rt).is_empty() && rt.find("grid/notice").is_some());
}

#[test]
fn rge014_typing_opens_the_editor_and_enter_goes_on() {
    let mut rt = run(blocks());
    click(&mut rt, "r/0/b/c1");
    events(&mut rt);
    press(&mut rt, Key::Text("7".into()), PLAIN);
    rt.key(rune_kit_extended::rune::KeyEvent {
        key: Key::Text("5".into()),
        mods: PLAIN,
    });
    settle(&mut rt);
    press(&mut rt, Key::Enter, PLAIN);
    assert_eq!(proposed(&mut rt), ["bc1=75"]);
    assert_eq!(rt.state.grid.cursor(), Some((Id::new("c"), Id::new("c1"))));
    press(&mut rt, Key::Text("8".into()), PLAIN);
    press(&mut rt, Key::Tab, PLAIN);
    assert_eq!(proposed(&mut rt), ["cc1=8"]);
    assert_eq!(rt.state.grid.cursor(), Some((Id::new("c"), Id::new("c2"))));
}

#[test]
fn rge015_a_refused_value_stops_the_whole_step() {
    let mut app = blocks();
    app.check = true;
    let mut rt = run(app);
    click(&mut rt, "r/0/b/c1");
    events(&mut rt);
    press(&mut rt, Key::Text("500".into()), PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    assert!(proposed(&mut rt).is_empty());
    assert!(
        rt.find("grid/editor").is_some(),
        "the entry stays to be corrected"
    );
    assert!(says(&mut rt, "Not accepted: At most 100"));
    press(&mut rt, Key::Escape, PLAIN);
    // 20, 60 go on with 100 and 140.
    rt.state.rows.0[1].values[1] = CellValue::Integer(20);
    rt.state.rows.0[2].values[1] = CellValue::Integer(60);
    let App { grid, rows, .. } = &mut rt.state;
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    select(&mut rt, ("b", "c1"), ("c", "c1"));
    let [x, y, w, h] = rt.presented("r/0/c/c1/fill").unwrap().0;
    let to = middle(&rt, "r/0/f/c1");
    drag(&mut rt, (x + w - 2.0, y + h - 2.0), to);
    assert!(proposed(&mut rt).is_empty());
    assert!(says(&mut rt, "2 cells are not accepted. At most 100"));
    picture(&mut rt, (700, 460), "refused.png");
}

#[test]
fn rge016_copy_and_paste_work_on_the_block() {
    let mut rt = run(blocks());
    select(&mut rt, ("b", "c1"), ("c", "c2"));
    press(&mut rt, Key::Command('c'), command());
    let copied = rt.take_copy_request().unwrap();
    let copied = copied.content().text().trim_end().to_owned();
    assert_eq!(copied, "10\t2026-01-05\r\n20\t2026-01-06");
    // Another press on the same cell would be a double press.
    assert!(rt.state.grid.select_block(&block(("b", "c1"), ("e", "c1"))));
    press(&mut rt, Key::Command('v'), command());
    let reads = rt.take_clipboard_read_requests();
    assert_eq!(reads.len(), 1);
    for read in reads {
        rt.complete_clipboard_read(read.id, ClipboardContent::new("3"));
    }
    settle(&mut rt);
    assert_eq!(rt.find("grid/notice"), None);
    assert_eq!(proposed(&mut rt), ["bc1=3", "cc1=3", "dc1=3", "ec1=3"]);
}

#[test]
fn rge017_groups_and_details_are_no_cells() {
    let mut app = blocks();
    app.details = true;
    app.grid.set_opened_details(ids(&["b"]));
    app.grid.refresh(&app.rows).unwrap();
    let mut rt = run(app);
    let (from, to) = (middle(&rt, "r/0/b/c1"), middle(&rt, "r/0/c/c1"));
    drag(&mut rt, from, to);
    assert_eq!(rt.state.grid.block(), Some(block(("b", "c1"), ("c", "c1"))));
    assert!(says(&mut rt, "2 × 1 cells") && says(&mut rt, "Sum: 30"));
    click(&mut rt, "r/0/b/c1");
    press(&mut rt, Key::Down, shift());
    assert_eq!(rt.state.grid.block(), Some(block(("b", "c1"), ("c", "c1"))));
}

fn formatted() -> App {
    let mut app = app(|grid| grid);
    let rule = |column: &str, style| FormatRule {
        column: Id::new(column),
        style,
    };
    app.grid.set_formats(vec![
        rule("c1", FormatStyle::Bar),
        rule("c2", FormatStyle::Scale { middle: None }),
        rule(
            "c1",
            FormatStyle::Mark {
                when: Filter::AtLeast(CellValue::Integer(20)),
                mark: Mark::Bad,
                words: "Too much".into(),
            },
        ),
    ]);
    app.grid.refresh(&app.rows).unwrap();
    app
}

#[test]
fn grf010_values_have_bars_colors_and_signs_with_words() {
    let mut rt = run(formatted());
    assert!(
        says(&mut rt, "20, Too much"),
        "a sign has words for a screen reader"
    );
    let long = rt.presented("r/0/c/c1/bar").unwrap().0[2];
    let half = rt.presented("r/0/b/c1/bar").unwrap().0[2];
    assert!((long - 2.0 * half).abs() < 1.0, "{long} {half}");
    assert!(
        rt.find("r/0/a/c1/bar").is_none(),
        "nothing for an empty cell"
    );
}

fn grouped_and_pinned(frozen: bool) -> App {
    let mut app = formatted();
    let groups = vec![ColumnGroup {
        title: "Effort and date".into(),
        columns: ids(&["c1", "c2"]),
    }];
    app.grid.set_column_groups(groups).unwrap();
    app.grid.set_pinned(ids(&["f", "gone", "f"]));
    let view = |id: &str, frozen| ColumnView {
        id: Id::new(id),
        visible: true,
        width: 160.0,
        frozen,
    };
    let config = ViewConfig {
        columns: vec![view("c0", frozen), view("c1", false), view("c2", false)],
        ..ViewConfig::default()
    };
    app.grid.set_config(config).unwrap();
    app.grid.refresh(&app.rows).unwrap();
    app
}

#[test]
fn grf011_titles_above_columns_and_pinned_rows() {
    let mut rt = run(grouped_and_pinned(true));
    // The columns share the width of the grid, which takes a moment.
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    assert!(says(&mut rt, "Effort and date, Amount"));
    assert!(says(&mut rt, "Pinned: Test"));
    let pinned = rt.presented("pinned/f").unwrap().0;
    let first = rt.presented("r/0/a").unwrap().0;
    assert!((pinned[1] + pinned[3] - first[1]).abs() < 1.0);
    let name = |key: &str| rt.presented(key).unwrap().0;
    assert!((name("pinned/f/c1")[0] - name("r/0/a/c1")[0]).abs() < 1.0);
    picture(&mut rt, (700, 460), "formats.png");
    click(&mut rt, "grid/unpin/f");
    // A row that is not there now may come back.
    assert_eq!(
        events(&mut rt),
        [DataGridEvent::PinnedChanged(ids(&["gone"]))]
    );
    assert!(rt.find("pinned/f").is_none());
}

#[test]
fn grf012_pinned_rows_stay_while_the_others_scroll() {
    let mut app = grouped_and_pinned(true);
    app.size = (300.0, 170.0);
    let mut rt = run(app);
    let before = rt.presented("pinned/f").unwrap().0;
    click(&mut rt, "r/0/a");
    for _ in 0..5 {
        press(&mut rt, Key::Down, PLAIN);
    }
    let after = rt.presented("pinned/f").unwrap().0;
    assert_eq!(before[1], after[1]);
    let last = rt.presented("r/0/f").unwrap().0;
    assert!(
        last[1] >= after[1] + after[3] - 1.0,
        "{last:?} below {after:?}"
    );
    for _ in 0..5 {
        press(&mut rt, Key::Up, PLAIN);
    }
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    let first = rt.presented("r/0/a").unwrap().0;
    assert!(
        first[1] >= after[1] + after[3] - 1.0,
        "{first:?} is not covered by {after:?}"
    );
    press(&mut rt, Key::End, PLAIN);
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    let cell = |key: &str| rt.presented(key).unwrap().0[0];
    assert!(
        (cell("pinned/f/c2") - cell("r/0/a/c2")).abs() < 1.0,
        "they scroll sideways alike"
    );
    assert!((cell("pinned/f/c0") - cell("r/0/a/c0")).abs() < 1.0);
    picture(&mut rt, (300, 170), "pinned-narrow.png");
}

#[test]
fn grf013_groups_and_pins_are_checked() {
    let mut app = app(|grid| grid);
    let group = |columns: &[&str]| ColumnGroup {
        title: "G".into(),
        columns: ids(columns),
    };
    let grid = &mut app.grid;
    let code = |r: Result<(), rune_kit_extended::model::base::ModelError>| r.unwrap_err().code();
    assert_eq!(
        code(grid.set_column_groups(vec![group(&["zz"])])),
        "unknown_id"
    );
    let twice = vec![group(&["c0"]), group(&["c0"])];
    assert_eq!(code(grid.set_column_groups(twice)), "duplicate_id");
    grid.set_pinned((0..50).map(|n| Id::new(n.to_string())));
    assert_eq!(grid.pinned().len(), PINNED_ROWS);
}

#[test]
fn cells_are_drawn_in_light_and_dark() {
    for dark in [false, true] {
        let mut app = blocks();
        app.dark = dark;
        let mut rt = run(app);
        select(&mut rt, ("b", "c1"), ("e", "c2"));
        let name = if dark {
            "block-dark.png"
        } else {
            "block-light.png"
        };
        picture(&mut rt, (700, 460), name);
        let mut app = grouped_and_pinned(false);
        app.dark = dark;
        let mut rt = run(app);
        let name = if dark {
            "formats-dark.png"
        } else {
            "formats-light.png"
        };
        picture(&mut rt, (700, 460), name);
    }
}

#[cfg(feature = "charts-core")]
#[test]
fn cfc010_a_block_asks_the_host_for_a_chart() {
    use rune_kit_extended::model::chart::ChartSpec;
    use rune_kit_extended::rune::{Cx, El, Env};
    use rune_kit_extended::view::grid::DataGrid;

    struct Host(App, Vec<ChartSpec>);
    fn view(host: &Host, _: &mut Cx<Host>) -> El {
        DataGrid::new(
            "Tasks",
            |h: &Host| &h.0.grid,
            |h: &mut Host| &mut h.0.grid,
            |h: &Host| &h.0.rows,
        )
        .on_chart(|h: &mut Host, spec, _| h.1.push(spec))
        .build(host, &kit(&host.0))
    }
    let host = Host(blocks(), Vec::new());
    let mut rt = Runtime::new(host, view, (700.0, 460.0), Env::new(false, 1.0));
    settle(&mut rt);
    let choose = |rt: &mut Runtime<Host>, from, to| {
        assert!(rt.state.0.grid.select_block(&block(from, to)));
        settle(rt);
        click(rt, "grid/block/chart");
    };
    choose(&mut rt, ("b", "c1"), ("c", "c1"));
    let spec = rt.state.1.pop().unwrap();
    assert_eq!(spec.title(), "Amount by Name");
    assert!(spec.check().is_ok());
    choose(&mut rt, ("b", "c0"), ("c", "c0"));
    assert!(rt.state.1.is_empty() && says(&mut rt, "at least one column of numbers"));
}

/// The colors of a cell leave its text readable, and the signs can be seen (`docs/token-contract.md`).
#[test]
fn grf014_the_colors_of_formats_have_enough_contrast() {
    let encode = |v: f32| {
        if v <= 0.003_130_8 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        }
    };
    let decode = |v: f32| {
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let over = |top: Color, below: Color| {
        let mix = |t: f32, b: f32| decode(encode(t) * top.a + encode(b) * (1.0 - top.a));
        Color {
            r: mix(top.r, below.r),
            g: mix(top.g, below.g),
            b: mix(top.b, below.b),
            a: 1.0,
        }
    };
    let contrast = |a: Color, b: Color| {
        let (a, b) = (a.luminance() + 0.05, b.luminance() + 0.05);
        a.max(b) / a.min(b)
    };
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let page = kit.c.bg_base;
        let GridFormatTokens {
            scale,
            scale_below,
            bar,
            bar_below,
            good,
            attention,
            bad,
            block,
            block_fill,
        } = *kit.ext::<GridFormatTokens>();
        for below in [scale, scale_below, bar, bar_below, block, block_fill] {
            let ratio = contrast(kit.c.text_base, over(below, page));
            assert!(ratio >= 4.5, "dark {dark}: {ratio} on {below:?}");
        }
        for sign in [good, attention, bad] {
            let ratio = contrast(over(sign, page), page);
            assert!(ratio >= 3.0, "dark {dark}: {ratio} of {sign:?}");
        }
    }
}
