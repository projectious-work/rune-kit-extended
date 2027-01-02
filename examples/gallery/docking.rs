//! The page `docking` (`docking@v1`): the panels of a made-up editor for a web page, which the user
//! arranges. The gallery is the host: it keeps the arrangement and opens the windows for groups that
//! leave the area.

use rune::{Cx, El, ScrollSpec, SharedWindowSpec, Tx, WindowHandle, col, row, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune_kit::{self, Kit, glyphs, shell};
use rune_kit_extended::view::tokens::{Design, TypeStyle};
use rune_kit_extended::view::workbench::{
    Docking, DockingEvent, DockingLayout, DockingNode, DockingState, FloatPlace, FloatingGroup,
    GroupId, PanelAxis, PanelGroup,
};

use super::patterns::button;
use super::{Gallery, layout, platform, space};

/// The identity and the title of each panel.
const PANELS: [(&str, &str); 6] = [
    ("files", "Files"),
    ("outline", "Outline"),
    ("source", "Source"),
    ("preview", "Preview"),
    ("checks", "Checks"),
    ("notes", "Notes"),
];
const FILES: [(&str, &str); 6] = [
    ("index.md", "4 KB"),
    ("prices.md", "2 KB"),
    ("contact.md", "1 KB"),
    ("team.md", "3 KB"),
    ("style.css", "11 KB"),
    ("logo.svg", "6 KB"),
];
const OUTLINE: [&str; 2] = ["A bakery in the harbour", "Opening hours"];
const SOURCE: [&str; 9] = [
    "# A bakery in the harbour",
    "",
    "We bake with flour from the region,",
    "every day but Sunday.",
    "",
    "## Opening hours",
    "",
    "Monday to Friday, 6 to 18",
    "Saturday, 7 to 14",
];
const CHECKS: [(&str, &str); 3] = [
    ("Links", "All 12 links work"),
    ("Pictures", "logo.svg has no description"),
    ("Size", "The page loads 38 KB"),
];
const NOTES: [&str; 2] = [
    "Ask Ines for a photo of the oven.",
    "Say on the page that the shop has two steps at the door.",
];
/// The size at which a window for a group opens, and its smallest.
const WINDOW: (f32, f32) = (560.0, 420.0);
const SMALLEST: (f32, f32) = (240.0, 200.0);
/// What the key of such a window begins with; the number of the group follows.
const KEY: &str = "docking-";

/// The state of the page.
pub struct Desk {
    state: DockingState,
    /// The windows that are open.
    windows: Vec<(GroupId, WindowHandle)>,
    said: String,
}

/// How the page starts: files and outline in tabs, the source beside its preview, the checks
/// below, the notes floating.
fn start() -> DockingLayout {
    let id = Id::new;
    let editor = DockingNode::split(
        PanelAxis::Horizontal,
        0.5,
        PanelGroup::new(2, id("source"), []).into(),
        PanelGroup::new(3, id("preview"), []).into(),
    );
    let right = DockingNode::split(
        PanelAxis::Vertical,
        0.7,
        editor,
        PanelGroup::new(4, id("checks"), []).into(),
    );
    let mut layout = DockingLayout::new(Some(DockingNode::split(
        PanelAxis::Horizontal,
        0.27,
        PanelGroup::new(1, id("files"), [id("outline")]).into(),
        right,
    )));
    layout.floating.push(FloatingGroup {
        group: PanelGroup::new(5, id("notes"), []),
        place: FloatPlace {
            x: 600.0,
            y: 232.0,
            width: 310.0,
            height: 170.0,
        },
    });
    layout
}

impl Desk {
    /// The page as it starts. `None` would be a mistake in this file.
    pub fn new() -> Option<Desk> {
        let panels = PANELS.map(|(id, _)| Id::new(id));
        Some(Desk {
            state: DockingState::new("docking", panels, start()).ok()?,
            windows: Vec::new(),
            said: "Drag a tab to an edge or onto other tabs, or use the button beside the tabs."
                .into(),
        })
    }

    fn reset(&mut self) {
        for (_, window) in self.windows.drain(..) {
            window.close();
        }
        // The panels are those of the start.
        let _ = self.state.set_layout(start());
        let _ = self.state.maximize(None);
        self.said = "The panels stand as at the start.".into();
    }

    /// The titles of the panels of a group.
    fn names(&self, group: GroupId) -> String {
        let found = self.state.layout().find(group);
        let panels = found.map(|g| g.panels.as_slice()).unwrap_or_default();
        let titles: Vec<&str> = panels.iter().map(title).collect();
        titles.join(", ")
    }

    fn event(&mut self, event: DockingEvent, tx: &mut Tx) {
        match event {
            DockingEvent::WindowOpened(group) => {
                let names = self.names(group);
                self.said = format!("In a window: {names}");
                let key = format!("{KEY}{}", group.0);
                let spec = SharedWindowSpec::new(key, names, WINDOW, window)
                    .min_size(SMALLEST)
                    .on_close(closed);
                self.windows.push((group, tx.open_shared_window(spec)));
            }
            DockingEvent::WindowClosed(group) => {
                self.windows.retain(|(id, window)| {
                    if *id == group {
                        window.close();
                    }
                    *id != group
                });
            }
            DockingEvent::MaximizedChanged(Some(group)) => {
                self.said = format!("Alone: {}", self.names(group));
            }
            DockingEvent::MaximizedChanged(None) => self.said = "All panels are shown.".into(),
            DockingEvent::LayoutChanged(layout) => {
                self.said = format!(
                    "Groups: {} docked, {} floating, {} in windows",
                    layout.docked().len(),
                    layout.floating.len(),
                    layout.windows.len()
                );
            }
            // What a later version adds.
            _ => {}
        }
    }
}

fn title(panel: &Id) -> &'static str {
    let found = PANELS.iter().find(|(id, _)| *id == panel.as_str());
    found.map_or("", |(_, title)| title)
}

