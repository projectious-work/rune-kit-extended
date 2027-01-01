//! The page `ribbon` (`ribbon@v1`): the commands of a made-up editor for a notice in a shop window.
//! The width of the editor can be changed, to see how the groups of commands get smaller.

use rune::{El, Icon, ScrollSpec, col, el, row, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune_kit::{Kit, SegmentedControl, glyphs};
use rune_kit_extended::view::patterns::ToolChoice;
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended::view::workbench::{
    Ribbon, RibbonEvent, RibbonGroup, RibbonItem, RibbonState, RibbonTab,
};

use super::patterns::button;
use super::{Gallery, layout, space};

/// A sign drawn with lines.
macro_rules! sign {
    ($name:ident, $id:literal, $path:literal) => {
        static $name: Icon = Icon {
            name: $id,
            view: 16.0,
            body: concat!(
                r#"<path d=""#,
                $path,
                r#"" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
            ),
        };
    };
}

sign!(
    PASTE,
    "ribbon-paste",
    "M5.5 3H3.5V14H12.5V3H10.5M5.5 2H10.5V4.5H5.5ZM6 8H10M6 11H10"
);
sign!(
    CUT,
    "ribbon-cut",
    "M4 2L10.5 11M12 2L5.5 11M6 12.5A1.7 1.7 0 1 1 2.6 12.5A1.7 1.7 0 1 1 6 12.5M13.4 12.5A1.7 1.7 0 1 1 10 12.5A1.7 1.7 0 1 1 13.4 12.5"
);
sign!(
    BOLD,
    "ribbon-bold",
    "M4.5 2.5H8.5A2.6 2.6 0 0 1 8.5 7.7H4.5ZM4.5 7.7H9.2A2.9 2.9 0 0 1 9.2 13.5H4.5Z"
);
sign!(
    ITALIC,
    "ribbon-italic",
    "M7 2.5H12M4 13.5H9M9.5 2.5L6.5 13.5"
);
sign!(
    SIZE,
    "ribbon-size",
    "M1.5 13L5.5 3L9.5 13M3 9.5H8M10.5 13L12.5 8L14.5 13M11.2 11.3H13.8"
);
sign!(
    ALIGN,
    "ribbon-align",
    "M2.5 3.5H13.5M2.5 6.5H9M2.5 9.5H13.5M2.5 12.5H9"
);
sign!(
    TABLE,
    "ribbon-table",
    "M2.5 3H13.5V13H2.5ZM2.5 6.5H13.5M2.5 9.8H13.5M7 3V13"
);
sign!(
    PICTURE,
    "ribbon-picture",
    "M2.5 3H13.5V13H2.5ZM2.5 11L6 7.5L9 10.5L11 8.5L13.5 11M10.5 5.5H10.6"
);
sign!(LINE, "ribbon-line", "M2 8H14");
sign!(
    SEND,
    "ribbon-send",
    "M2 8L14 2.5L10 13.5L7.5 9ZM7.5 9L14 2.5"
);
sign!(
    LINK,
    "ribbon-link",
    "M7 9A2.8 2.8 0 0 0 11 9L13 7A2.8 2.8 0 0 0 9 3L8 4M9 7A2.8 2.8 0 0 0 5 7L3 9A2.8 2.8 0 0 0 7 13L8 12"
);

sign!(
    PRINT,
    "ribbon-print",
    "M4.5 6V2.5H11.5V6M4.5 11H2.5V6H13.5V11H11.5M4.5 9H11.5V13.5H4.5Z"
);

/// The widths to choose from; the first has all the room.
const WIDTHS: [(&str, Option<f32>); 4] = [
    ("Full", None),
    ("800", Some(800.0)),
    ("650", Some(650.0)),
    ("480", Some(480.0)),
];

/// The state of the page.
pub struct Desk {
    ribbon: RibbonState,
    width: usize,
    bold: bool,
    italic: bool,
    size: &'static str,
    align: &'static str,
    grid: bool,
    lines: usize,
    said: String,
}

impl Desk {
    /// The page as it starts.
    pub fn new() -> Desk {
        Desk {
            ribbon: RibbonState::new("ribbon", Id::new("start")),
            width: 0,
            bold: true,
            italic: false,
            size: "size-medium",
            align: "align-left",
            grid: false,
            lines: 3,
            said: "Choose a command, or make the editor narrower.".into(),
        }
    }

    fn event(&mut self, event: &RibbonEvent) {
        self.said = match event {
            RibbonEvent::Chosen(id) => {
                self.command(id.as_str());
                format!("Chosen: {id}")
            }
            RibbonEvent::TabShown(id) => format!("The tab {id} shows."),
            RibbonEvent::Collapsed(true) => "Only the tabs show.".into(),
            RibbonEvent::Collapsed(false) => "The commands show again.".into(),
            // What a later version adds.
            _ => return,
        };
    }

    fn command(&mut self, id: &str) {
        match id {
            "bold" => self.bold = !self.bold,
            "italic" => self.italic = !self.italic,
            "grid" => self.grid = !self.grid,
            "paste" => self.lines = (self.lines + 1).min(LINES.len()),
            "cut" => self.lines = self.lines.saturating_sub(1),
            _ => {}
        }
        let known = |all: [&'static str; 3]| all.into_iter().find(|one| *one == id);
        self.size = known(SIZES).unwrap_or(self.size);
        self.align = known(ALIGNS).unwrap_or(self.align);
    }
}

const SIZES: [&str; 3] = ["size-small", "size-medium", "size-large"];
const ALIGNS: [&str; 3] = ["align-left", "align-center", "align-right"];
const LINES: [&str; 5] = [
    "From Monday on we open at six in the morning.",
    "On Saturdays there is fresh plum cake.",
    "Orders for the weekend are welcome until Thursday.",
    "Our rye bread won the prize of the harbour fair.",
    "Bring your own bag and save the paper.",
];

fn choices(ids: [&'static str; 3], labels: [&str; 3], now: &str) -> [ToolChoice; 3] {
    let both: [usize; 3] = [0, 1, 2];
    both.map(|at| {
        let mut choice = ToolChoice::new(Id::new(ids[at]), labels[at]);
        choice.checked = Some(ids[at] == now);
        choice
    })
}

fn start(desk: &Desk) -> RibbonTab {
    let action = |id: &'static str, label, icon| RibbonItem::action(Id::new(id), label, icon);
    let switch =
        |id: &'static str, label, icon, on| RibbonItem::switch(Id::new(id), label, icon, on);
    let sizes = choices(SIZES, ["Small", "Medium", "Large"], desk.size);
    let aligns = choices(ALIGNS, ["Left", "Center", "Right"], desk.align);
    let clipboard = [
        action("paste", "Paste", &PASTE)
            .large()
            .disabled(desk.lines == LINES.len()),
        action("cut", "Cut", &CUT).disabled(desk.lines == 0),
        action("copy", "Copy", &glyphs::COPY).disabled(desk.lines == 0),
    ];
    let font = [
        switch("bold", "Bold", &BOLD, desk.bold),
        switch("italic", "Italic", &ITALIC, desk.italic),
        RibbonItem::menu(Id::new("size"), "Text size", &SIZE, sizes),
    ];
    let paragraph = [
        RibbonItem::menu(Id::new("align"), "Text alignment", &ALIGN, aligns),
        switch("grid", "Frame", &TABLE, desk.grid),
        action("line", "Dividing line", &LINE),
    ];
    let find = [
        action("find", "Find", &glyphs::SEARCH).large(),
        action("replace", "Replace", &glyphs::ARROW_RIGHT),
        action("mark", "Mark all", &glyphs::STAR),
    ];
    let help = [
        action("spelling", "Spelling", &glyphs::CHECK).large(),
        action("words", "Count words", &glyphs::INFO),
        action("lock", "Lock the text", &glyphs::LOCK),
    ];
    let share = [
        action("send", "Send", &SEND).large(),
        action("link", "Copy link", &LINK),
        action("print", "Print", &PRINT),
    ];
    RibbonTab::new(
        Id::new("start"),
        "Start",
        [
            RibbonGroup::new(Id::new("clipboard"), "Clipboard", clipboard).keep(2),
            RibbonGroup::new(Id::new("font"), "Font", font).keep(2),
            RibbonGroup::new(Id::new("paragraph"), "Paragraph", paragraph).keep(1),
            RibbonGroup::new(Id::new("search"), "Search", find),
            RibbonGroup::new(Id::new("check"), "Check", help),
            RibbonGroup::new(Id::new("share"), "Share", share),
        ],
    )
}

fn further(desk: &Desk) -> [RibbonTab; 2] {
    let action = |id: &'static str, label, icon| RibbonItem::action(Id::new(id), label, icon);
    let parts = [
        action("table", "Table", &TABLE).large(),
        action("picture", "Picture", &PICTURE).large(),
        action("line", "Line", &LINE),
        action("date", "Date", &glyphs::CALENDAR),
        action("time", "Time", &glyphs::CLOCK),
    ];
    let grid = RibbonItem::switch(Id::new("grid"), "Frame", &TABLE, desk.grid);
    [
        RibbonTab::new(
            Id::new("insert"),
            "Insert",
            [RibbonGroup::new(Id::new("parts"), "Parts", parts)],
        ),
        RibbonTab::new(
            Id::new("view"),
            "View",
            [RibbonGroup::new(Id::new("show"), "Show", [grid])],
        ),
    ]
}

/// The notice, as the commands set it.
fn notice(desk: &Desk, k: &Kit) -> El {
    let mut font = match desk.size {
        "size-small" => k.ty.small,
        "size-large" => {
            let roles = k.ext::<Design>().text;
            roles.style(roles.h5)
        }
        _ => k.ty.body,
    };
    if desk.bold {
        font.weight = k.ty.body_medium.weight;
    }
    font.italic = desk.italic;
    let lines = LINES[..desk.lines].iter();
    let lines = lines.map(|words| {
        text(*words)
            .font(font)
            .color(k.c.text_base)
            .wrap()
            .selectable(true)
            .selection_color(k.selection())
    });
    let body = col()
        .selection_group(true)
        .w_full()
        .gap(space::of(k).group)
        .padding(space::of(k).section)
        .children(lines);
    let body = match desk.align {
        "align-center" => body.items_center(),
        "align-right" => body.items_end(),
        _ => body.items_start(),
    };
    let frame = if desk.grid {
        k.c.border_focus
    } else {
        k.c.border_muted
    };
    el().w_full()
        .padding(space::of(k).section)
        .child(body.radius(k.radius.md).border(1.0, frame))
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let desk = &state.editor;
    let [insert, view] = further(desk);
    let ribbon = Ribbon::new(
        "Notice",
        [start(desk), insert, view],
        |g: &Gallery| &g.editor.ribbon,
        |g: &mut Gallery| &mut g.editor.ribbon,
    )
    .on_event(|g, event, _| g.editor.event(&event))
    .build(state, k, &mut state.layers.borrow_mut());
    let names = WIDTHS.map(|(name, _)| name);
    let mut widths = SegmentedControl::new(&names, Some(desk.width))
        .key("ribbon-width")
        .label("Width of the editor")
        .fit()
        .on_pick(|g: &mut Gallery, at, _| g.editor.width = at);
    for at in 0..WIDTHS.len() {
        widths = widths.segment_key(at, format!("ribbon-width/{at}"));
    }
    let widths = widths.build(k);
    let reset = button(k, "ribbon-reset", "Reset", |g| *g.editor = Desk::new());
    let said = layout::status(k, "ribbon/said", &desk.said)
        .wrap()
        .shrink()
        .min_w(0.0);
    let mut editor = col()
        .key("ribbon-editor")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .radius(k.radius.xl)
        .fill(k.c.bg_base)
        .border(k.ext::<Design>().shape.line, k.c.border_muted)
        .padding(k.ext::<Design>().shape.line)
        .clip_rounded(k.radius.xl)
        .child(ribbon)
        .child(
            el().w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(notice(desk, k)),
        );
    if let Some((_, Some(width))) = WIDTHS.get(desk.width) {
        editor = editor.max_w(*width);
    }
    let main = row().w_full().h_full().items_stretch().child(editor);
    layout::work(
        k,
        Some(layout::controls(k, [widths, reset, said])),
        main,
        None,
    )
}
