//! The page `phone-layouts`: the frame of an application on a phone, a table as cards, a dashboard as
//! a stack and a toolbar that folds, each as wide as a phone (`mobile-shell`, `narrow-layouts`).

use rune::{Cx, El, Icon, col, row, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune_kit::{Kit, SegmentedControl, glyphs};
use rune_kit_extended::view::mobile::{Destination, MobileEvent, MobileShell, MobileShellState};
use rune_kit_extended::view::patterns::{FoldedToolbar, FoldedToolbarState, ToolChoice, ToolItem};
use rune_kit_extended::view::workbench::{Dashboard, DashboardLayout, DashboardState};

use super::{Gallery, charts, layout, parts, phone, space};

/// A phone.
pub static PHONE: Icon = Icon {
    name: "gallery-phone",
    view: 16.0,
    body: r#"<path d="M5 1.5H11A1.5 1.5 0 0 1 12.5 3V13A1.5 1.5 0 0 1 11 14.5H5A1.5 1.5 0 0 1 3.5 13V3A1.5 1.5 0 0 1 5 1.5M7 12.3H9" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" fill="none"/>"#,
};

/// A speech bubble.
static MESSAGES: Icon = Icon {
    name: "gallery-messages",
    view: 16.0,
    body: r#"<path d="M3.5 2.5H12.5A1.5 1.5 0 0 1 14 4V9.5A1.5 1.5 0 0 1 12.5 11H7.5L4.5 13.8V11H3.5A1.5 1.5 0 0 1 2 9.5V4A1.5 1.5 0 0 1 3.5 2.5Z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/>"#,
};

/// The width of the control that chooses the part.
const CHOICE: f32 = 420.0;
const PARTS: [(&str, &str); 4] = [
    ("frame", "Frame"),
    ("cards", "Cards"),
    ("stack", "Dashboard"),
    ("toolbar", "Toolbar"),
];
/// The places of the made-up application; the sixth and seventh have no room at the bottom.
const PLACES: [&str; 7] = [
    "Today", "Orders", "Plan", "Messages", "Files", "Reports", "Settings",
];
const PANELS: [(&str, &str); 3] = [
    ("orders", "Orders"),
    ("revenue", "Revenue"),
    ("note", "Note"),
];

/// The state of the page.
pub struct Phones {
    part: usize,
    place: Id,
    shell: MobileShellState,
    board: Option<DashboardState>,
    tools: [FoldedToolbarState; 2],
    bold: bool,
    said: String,
}

impl Phones {
    pub fn new() -> Phones {
        let ids = PANELS.map(|(id, _)| Id::new(id));
        let [first, rest @ ..] = ids.clone();
        let board = DashboardLayout::main_and_side(first, rest);
        Phones {
            part: 0,
            place: Id::new(PLACES[0]),
            shell: MobileShellState::new("phones/app"),
            board: DashboardState::new("phones/board", ids, board).ok(),
            tools: ["phones/tools/narrow", "phones/tools/wide"].map(FoldedToolbarState::new),
            bold: false,
            said: "Nothing pressed yet".into(),
        }
    }
}

fn note(k: &Kit, words: &str) -> El {
    text(words.to_owned())
        .font(k.ty.body)
        .color(k.c.text_base)
        .wrap()
        .selectable(true)
        .selection_color(k.selection())
}

/// The made-up application. On a phone the gallery itself stands in such a frame.
fn frame(state: &Gallery, cx: &mut Cx<Gallery>, k: &Kit) -> El {
    if phone::compact(k).on {
        return note(
            k,
            "The gallery itself stands in this frame here: the bar above and the navigation below belong to it.",
        );
    }
    let own = &state.phones;
    let icons = [
        &glyphs::SPARKLE,
        &glyphs::FILE_TEXT,
        &glyphs::CALENDAR,
        &MESSAGES,
        &glyphs::FOLDER,
        &glyphs::CHECK,
        &glyphs::LOCK,
    ];
    let lines = (1..=20).map(|n| note(k, &format!("{} {n}", own.place)));
    let content = col()
        .w_full()
        .padding(space::of(k).group)
        .gap(space::of(k).section)
        .children(lines);
    let mut shell = MobileShell::new(
        own.place.as_str(),
        own.place.clone(),
        content,
        |g: &Gallery| &g.phones.shell,
        |g: &mut Gallery| &mut g.phones.shell,
    )
    .refresh(false)
    .on_event(|g: &mut Gallery, event, _| match event {
        MobileEvent::Selected(place) => {
            g.phones.said = format!("Went to {place}");
            g.phones.place = place;
        }
        MobileEvent::Refresh => g.phones.said = "Asked to load again".into(),
        MobileEvent::Back => {}
    });
    for (name, icon) in PLACES.into_iter().zip(icons) {
        let badge = if name == "Messages" { 3 } else { 0 };
        shell = shell.destination(Destination::new(Id::new(name), name, icon).badge(badge));
    }
    let mut layer = state.layers.borrow_mut();
    shell.build(state, k, cx, &mut layer)
}

fn stack(state: &Gallery, k: &Kit) -> El {
    if state.phones.board.is_none() || state.charts.is_none() {
        return col();
    }
    let mut dashboard = Dashboard::new(
        "Sales",
        |g: &Gallery| g.phones.board.as_ref().unwrap_or_else(|| unreachable!()),
        |g: &mut Gallery| g.phones.board.as_mut().unwrap_or_else(|| unreachable!()),
        |panel: &Id, k: &Kit| match panel.as_str() {
            "orders" => parts::cards(state, k),
            "revenue" => charts::chart::<0>(state, k),
            _ => col().padding(space::of(k).panel).child(note(
                k,
                "Fold a panel to its title, or fill the dashboard with it.",
            )),
        },
    );
    for (id, title) in PANELS {
        dashboard = dashboard.title(Id::new(id), title);
    }
    dashboard.stacked(space::PANEL).build(state, k)
}

fn tools(state: &Gallery, k: &Kit, at: usize) -> El {
    let size = |n: u32| ToolChoice::new(Id::new(format!("size-{n}")), format!("{n} points"));
    let action = |id: &str, name: &str| ToolItem::action(Id::new(id), name);
    let bar = FoldedToolbar::new(
        "Text",
        move |g: &Gallery| &g.phones.tools[at],
        move |g: &mut Gallery| &mut g.phones.tools[at],
    )
    .item(action("undo", "Undo").keep(3))
    .item(action("redo", "Redo").keep(2))
    .item(ToolItem::switch(Id::new("bold"), "Bold", state.phones.bold).keep(2))
    .item(ToolItem::menu(
        Id::new("size"),
        "Size",
        [12, 14, 18].map(size),
    ))
    .item(action("comment", "Comment"))
    .item(action("share", "Share"))
    .on_choose(|g: &mut Gallery, id, _| {
        if id.as_str() == "bold" {
            g.phones.bold = !g.phones.bold;
        }
        g.phones.said = format!("Pressed: {id}");
    });
    let mut layer = state.layers.borrow_mut();
    bar.build(state, k, &mut layer)
}

/// The same tools in half of the width and in all of it.
fn toolbars(state: &Gallery, k: &Kit) -> El {
    let half = row()
        .w_full()
        .child(col().w(0.0).grow(1.0).min_w(0.0).child(tools(state, k, 0)))
        .child(col().w(0.0).grow(1.0));
    col()
        .w_full()
        .padding(space::of(k).panel)
        .gap(space::of(k).section)
        .child(half)
        .child(tools(state, k, 1))
}

/// The page.
pub fn page(state: &Gallery, cx: &mut Cx<Gallery>, k: &Kit) -> El {
    let own = &state.phones;
    let titles = PARTS.map(|p| p.1);
    let control = SegmentedControl::new(&titles, Some(own.part))
        .label("Layout")
        .key("phones/part");
    let mut control = layout::choice(k, control, CHOICE);
    for (at, (id, _)) in PARTS.iter().enumerate() {
        control = control.segment_key(at, format!("phones/part/{id}"));
    }
    let control = control
        .on_pick(|g: &mut Gallery, at, _| g.phones.part = at)
        .build(k);
    let controls = layout::controls(k, [control, layout::status(k, "phones/said", &own.said)]);
    let body = match PARTS[own.part].0 {
        "frame" => frame(state, cx, k),
        "cards" => parts::cards(state, k),
        "stack" => stack(state, k),
        _ => toolbars(state, k),
    };
    let mut body = col().h_full().min_h(0.0).key("phones/body").child(body);
    body = if phone::compact(k).on {
        body.w_full()
    } else {
        body.w(space::PHONE)
            .radius(k.radius.lg)
            .border(1.0, k.c.border_muted)
            .clip_rounded(k.radius.lg)
    };
    let place = row().w_full().h_full().min_h(0.0).child(body);
    layout::work(k, Some(controls), place, None)
}
