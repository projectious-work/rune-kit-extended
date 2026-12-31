//! Narrow layouts (`narrow-layouts@v1`) without a window: a dashboard as a stack and a toolbar
//! that folds.

// Helpers of a test are test code too; not every test file uses all helpers for phones.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(feature = "workbench")]

#[path = "support/phone.rs"]
mod phone;

use phone::{names, press, rect, save, settle, tap, with_text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col, el, text};
use rune_kit_extended::rune_kit::{Kit, glyphs};
use rune_kit_extended::view::patterns::{FoldedToolbar, FoldedToolbarState, ToolChoice, ToolItem};
use rune_kit_extended::view::workbench::{
    Dashboard, DashboardEvent, DashboardLayout, DashboardState,
};

const PHONE: (f32, f32) = (390.0, 700.0);
const PANELS: [(&str, &str); 3] = [("grid", "Orders"), ("chart", "Revenue"), ("plan", "Plan")];

struct App {
    dashboard: DashboardState,
    tools: FoldedToolbarState,
    bold: bool,
    dark: bool,
    width: f32,
    undo: &'static str,
    heard: Vec<DashboardEvent>,
    chosen: Vec<String>,
}

fn id(name: &str) -> Id {
    Id::new(name)
}

fn app() -> App {
    let layout = DashboardLayout::main_and_side(id("grid"), [id("chart"), id("plan")]);
    let panels = PANELS.map(|(name, _)| id(name));
    App {
        dashboard: DashboardState::new("dash", panels, layout).unwrap(),
        tools: FoldedToolbarState::new("tools"),
        bold: true,
        dark: false,
        width: PHONE.0,
        undo: "Undo",
        heard: Vec::new(),
        chosen: Vec::new(),
    }
}

fn tools(app: &App) -> FoldedToolbar<App> {
    let sizes = ["Small", "Large"].map(|size| ToolChoice {
        checked: Some(size == "Small"),
        ..ToolChoice::new(id(size), size)
    });
    FoldedToolbar::new("Text", |a: &App| &a.tools, |a: &mut App| &mut a.tools)
        .item(ToolItem::action(id("undo"), app.undo).keep(2))
        .item(ToolItem::switch(id("bold"), "Bold", app.bold))
        .item(ToolItem::switch(id("find"), "Find", false).icon_only(&glyphs::CLOCK))
        .item(ToolItem::menu(id("size"), "Size", sizes))
        .item(ToolItem::action(id("export"), "Export document"))
        .item(ToolItem::action(id("share"), "Share with others").disabled(true))
        .on_choose(|a: &mut App, chosen, _| {
            if chosen.as_str() == "bold" {
                a.bold = !a.bold;
            }
            a.chosen.push(chosen.to_string());
        })
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(cx.touch_controls());
    let dashboard = PANELS.into_iter().fold(
        Dashboard::new(
            "Sales",
            |a: &App| &a.dashboard,
            |a: &mut App| &mut a.dashboard,
            |panel, kit| {
                col()
                    .key(format!("content-{panel}"))
                    .w_full()
                    .h_full()
                    .fill(kit.c.layer_02)
                    .child(text(format!("Content of {panel}")).color(kit.c.text_base))
            },
        ),
        |dashboard, (name, title)| dashboard.title(id(name), title),
    );
    let dashboard = dashboard
        .stacked(220.0)
        .on_event(|a: &mut App, event, _| a.heard.push(event));
    let mut layer = Vec::new();
    let bar = tools(app).build(app, &kit, &mut layer);
    let page = col()
        .w(app.width)
        .h_full()
        .fill(kit.c.bg_base)
        .child(bar)
        .child(dashboard.build(app, &kit));
    el().w_full().h_full().child(page).children(layer)
}

fn run(app: App, size: (f32, f32), touch: bool) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, size, Env::new(false, 2.0));
    rt.set_touch_controls(touch);
    with_text(&mut rt);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

// --- J2: a dashboard on a phone ---