/// The group whose window this is.
fn group_of(key: Option<&str>) -> Option<GroupId> {
    key?.strip_prefix(KEY)?.parse().ok().map(GroupId)
}

/// The user closed a window: its panels are docked again.
fn closed(s: &mut Gallery, tx: &mut Tx) {
    if let (Some(group), Some(desk)) = (group_of(tx.window_key()), &mut s.docking) {
        desk.state.window_closed(group);
        desk.windows.retain(|(id, _)| *id != group);
    }
}

// These run only while the page has a state.
fn own(g: &Gallery) -> &DockingState {
    g.docking
        .as_ref()
        .map_or_else(|| unreachable!(), |desk| &desk.state)
}

fn own_mut(g: &mut Gallery) -> &mut DockingState {
    g.docking
        .as_mut()
        .map_or_else(|| unreachable!(), |desk| &mut desk.state)
}

/// The docking area with the panels of the page; also draws the windows.
fn docking() -> Docking<'static, Gallery> {
    let mut docking = Docking::new("Web page", own, own_mut, panel)
        // A browser shows one window.
        .windows(!platform::BROWSER)
        .on_event(|g: &mut Gallery, event, tx| {
            if let Some(desk) = &mut g.docking {
                desk.event(event, tx);
            }
        });
    for (id, title) in PANELS {
        docking = docking.title(Id::new(id), title);
    }
    docking
        .icon(Id::new("files"), &glyphs::FOLDER)
        .icon(Id::new("outline"), &shell::SIDEBAR)
        .icon(Id::new("source"), &glyphs::FILE_CODE)
        .icon(Id::new("preview"), &glyphs::EYE)
        .icon(Id::new("checks"), &glyphs::CIRCLE_CHECK)
        .icon(Id::new("notes"), &glyphs::FILE_TEXT)
}

