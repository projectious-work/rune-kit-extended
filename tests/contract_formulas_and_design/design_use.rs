//! `design-layer@v5`: how the components use the layer, measured in windows.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{ColumnSpec, EntryTable, RowSource};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Runtime, col, text};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::grid::{DataGrid, DataGridState};
use rune_kit_extended::view::patterns::{
    Breadcrumbs, Crumb, Pagination, StatePanel, Step, StepState, Stepper,
};
use rune_kit_extended::view::stories::stories;
use rune_kit_extended::view::tokens::{Density, Design, GridTokens};
use rune_kit_extended::view::workbench::{Dashboard, DashboardLayout, DashboardState};

use crate::common::{SHARP, keyed, window};
use crate::support::{click, focused, press, settle, tab_to};

fn with(density: Density) -> Kit {
    let kit = Kit::neutral(false);
    kit.with_ext(Design::derive(&kit).with_density(density))
}

/// The state of a window with a table.
pub struct Table {
    pub kit: Kit,
    pub grid: DataGridState,
    pub rows: EntryTable,
}

fn table_view(s: &Table, _: &mut Cx<Table>) -> El {
    let grid = DataGrid::new(
        "Table",
        |s: &Table| &s.grid,
        |s: &mut Table| &mut s.grid,
        |s: &Table| &s.rows,
    )
    .build(s, &s.kit);
    col().w_full().h_full().child(grid)
}

/// A table of 200 rows in a window.
pub fn table(kit: Kit) -> Runtime<Table> {
    let columns = vec![ColumnSpec::new(Id::new("name"), "Name", 200.0)];
    let words: Vec<String> = (0..200).map(|i| format!("Row {i}")).collect();
    let cells: Vec<[&str; 1]> = words.iter().map(|w| [w.as_str()]).collect();
    let rows: Vec<&[&str]> = cells.iter().map(<[&str; 1]>::as_slice).collect();
    let rows = EntryTable::read(columns.clone(), &rows).unwrap();
    let mut grid = DataGridState::new("g", columns);
    grid.refresh(&rows).unwrap();
    window(Table { kit, grid, rows }, table_view, (500.0, 400.0))
}

/// The built rows with their numbers, by the keys `r/<n>/<row id>`.
pub fn rows(rt: &Runtime<Table>) -> Vec<(usize, [f32; 4])> {
    let all = rt.elements().into_iter().filter_map(|e| {
        let key = e.key?;
        let mut parts = key.strip_prefix("r/")?.split('/');
        let number = parts.next()?.parse().ok()?;
        // The row itself, not a part of it.
        (parts.count() == 1).then_some((number, e.rect))
    });
    all.collect()
}

/// `DSL-012`, J3.1: another density makes the rows higher; the selected row stays selected and in view, and the focus stays.
#[test]
fn dsl012_a_change_of_density_keeps_the_place() {
    let mut rt = table(with(Density::Compact));
    let (number, rect) = rows(&rt)[6];
    assert!((rect[3] - 24.0).abs() < 1.01, "{}", rect[3]);
    let id = rt.state.rows.id(number).clone();
    click(&mut rt, &format!("r/{number}/{}", id.as_str()));
    rt.update(|s, _| {
        let _ = s.grid.select_row(&id);
    });
    settle(&mut rt);
    let (selected, focus) = (rt.state.grid.selection(), focused(&rt));
    assert_eq!(selected, [id]);
    for (density, height) in [(Density::Regular, 28.0), (Density::Comfortable, 36.0)] {
        rt.update(|s, _| s.kit = with(density));
        settle(&mut rt);
        assert_eq!(rt.state.grid.selection(), selected);
        assert_eq!(focused(&rt), focus);
        let all = rows(&rt);
        let row = all
            .iter()
            .find(|(n, _)| *n == number)
            .expect("the row is in view");
        assert!(
            (row.1[3] - height).abs() < 1.01,
            "{} is not {height}",
            row.1[3]
        );
        assert!(
            row.1[1] >= 0.0 && row.1[1] + row.1[3] <= 400.5,
            "{:?}",
            row.1
        );
    }
}

