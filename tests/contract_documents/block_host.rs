//! A window with a block editor, for the tests of `block-editor@v1` and of working together in it.

use rune_kit_extended::model::editor::{BlockDocument, BlockId, BlockKind, BlockLimits};
use rune_kit_extended::rune::{Cx, El, Key, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::editor::{BlockEditor, BlockEditorEvent, BlockEditorState};
use rune_kit_extended::view::messages::EditorMessages;

use crate::common::{fits, light, press_at, root, window};
use crate::support;

pub struct Host {
    pub ed: BlockEditorState,
    pub heard: Vec<BlockEditorEvent>,
    pub handler: bool,
    pub stacked: bool,
    pub kit: Kit,
}

/// An editor with the document that this Markdown gives.
pub fn host(markdown: &str) -> Host {
    let mut ed = BlockEditorState::new("ed");
    ed.open_markdown(markdown)
        .expect("the document is within the limits");
    Host {
        ed,
        heard: Vec::new(),
        handler: true,
        stacked: false,
        kit: light(),
    }
}

pub fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let mut editor = BlockEditor::new(|s: &Host| &s.ed, |s: &mut Host| &mut s.ed)
        .stacked(s.stacked)
        .mentions(true)
        .save_button(true)
        .image_button(true);
    if s.handler {
        editor = editor.on_event(|s: &mut Host, event, _| s.heard.push(event));
    }
    let editor = editor.build(s, &s.kit, &mut layer);
    root(
        crate::common::page(vec![crate::common::rest(editor)]),
        layer,
    )
}

pub fn open(markdown: &str) -> Runtime<Host> {
    window(host(markdown), view)
}

/// An editor with one empty paragraph that has the focus.
pub fn blank() -> Runtime<Host> {
    let mut s = host("x");
    s.ed.open(BlockDocument::new([(BlockKind::Paragraph, 0, "".into())]))
        .expect("an empty paragraph fits");
    let mut rt = window(s, view);
    caret(&mut rt, 0, 0);
    rt
}

pub fn words() -> EditorMessages {
    light().ext::<EditorMessages>().into_owned()
}

pub fn limits(blocks: usize, text_bytes: usize, table_cells: usize) -> BlockLimits {
    BlockLimits {
        blocks,
        text_bytes,
        table_cells,
    }
}

/// The identity of the block at this place, from 0.
pub fn id(rt: &Runtime<Host>, n: usize) -> BlockId {
    rt.state.ed.document().blocks()[n].id
}

pub fn text_key(rt: &Runtime<Host>, n: usize) -> String {
    format!("ed/text/{}", id(rt, n).0)
}

pub fn cell_key(rt: &Runtime<Host>, n: usize, row: usize, column: usize) -> String {
    format!("ed/cell/{}/{row}/{column}", id(rt, n).0)
}

/// The focus in the block at this place, with the caret behind `at` letters of its first line.
pub fn caret(rt: &mut Runtime<Host>, n: usize, at: usize) {
    let key = text_key(rt, n);
    caret_in(rt, &key, at);
}

pub fn caret_in(rt: &mut Runtime<Host>, key: &str, at: usize) {
    support::click(rt, key);
    support::press(rt, Key::Home);
    for _ in 0..at {
        support::press(rt, Key::Right);
    }
}

/// These letters of the block are selected.
pub fn mark(rt: &mut Runtime<Host>, n: usize, letters: std::ops::Range<usize>) {
    caret(rt, n, letters.start);
    for _ in letters {
        support::press_with(rt, Key::Right, Mods::SHIFT);
    }
}

/// Presses the entry of an open menu or list whose name fits this message.
pub fn pick(rt: &mut Runtime<Host>, message: &str) {
    let roles = [
        "menuitem",
        "menuitemradio",
        "menuitemcheckbox",
        "option",
        "button",
        "radio",
    ];
    let found = rt.elements().into_iter().rfind(|e| {
        let name = e.accessible_name.as_deref().unwrap_or_default();
        !e.exiting && roles.contains(&e.role) && fits(message, name) && e.visible[3] > 0.5
    });
    let found = found.unwrap_or_else(|| panic!("{message} is not in the menu"));
    press_at(rt, found.visible);
}

/// Opens the menu of the block that has the caret and presses this entry.
pub fn menu(rt: &mut Runtime<Host>, message: &str) {
    support::click(rt, "ed/tools/block");
    pick(rt, message);
}

/// Each block in one line: its kind, its level and its words.
pub fn rows(rt: &Runtime<Host>) -> Vec<String> {
    rows_of(rt.state.ed.document())
}

pub fn rows_of(document: &BlockDocument) -> Vec<String> {
    let all = document.blocks().iter();
    all.map(|block| {
        let text = block.text.text();
        let depth = block.depth;
        match &block.kind {
            BlockKind::Paragraph => format!("p {text}"),
            BlockKind::Heading(level) => format!("h{level} {text}"),
            BlockKind::Bullet => format!("-{depth} {text}"),
            BlockKind::Numbered => format!("1{depth} {text}"),
            BlockKind::Task(false) => format!("o{depth} {text}"),
            BlockKind::Task(true) => format!("x{depth} {text}"),
            BlockKind::Quote => format!("> {text}"),
            BlockKind::Code { language } => format!("code {language} {text}"),
            BlockKind::Divider => "line".to_owned(),
            BlockKind::Image { address } => format!("image {address} {text}"),
            BlockKind::Table(table) => {
                let row = |row: usize| {
                    let cells = (0..table.columns()).filter_map(|column| table.cell(row, column));
                    let cells: Vec<&str> = cells.map(|cell| cell.text()).collect();
                    cells.join("|")
                };
                let rows: Vec<String> = (0..table.rows()).map(row).collect();
                format!("table {}", rows.join("/"))
            }
            _ => format!("other {text}"),
        }
    })
    .collect()
}
