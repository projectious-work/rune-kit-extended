//! The line of tools above a canvas.

use std::rc::Rc;

use rune::{El, Icon, row};
use rune_kit::Kit;

use super::command::CanvasCommand;
use super::panel::CanvasPanel;
use super::presence;
use super::state::CanvasState;
use super::tool::CanvasTool;
use super::view::Link;
use crate::model::base::Id;
use crate::view::messages::{
    CanvasCreateMessages, CanvasLibraryMessages, CanvasLookMessages, CanvasMessages,
    CanvasPokerMessages, CanvasPresenceMessages, CanvasRemarkMessages, CanvasSlidesMessages,
    CanvasVoteMessages, CommentMessages,
};
use crate::view::patterns::signs::{REDO, UNDO};
use crate::view::patterns::{FoldedLine, ToolItem};
use crate::view::tokens::measures;

static CLOSER: Icon = Icon {
    name: "canvas-zoom-in",
    view: 16.0,
    body: r#"<path d="M8 3.2V12.8M3.2 8H12.8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" fill="none"/>"#,
};
static FARTHER: Icon = Icon {
    name: "canvas-zoom-out",
    view: 16.0,
    body: r#"<path d="M3.2 8H12.8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" fill="none"/>"#,
};
static ALL: Icon = Icon {
    name: "canvas-show-all",
    view: 16.0,
    body: r#"<path d="M2.6 6V2.6H6M10 2.6H13.4V6M13.4 10V13.4H10M6 13.4H2.6V10" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

static INSERT: Icon = Icon {
    name: "canvas-insert",
    view: 16.0,
    body: r#"<path d="M5 2.2H11A2.8 2.8 0 0 1 13.8 5V11A2.8 2.8 0 0 1 11 13.8H5A2.8 2.8 0 0 1 2.2 11V5A2.8 2.8 0 0 1 5 2.2ZM8 5.2V10.8M5.2 8H10.8" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
/// Three controls, each at another place.
static LOOK: Icon = Icon {
    name: "canvas-look",
    view: 16.0,
    body: r#"<path d="M2.2 4H7.4M10.6 4H13.8M2.2 8H3.9M7.1 8H13.8M2.2 12H8.9M12.1 12H13.8M9 2.4A1.6 1.6 0 1 1 9 5.6A1.6 1.6 0 1 1 9 2.4ZM5.5 6.4A1.6 1.6 0 1 1 5.5 9.6A1.6 1.6 0 1 1 5.5 6.4ZM10.5 10.4A1.6 1.6 0 1 1 10.5 13.6A1.6 1.6 0 1 1 10.5 10.4Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// The habits of drawing that can be turned on and off, and choosing all.
fn habits(state: &CanvasState, messages: &CanvasMessages) -> Vec<(ToolItem, CanvasCommand)> {
    use CanvasCommand as C;
    if state.reads {
        return Vec::new();
    }
    let keeps = ("keep-tool", &messages.keep_tool, state.keeps, "Q");
    let grid = ("grid", &messages.grid, state.grid, "Ctrl+'");
    let snap = ("snap", &messages.snap, state.snaps, "Alt+S");
    let all = [(keeps, C::KeepTool), (grid, C::Grid), (snap, C::Snap)];
    let mut items: Vec<(ToolItem, CanvasCommand)> = all
        .into_iter()
        .map(|((part, name, on, keys), command)| {
            let item = ToolItem::switch(Id::new(part), name.clone(), on);
            (item.shortcut(keys), command)
        })
        .collect();
    let all = ToolItem::action(Id::new("choose-all"), messages.choose_all.clone());
    items.push((all.shortcut("Ctrl+A"), C::ChooseAll));
    items
}

/// The tools with the people at their end, if others are there.
fn beside_people<S: 'static>(
    line: El,
    link: &Link<S>,
    state: &CanvasState,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    match presence::bar(link, state, kit, layer) {
        None => line,
        Some(people) => row()
            .w_full()
            .items_center()
            .gap(measures(kit).space.related)
            .child(line.grow(1.0).min_w(0.0))
            .child(people),
    }
}

/// What there is to do with the others, while some are there.
fn together(state: &CanvasState, kit: &Kit) -> Vec<(ToolItem, CanvasCommand)> {
    if state.people().others().next().is_none() {
        return Vec::new();
    }
    let words = kit.ext::<CanvasPresenceMessages>();
    let id = |part: &str| Id::new(part);
    let shows = ToolItem::switch(id("others"), words.show.clone(), !state.others_are_hidden());
    let gather = ToolItem::action(id("gather"), words.gather.clone());
    vec![
        (shows.shortcut("U"), CanvasCommand::Others),
        (gather, CanvasCommand::Gather),
    ]
}

/// The panels for what people do together: the comments, planning poker and the session.
fn meeting(state: &CanvasState, kit: &Kit) -> Vec<(ToolItem, CanvasCommand)> {
    use CanvasCommand as C;
    let id = |part: &str| Id::new(part);
    let panel = |part: &str, name: &str, panel: CanvasPanel| {
        ToolItem::switch(id(part), name.to_owned(), state.panel_is_open(panel))
    };
    let mut items = Vec::new();
    let mut add = |item: ToolItem, command: CanvasCommand| items.push((item, command));
    #[cfg(feature = "canvas-comments")]
    if state.hears() {
        let name = &kit.ext::<CommentMessages>().title;
        let list = panel("show-remarks", name, CanvasPanel::Remarks);
        add(list.in_menu(), C::Panel(CanvasPanel::Remarks));
        let name = kit.ext::<CanvasRemarkMessages>().show.clone();
        let marks = ToolItem::switch(id("show-marks"), name, !state.talk.hidden);
        add(marks.in_menu().shortcut("Shift+C"), C::ShowComments);
    }
    #[cfg(feature = "canvas-poker")]
    {
        let poker = &kit.ext::<CanvasPokerMessages>().title;
        let poker = panel("show-poker", poker, CanvasPanel::Poker);
        add(poker.in_menu(), C::Panel(CanvasPanel::Poker));
    }
    #[cfg(feature = "canvas-session")]
    {
        let name = &kit.ext::<CanvasVoteMessages>().session;
        let session =
            panel("show-session", name, CanvasPanel::Session).icon_only(&super::timer::CLOCK);
        add(
            session.keep(4).group(2).shortcut("Shift+T"),
            C::Panel(CanvasPanel::Session),
        );
    }
    items
}

pub(super) fn toolbar<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    use CanvasCommand as C;
    let messages = &link.messages;
    let get_mut = link.get_mut;
    let mut line = FoldedLine::new(&link.key, messages.toolbar.clone(), move |s: &mut S| {
        &mut get_mut(s).tools
    });
    let id = Id::new;
    let mut add = |item: ToolItem, command: CanvasCommand| {
        let link = link.clone();
        line.add(
            item,
            Rc::new(move |s, tx| {
                link.run(s, command, tx);
            }),
        );
    };
    if !state.reads {
        let undo = ToolItem::action(id("undo"), messages.undo.clone()).icon_only(&UNDO);
        add(undo.keep(7).ended(!state.can_undo()), C::Undo);
        let redo = ToolItem::action(id("redo"), messages.redo.clone()).icon_only(&REDO);
        add(redo.keep(3).ended(!state.can_redo()), C::Redo);
    }
    let reads = state.reads;
    let panel = |part: &'static str, name: &str, panel: CanvasPanel| {
        ToolItem::switch(id(part), name.to_owned(), state.panel_is_open(panel))
    };
    if !reads {
        #[cfg(feature = "canvas-create")]
        {
            let name = &kit.ext::<CanvasCreateMessages>().title;
            let insert = panel("insert", name, CanvasPanel::Create).icon_only(&INSERT);
            add(insert.keep(9).shortcut("+"), C::Panel(CanvasPanel::Create));
        }
        let name = &kit.ext::<CanvasLookMessages>().look;
        let look = panel("show-look", name, CanvasPanel::Look).icon_only(&LOOK);
        add(look.keep(8).shortcut("S"), C::Panel(CanvasPanel::Look));
    }
    let tools = CanvasTool::ALL.into_iter().filter(|tool| {
        let looks = matches!(
            tool,
            CanvasTool::Hand | CanvasTool::Laser | CanvasTool::Comment
        );
        (*tool != CanvasTool::Comment || state.talks())
            && (looks || !reads)
            && (*tool != CanvasTool::Image || link.emit.is_some())
    });
    for tool in tools {
        let on = state.tool == tool;
        let item = ToolItem::switch(id(tool.part()), tool.name(messages).clone(), on)
            .icon_only(tool.icon())
            .shortcut(tool.keys().0.to_ascii_uppercase().to_string())
            // The tool that is taken stays to be seen.
            .keep(if on { 10 } else { tool.rank() });
        add(item, C::Take(tool));
    }
    let out = ToolItem::action(id("zoom-out"), messages.zoom_out.clone()).icon_only(&FARTHER);
    add(out.keep(1).group(1), C::ZoomOut);
    let scale = format!("{:.0} %", state.scale() * 100.0);
    add(ToolItem::note(id("scale"), scale), C::ZoomReset);
    let closer = ToolItem::action(id("zoom-in"), messages.zoom_in.clone()).icon_only(&CLOSER);
    add(closer.keep(1).group(1), C::ZoomIn);
    let all = ToolItem::action(id("show-all"), messages.show_all.clone()).icon_only(&ALL);
    add(all.keep(2).shortcut("Shift+1"), C::ShowAll);
    for (item, command) in habits(state, messages) {
        add(item.in_menu(), command);
    }
    #[cfg(feature = "canvas-library")]
    if !state.reads {
        let name = &kit.ext::<CanvasLibraryMessages>().title;
        let library = panel("show-library", name, CanvasPanel::Library);
        add(library.in_menu(), C::Panel(CanvasPanel::Library));
    }
    let look = ToolItem::action(id("find"), messages.find.clone());
    add(look.in_menu().shortcut("Ctrl+F"), C::Find);
    let words = kit.ext::<CanvasSlidesMessages>();
    #[cfg(feature = "canvas-slides")]
    {
        let slides = panel("show-slides", &words.slides, CanvasPanel::Slides);
        add(slides.in_menu(), C::Panel(CanvasPanel::Slides));
    }
    let contents = panel("show-contents", &words.contents, CanvasPanel::Contents);
    add(contents.in_menu(), C::Panel(CanvasPanel::Contents));
    for (item, command) in meeting(state, kit) {
        add(item, command);
    }
    let map = ToolItem::switch(id("show-map"), words.overview.clone(), state.panels.map);
    add(map.in_menu().shortcut("M"), C::Map);
    let keys = ToolItem::action(id("keys"), messages.keys.clone());
    add(keys.in_menu().shortcut("?"), C::Help);
    for (item, command) in together(state, kit) {
        add(item.in_menu(), command);
    }
    let line = line.build(&state.tools, kit, layer);
    beside_people(line, link, state, kit, layer)
}