/// `DSL-012`, J3.1: the density is `Regular` without a choice.
#[test]
fn dsl012_without_a_choice_it_is_regular() {
    let rt = table(Kit::neutral(false));
    assert!((rows(&rt)[1].1[3] - 28.0).abs() < 1.01);
    assert!(Design::derive(&Kit::neutral(true)).density == Density::Regular);
}

/// `DSL-014`: on touch a row has at least 44 points, whatever the density says.
#[test]
fn dsl014_rows_for_touch() {
    for density in [Density::Compact, Density::Regular, Density::Comfortable] {
        let kit = with(density).with_touch_controls(true);
        let rt = table(kit);
        for (number, rect) in rows(&rt) {
            assert!(rect[3] >= 43.99, "row {number}: {}", rect[3]);
        }
    }
}

struct Story {
    kit: Kit,
    build: fn(&Kit) -> El,
}

fn story_view(s: &Story, _: &mut Cx<Story>) -> El {
    col().w_full().h_full().child((s.build)(&s.kit))
}

/// `DSL-007`, J3.2: every control in the stories has 44 by 44 points for touch, with its margin.
#[test]
fn dsl007_controls_for_touch() {
    let roles = ["button", "checkbox", "switch", "radio", "segment", "tab"];
    let kit = Kit::neutral(false).with_touch_controls(true);
    let mut seen = 0;
    for story in stories() {
        let state = Story {
            kit: kit.clone(),
            build: story.build,
        };
        let mut rt = Runtime::new(state, story_view, (1000.0, 900.0), Env::new(false, SHARP));
        rt.frame(0.0);
        settle(&mut rt);
        for e in rt.elements().iter().filter(|e| roles.contains(&e.role)) {
            // A citation is a word of its sentence (`BIB-057`).
            if e.key.as_deref().is_some_and(|k| k.contains("/place/")) {
                continue;
            }
            // Left, top, right and bottom.
            let margin = e.margin.map(|m| m.max(0.0));
            let size = [
                e.rect[2] + margin[0] + margin[2],
                e.rect[3] + margin[1] + margin[3],
            ];
            assert!(
                size[0] >= 43.9 && size[1] >= 43.9,
                "{}: {:?} {:?}",
                story.id,
                e.key,
                e.rect
            );
            seen += 1;
        }
    }
    assert!(seen > 20, "only {seen} controls");
}

struct Panels {
    kit: Kit,
    board: DashboardState,
    still: bool,
}

fn panels_view(s: &Panels, cx: &mut Cx<Panels>) -> El {
    cx.reduced_motion(s.still);
    let board = Dashboard::new(
        "Board",
        |s: &Panels| &s.board,
        |s: &mut Panels| &mut s.board,
        |id, _| {
            col()
                .w_full()
                .h_full()
                .key(format!("inside/{}", id.as_str()))
                .child(text("Words"))
        },
    )
    .title(Id::new("one"), "First")
    .title(Id::new("two"), "Second")
    .on_event(|_, _, _| {})
    .build(s, &s.kit);
    col().w_full().h_full().child(board)
}

fn panels(kit: Kit, still: bool) -> Runtime<Panels> {
    let ids = || [Id::new("one"), Id::new("two")];
    let layout = DashboardLayout::columns(ids());
    let board = DashboardState::new("d", ids(), layout).unwrap();
    window(Panels { kit, board, still }, panels_view, (900.0, 500.0))
}

/// `DSL-009`, J3.3: with reduced motion a panel has its full size at once.
#[test]
fn dsl009_a_panel_opens_without_movement() {
    let mut rt = panels(Kit::neutral(false), true);
    let before = keyed(&rt, "inside/one").rect;
    rt.update(|s, _| s.board.maximize(Some(Id::new("one"))).unwrap());
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
    let soon = keyed(&rt, "inside/one").rect;
    settle(&mut rt);
    let last = keyed(&rt, "inside/one").rect;
    assert_eq!(soon, last);
    assert!(last[2] > before[2] + 100.0, "the panel got larger");
}