#[test]
fn nar010_nar011_the_panels_stand_below_each_other_in_the_order_of_the_layout() {
    let mut rt = run(app(), PHONE, true);
    let tops: Vec<[f32; 4]> = PANELS
        .iter()
        .map(|(name, _)| rect(&rt, &format!("dash/stack/{name}/panel")))
        .collect();
    assert!(tops.windows(2).all(|two| two[0][1] + two[0][3] < two[1][1]));
    assert!(tops.iter().all(|at| at[2] <= PHONE.0 && at[2] > 350.0));
    let content = rect(&rt, "content-grid");
    assert!(
        content[3] > 180.0,
        "the content has its height: {content:?}"
    );

    // There is room again: the panels stand beside each other as before.
    let before = rt.state.dashboard.layout().clone();
    let mut wide = app();
    wide.width = 1000.0;
    let wide = run(wide, (1000.0, 700.0), false);
    assert!(wide.find("dash/stack/grid/panel").is_none());
    assert!(rect(&wide, "content-chart")[0] > rect(&wide, "content-grid")[0]);
    assert_eq!(rt.state.dashboard.layout(), &before);
    assert!(rt.state.heard.is_empty());
    save(&mut rt, PHONE, "narrow-layouts", "dashboard-light");
}

#[test]
fn nar012_a_panel_folds_to_its_title() {
    let mut rt = run(app(), PHONE, true);
    let fold = "dash/stack/grid/fold";
    let before = rect(&rt, "dash/stack/chart/panel")[1];
    let at = rect(&rt, fold);
    assert!(at[3] >= 44.0);
    tap(&mut rt, at, 0.0);
    assert!(rt.find("content-grid").is_none());
    assert!(rect(&rt, "dash/stack/chart/panel")[1] < before - 200.0);
    assert!(names(&rt, "button").contains(&"Show Orders".to_owned()));
    save(&mut rt, PHONE, "narrow-layouts", "dashboard-folded");
    let at = rect(&rt, fold);
    tap(&mut rt, at, 2.0);
    assert!(rt.find("content-grid").is_some());
    assert!(
        rt.state.heard.is_empty(),
        "folding is no change of the layout"
    );
}

#[test]
fn nar013_a_panel_fills_the_stack_and_closes_as_on_a_desk() {
    let mut rt = run(app(), PHONE, true);
    let at = rect(&rt, "dash/panel/grid/maximize");
    assert!(at[2] >= 44.0 && at[3] >= 44.0, "{at:?}");
    tap(&mut rt, at, 0.0);
    assert_eq!(rt.state.dashboard.maximized(), Some(&id("grid")));
    assert!(rect(&rt, "content-grid")[3] > 400.0);
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.dashboard.maximized(), None);
    let at = rect(&rt, "dash/panel/grid/close");
    tap(&mut rt, at, 2.0);
    assert_eq!(rt.state.dashboard.closed(), [&id("grid")]);
    let last = rt.state.heard.last();
    assert!(matches!(last, Some(DashboardEvent::LayoutChanged(_))));
}

// --- J3: a toolbar on a phone ---

fn in_line(rt: &Runtime<App>) -> Vec<&'static str> {
    let all = ["undo", "bold", "find", "size", "export", "share"];
    let there = |name: &&str| rt.find(&format!("tools/item/{name}")).is_some();
    all.into_iter().filter(there).collect()
}

#[test]
fn nar020_nar021_what_has_no_room_stands_in_the_menu() {
    let mut wide = app();
    wide.width = 1000.0;
    let rt = run(wide, (1000.0, 700.0), true);
    assert_eq!(in_line(&rt).len(), 6);
    assert!(rt.find("tools/more").is_none());

    let mut rt = run(app(), PHONE, true);
    let line = in_line(&rt);
    assert!(
        line.contains(&"undo") && !line.contains(&"share"),
        "{line:?}"
    );
    let [left, _, width, height] = rect(&rt, "tools/more");
    assert!(left + width <= PHONE.0 && width >= 44.0 && height >= 44.0);
    let at = rect(&rt, "tools/more");
    tap(&mut rt, at, 0.0);
    let items = names(&rt, "menu-item");
    assert!(items.contains(&"Share with others".to_owned()), "{items:?}");
    save(&mut rt, PHONE, "narrow-layouts", "toolbar-more");
}