/// What a window of a group shows.
fn window(state: &Gallery, cx: &mut Cx<Gallery>) -> El {
    let k = state.kit_with(cx.system_increased_contrast());
    cx.zoom(state.zoom());
    let mut layer = Vec::new();
    let group = group_of(cx.window_key()).filter(|_| state.docking.is_some());
    let body = group.map(|group| docking().build_window(group, state, &k, &mut layer));
    let page = col().w_full().h_full().fill(k.c.bg_base).children(body);
    rune_kit::root(page, layer)
}

/// The content of a panel, which scrolls where its group is small.
fn panel(id: &Id, k: &Kit) -> El {
    let space = space::of(k);
    let body = col().w_full().padding(space.s4);
    let body = match id.as_str() {
        "files" => body.gap(space.related).children(pairs(k, &FILES)),
        "outline" => body
            .gap(space.related)
            .children(OUTLINE.map(|words| line(k, words))),
        "source" => body.children((1..).zip(SOURCE).map(|(at, words)| source(k, at, words))),
        "preview" => body.gap(space.group).children(preview(k)),
        "checks" => body.gap(space.related).children(pairs(k, &CHECKS)),
        _ => body
            .gap(space.group)
            .children(NOTES.map(|words| line(k, words))),
    };
    col()
        .key(format!("docking-{id}"))
        .selection_group(true)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(body)
}

/// A line of the source with its number, which is neither selected nor read out.
fn source(k: &Kit, at: usize, words: &'static str) -> El {
    let roles = k.ext::<Design>().text;
    let style = roles.style(roles.code);
    let words = if words.is_empty() { " " } else { words };
    let number = text(at.to_string())
        .font(style)
        .color(k.c.text_faint)
        .w(2.0 * style.size)
        .a11y_hidden();
    let words = text(words)
        .font(style)
        .color(k.c.text_base)
        .grow(1.0)
        .w(0.0)
        .wrap()
        .selectable(true)
        .selection_color(k.selection());
    row().w_full().child(number).child(words)
}

fn line(k: &Kit, words: &'static str) -> El {
    text(words)
        .font(k.ty.body)
        .color(k.c.text_base)
        .wrap()
        .selectable(true)
        .selection_color(k.selection())
}

/// Names with what belongs to them at the right.
fn pairs(k: &Kit, all: &[(&'static str, &'static str)]) -> Vec<El> {
    let pair = |(name, words): &(&'static str, &'static str)| {
        row()
            .w_full()
            .gap(space::of(k).group)
            .justify_between()
            .items_start()
            .child(line(k, name))
            .child(line(k, words).color(k.c.text_muted).shrink().min_w(0.0))
    };
    all.iter().map(pair).collect()
}

/// The page that the source makes.
fn preview(k: &Kit) -> Vec<El> {
    let roles = k.ext::<Design>().text;
    let heading = |words: &'static str, style: TypeStyle| {
        text(words)
            .font(roles.style(style))
            .color(k.c.text_base)
            .wrap()
            .role("heading")
            .selectable(true)
            .selection_color(k.selection())
    };
    let quiet = |words: &'static str| line(k, words).color(k.c.text_muted);
    vec![
        heading("A bakery in the harbour", roles.h3),
        quiet("We bake with flour from the region, every day but Sunday."),
        heading("Opening hours", roles.h5),
        quiet("Monday to Friday, 6 to 18. Saturday, 7 to 14."),
    ]
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let Some(desk) = &state.docking else {
        return col();
    };
    let area = docking().build(state, k, &mut state.layers.borrow_mut());
    let reset = button(k, "docking-reset", "Reset the panels", |g| {
        if let Some(desk) = &mut g.docking {
            desk.reset();
        }
    });
    let said = layout::status(k, "docking/said", &desk.said)
        .wrap()
        .shrink()
        .min_w(0.0);
    layout::work(k, Some(layout::controls(k, [reset, said])), area, None)
}