/// The buttons in the header of the first panel, from left to right.
fn header(rt: &Runtime<Panels>) -> Vec<ElementInfo> {
    let inside = keyed(rt, "inside/one").rect;
    let all = rt.elements().into_iter().filter(|e| {
        let left = e.rect[0] < inside[0] + inside[2] + 20.0;
        e.role == "button" && left && e.rect[1] < inside[1]
    });
    let mut all: Vec<ElementInfo> = all.collect();
    all.sort_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
    all
}

/// `DSL-018`, J3.5: handle, title, maximize and close in this order, `space.related` apart, in the style `h5`.
#[test]
fn dsl018_the_header_of_a_panel() {
    for density in [Density::Compact, Density::Regular, Density::Comfortable] {
        let kit = with(density);
        let design = kit.ext::<Design>().into_owned();
        let related = design.spacing().related;
        let rt = panels(kit, false);
        let buttons = header(&rt);
        assert_eq!(buttons.len(), 3, "handle, maximize, close");
        assert_eq!(buttons[1].key.as_deref(), Some("d/panel/one/maximize"));
        let all = rt.elements();
        let title = all
            .iter()
            .find(|e| e.text.as_deref() == Some("First"))
            .expect("the title");
        let right = |e: &ElementInfo| e.rect[0] + e.rect[2];
        assert!(
            title.rect[0] - right(&buttons[0]) >= related - 0.6,
            "beside the handle"
        );
        assert!(
            buttons[1].rect[0] - right(title) >= related - 0.6,
            "beside the title"
        );
        let gap = buttons[2].rect[0] - right(&buttons[1]);
        assert!((gap - related).abs() < 0.6, "{gap} is not {related}");
        let style = title.text_style.as_ref().unwrap();
        assert!(
            (style.size - design.text.h5.size).abs() < 0.01,
            "{}",
            style.size
        );
        for button in &buttons {
            assert!(
                button
                    .accessible_name
                    .as_deref()
                    .is_some_and(|n| !n.is_empty())
            );
            assert!(button.fill.a == 0.0, "{:?} has a fill at rest", button.key);
            assert!(
                button.border_color.is_none_or(|c| c.a == 0.0),
                "{:?}",
                button.key
            );
        }
    }
}

/// `DSL-018`, J3.5: a fill under the pointer, a ring by keyboard, 44 points for touch.
#[test]
fn dsl018_the_buttons_of_a_header() {
    let mut rt = panels(Kit::neutral(false), false);
    let key = "d/panel/one/maximize";
    let [left, top, width, height] = keyed(&rt, key).rect;
    rt.pointer_move(left + width / 2.0, top + height / 2.0);
    settle(&mut rt);
    let under = keyed(&rt, key);
    let fill = under.effective_fill.unwrap_or(under.fill);
    assert!(fill.a > 0.0, "no fill under the pointer");
    rt.pointer_move(880.0, 480.0);
    settle(&mut rt);
    tab_to(&mut rt, key);
    assert!(keyed(&rt, key).focus_visible);
    press(&mut rt, rune_kit_extended::rune::Key::Enter);
    assert_eq!(rt.state.board.maximized(), Some(&Id::new("one")));

    let rt = panels(Kit::neutral(false).with_touch_controls(true), false);
    for button in header(&rt) {
        assert!(
            button.rect[2] >= 43.9 && button.rect[3] >= 43.9,
            "{:?}",
            button.rect
        );
    }
}

struct Places {
    kit: Kit,
    crumbs: Vec<Crumb>,
    steps: Vec<Step>,
    which: usize,
}

fn places_view(s: &Places, _: &mut Cx<Places>) -> El {
    let el = match s.which {
        0 => Pagination::new("p", 5, 12)
            .on_select(|_: &mut Places, _, _| {})
            .build(&s.kit),
        1 => Breadcrumbs::new("b", &s.crumbs)
            .on_event(|_: &mut Places, _, _| {})
            .build(&s.kit),
        _ => Stepper::new("s", &s.steps)
            .on_select(|_: &mut Places, _, _| {})
            .build(&s.kit),
    };
    col().w_full().h_full().padding(10.0).child(el)
}

