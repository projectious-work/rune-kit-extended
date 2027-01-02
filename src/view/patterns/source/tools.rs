//! What the editor of a text and that of a table have in common: a name with buttons, and a line that
//! says whether what is written can be drawn.

use crate::view::tokens::Readable;
use rune::{El, Icon, TxHandler, col, row, text as words};
use rune_kit::{IconButton, IconButtonVariant, Kit};

use crate::view::messages::{SourceMessages, fill};
use crate::view::tokens::{caption, measures};

/// A button beside the name.
pub(in crate::view) struct Tool {
    pub(in crate::view) id: &'static str,
    pub(in crate::view) sign: &'static Icon,
    pub(in crate::view) name: String,
    /// What it does; without it the button is off.
    pub(in crate::view) press: Option<TxHandler>,
    /// For a button that opens something: whether that is open.
    pub(in crate::view) open: Option<bool>,
}

/// The name `label` and its buttons.
pub(in crate::view) fn head(
    key: &str,
    label: &str,
    tools: Vec<Tool>,
    texts: &SourceMessages,
    kit: &Kit,
) -> El {
    let layout = measures(kit);
    let name = words(label.to_owned())
        .readable(kit)
        .font(kit.ty.ui_medium)
        .color(kit.c.text_strong)
        .grow(1.0)
        .max_w_full()
        .wrap();
    let buttons = tools.into_iter().map(|tool| {
        let button = IconButton::new(tool.sign)
            .variant(IconButtonVariant::Ghost)
            .side(layout.target.max(layout.size.row))
            .help(tool.name.clone())
            .press_on_return(true);
        let button = match tool.press {
            Some(press) => button.on_press(press),
            None => button.disabled(true),
        };
        let button = button.build(kit).key(format!("{key}/{}", tool.id));
        let button = button.label(tool.name);
        match tool.open {
            Some(open) => button.expanded(open),
            None => button,
        }
    });
    let line = row()
        .key(format!("{key}/tools"))
        .role("toolbar")
        .label(fill(&texts.tools, &[("label", label)]))
        .focus_group()
        .gap(layout.space.related)
        .children(buttons.collect::<Vec<_>>());
    // The buttons go below a name that has no room beside them.
    row()
        .self_stretch()
        .flex_wrap()
        .items_center()
        .gap(layout.space.related)
        .child(name)
        .child(line)
}

/// The line below: the mistake, or that there is none.
pub(in crate::view) fn status(
    key: &str,
    mistake: Option<String>,
    drawn: bool,
    texts: &SourceMessages,
    kit: &Kit,
) -> El {
    match mistake {
        Some(mistake) => {
            // Some words end with an example.
            let end = if mistake.ends_with(['.', '!', '?']) {
                ""
            } else {
                "."
            };
            let kept = if drawn { "" } else { texts.kept.as_str() };
            let words = format!("{mistake}{end} {kept}");
            line(key, words.trim_end().to_owned(), true, kit)
        }
        None => line(key, texts.fine.clone(), false, kit),
    }
}

/// A line below a text or table that is told when it changes, in red if something is `wrong`.
pub(in crate::view) fn line(key: &str, line: String, wrong: bool, kit: &Kit) -> El {
    let color = if wrong {
        kit.c.danger.fg
    } else {
        kit.c.text_muted
    };
    col().self_stretch().child(
        words(line.clone())
            .readable(kit)
            .font(caption(kit))
            .color(color)
            .wrap()
            .key(format!("{key}/status"))
            .role("status")
            .label(line),
    )
}