#[test]
fn nar023_an_item_for_the_menu_stays_there_and_shows_its_keys() {
    struct Page(FoldedToolbarState, f32);
    fn view(page: &Page, _: &mut Cx<Page>) -> El {
        let kit = Kit::neutral(false).with_touch_controls(true);
        let mut layer = Vec::new();
        let tools = FoldedToolbar::new("Task", |p: &Page| &p.0, |p: &mut Page| &mut p.0)
            .item(ToolItem::action(id("open"), "Open").keep(1))
            .item(ToolItem::note(id("scale"), "80 %"))
            .item(ToolItem::action(id("move"), "Move").in_menu().shortcut("M"))
            .build(page, &kit, &mut layer);
        let line = col().w(page.1).child(tools);
        rune_kit_extended::rune_kit::root(col().w_full().h_full().child(line), layer)
    }
    let start = Page(FoldedToolbarState::new("t"), 390.0);
    let mut rt = Runtime::new(start, view, PHONE, Env::new(false, 1.0));
    rt.set_touch_controls(true);
    settle(&mut rt);
    settle(&mut rt);
    assert!(rt.find("t/item/open").is_some() && rt.find("t/item/scale").is_some());
    assert!(rt.find("t/item/move").is_none());
    let at = rect(&rt, "t/more");
    tap(&mut rt, at, 0.0);
    let items = names(&rt, "menu-item");
    assert_eq!(items.len(), 1);
    assert!(items[0].starts_with("Move"), "{items:?}");
    let shown = rt.elements().into_iter().any(|e| {
        let details = rt.element_details(&e.path);
        details.is_some_and(|d| d.displayed_text() == Some("M"))
    });
    assert!(shown, "the keys stand in the menu");
    // A note without room goes and is not offered in the menu.
    rt.state.1 = 130.0;
    settle(&mut rt);
    settle(&mut rt);
    assert!(rt.find("t/item/open").is_some() && rt.find("t/item/scale").is_none());
    let at = rect(&rt, "t/more");
    tap(&mut rt, at, 5.0);
    assert_eq!(names(&rt, "menu-item").len(), 1);
}

#[test]
fn nar022_a_switch_in_the_menu_shows_its_state_and_reports_itself() {
    let mut start = app();
    start.width = 130.0;
    let mut rt = run(start, PHONE, true);
    assert_eq!(in_line(&rt), ["undo"]);
    let at = rect(&rt, "tools/more");
    tap(&mut rt, at, 0.0);
    save(&mut rt, PHONE, "narrow-layouts", "toolbar-narrowest");
    let bold = rt
        .elements()
        .into_iter()
        .find(|e| e.path.ends_with("%2Fbold"));
    tap(&mut rt, bold.unwrap().rect, 1.0);
    assert_eq!(rt.state.chosen, ["bold"]);
    assert!(!rt.state.bold);
    assert!(names(&rt, "menu").is_empty(), "a choice closes the menu");
}

#[test]
fn nar022_a_menu_whose_button_goes_does_not_come_back_open() {
    let mut start = app();
    start.width = 1000.0;
    let mut rt = run(start, (1000.0, 700.0), true);
    let at = rect(&rt, "tools/item/size");
    tap(&mut rt, at, 0.0);
    assert_eq!(names(&rt, "menu").len(), 1);
    for width in [130.0, 1000.0] {
        rt.state.width = width;
        settle(&mut rt);
        settle(&mut rt);
        assert!(names(&rt, "menu").is_empty(), "at {width}");
    }
}

#[test]
fn nar020_a_new_text_of_the_same_width_keeps_the_line_folded() {
    let mut start = app();
    start.width = 130.0;
    let mut rt = run(start, PHONE, true);
    let wide = rect(&rt, "tools/item/undo")[2];
    // The same letters in another order.
    rt.state.undo = "Unod";
    settle(&mut rt);
    settle(&mut rt);
    let now = rect(&rt, "tools/item/undo")[2];
    assert_eq!(now.to_bits(), wide.to_bits(), "the text has to be as wide");
    assert_eq!(in_line(&rt), ["undo"]);
}

#[test]
fn nar010_picture_in_the_dark() {
    let mut rt = run(
        App {
            dark: true,
            ..app()
        },
        PHONE,
        true,
    );
    save(&mut rt, PHONE, "narrow-layouts", "dashboard-dark");
}
