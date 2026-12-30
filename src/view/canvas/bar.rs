//! The line of tools above a canvas.

use std::rc::Rc;

use rune::{El, Icon};
use rune_kit::Kit;

use super::command::CanvasCommand;
use super::state::CanvasState;
use super::tool::CanvasTool;
use super::view::Link;
use crate::model::base::Id;
use crate::view::patterns::signs::{REDO, UNDO};
use crate::view::patterns::{FoldedLine, ToolItem};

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
    let tools = CanvasTool::ALL.into_iter().filter(|tool| {
        let looks = matches!(tool, CanvasTool::Hand | CanvasTool::Laser);
        (looks || !reads) && (*tool != CanvasTool::Image || link.emit.is_some())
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
    if !state.reads {
        let more = [
            (
                "keep-tool",
                &messages.keep_tool,
                state.keeps,
                "Q",
                C::KeepTool,
            ),
            ("grid", &messages.grid, state.grid, "Ctrl+'", C::Grid),
            ("snap", &messages.snap, state.snaps, "Alt+S", C::Snap),
        ];
        for (part, name, on, keys, command) in more {
            let item = ToolItem::switch(id(part), name.clone(), on);
            add(item.in_menu().shortcut(keys), command);
        }
        let item = ToolItem::action(id("choose-all"), messages.choose_all.clone());
        add(item.in_menu().shortcut("Ctrl+A"), C::ChooseAll);
    }
    let keys = ToolItem::action(id("keys"), messages.keys.clone());
    add(keys.in_menu().shortcut("?"), C::Help);
    line.build(&state.tools, kit, layer)
}