fn places(kit: Kit, which: usize, width: f32) -> Runtime<Places> {
    let names = ["Start", "Customers", "Europe", "Orders"];
    let crumbs = names.iter().map(|n| Crumb::new(Id::new(*n), *n)).collect();
    let steps = names
        .iter()
        .map(|n| Step::new(Id::new(*n), *n, StepState::Done))
        .collect();
    window(
        Places {
            kit,
            crumbs,
            steps,
            which,
        },
        places_view,
        (width, 400.0),
    )
}

/// The free distance of two elements along the axis on which they are neighbours.
fn free(a: [f32; 4], b: [f32; 4]) -> f32 {
    let gap = |n: usize| (b[n] - a[n] - a[n + 2]).max(a[n] - b[n] - b[n + 2]);
    gap(0).max(gap(1))
}

/// `DSL-016`, `DSL-015`, J1.5: separate controls stand `space.related` apart, at each density, also in rows that wrap, and
/// follow when a theme changes that one value.
#[test]
fn dsl016_separate_controls_stand_apart() {
    let mut wide = Design::derive(&Kit::neutral(false));
    wide.space.related = 12.0;
    let kits = [
        with(Density::Compact),
        with(Density::Regular),
        with(Density::Comfortable),
        Kit::neutral(false).with_ext(wide),
    ];
    for kit in kits {
        let related = kit.ext::<Design>().spacing().related;
        for which in 0..3 {
            for width in [900.0, 260.0] {
                let rt = places(kit.clone(), which, width);
                let all = rt.elements();
                let controls: Vec<&ElementInfo> = all
                    .iter()
                    .filter(|e| e.focusable && e.accessible_name.is_some())
                    .collect();
                assert!(!controls.is_empty(), "place {which}");
                for (i, a) in controls.iter().enumerate() {
                    for b in &controls[i + 1..] {
                        let gap = free(a.rect, b.rect);
                        let names = (&a.accessible_name, &b.accessible_name);
                        assert!(
                            gap >= related - 0.6,
                            "{names:?}: {gap} of {related}, {width} wide"
                        );
                    }
                }
            }
        }
    }
}

fn empty_view(kit: &Kit, _: &mut Cx<Kit>) -> El {
    let panel = StatePanel::empty("e")
        .title("Nothing")
        .detail("No rows yet.");
    col().w_full().h_full().child(panel.build(kit))
}

/// `DSL-017`: small text of the components is `text.caption`.
#[test]
fn dsl017_components_draw_no_smaller_text() {
    let rt = window(Kit::neutral(false), empty_view, (500.0, 400.0));
    for e in rt.elements() {
        if let (Some(text), Some(style)) = (&e.text, &e.text_style) {
            assert!(style.size >= 11.99, "{text} has {} points", style.size);
        }
    }
    let rt = table(Kit::neutral(false));
    for e in rt.elements() {
        if let (Some(text), Some(style)) = (&e.text, &e.text_style) {
            assert!(style.size >= 11.99, "{text} has {} points", style.size);
        }
    }
}

/// `DSL-012`, `DSL-014`: the token of the grid follows the row of the layer.
#[test]
fn dsl014_the_grid_takes_the_row_of_the_layer() {
    for density in [Density::Compact, Density::Regular, Density::Comfortable] {
        let kit = with(density);
        assert_eq!(GridTokens::derive(&kit).row_height, density.row());
    }
}

/// `DSL-013`: a story for each group of the layer and for the densities.
#[test]
fn dsl013_stories_show_every_group() {
    let all: Vec<&str> = stories().iter().map(|s| s.id).collect();
    for group in [
        "space",
        "text",
        "shape",
        "level",
        "size",
        "breakpoint",
        "motion",
        "state",
        "scrim",
        "icon",
        "density",
    ] {
        let id = format!("design.{group}.default");
        assert!(all.contains(&id.as_str()), "{id}");
    }
}
