//! The line of buttons of both editors.

use rune::{El, Icon, TxHandler, row};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit};

use crate::view::messages::EditorMessages;
use crate::view::tokens::measures;

/// A toolbar of groups of buttons; one stop of the Tab key, with the arrows between them.
pub(super) fn line(
    kit: &Kit,
    key: String,
    groups: impl IntoIterator<Item = Vec<El>>,
    scrolls: bool,
) -> El {
    let layout = measures(kit);
    let groups = groups.into_iter().map(|group| {
        row()
            .items_center()
            .gap(layout.space.related)
            .children(group)
    });
    let line = row()
        .key(key)
        .role("toolbar")
        .label(kit.ext::<EditorMessages>().toolbar.clone())
        .focus_group()
        .focus_group_memory(true)
        .items_center()
        .gap(layout.space.group);
    if scrolls {
        // The scrolling line clips at its edge; the focus rings need room.
        let groups = groups.map(|group| group.shrink_by(0.0));
        line.children(groups)
            .self_stretch()
            .padding(layout.ring())
            .scroll_x()
            .scroll_edge_fade(layout.space.group)
    } else {
        line.children(groups).flex_wrap()
    }
}

/// A button of a toolbar with a sign; `on` says whether it is pressed in, if it can be.
pub(super) fn tool(
    kit: &Kit,
    key: String,
    icon: &'static Icon,
    name: &str,
    [on, live]: [Option<bool>; 2],
    press: TxHandler,
) -> El {
    let mut button = IconButton::new(icon)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .help(name)
        .press_on_return(true)
        .disabled(live == Some(false))
        .on_press(press);
    if let Some(on) = on {
        button = button.pressed(on);
    }
    button.build(kit).key(key).label(name.to_owned())
}
