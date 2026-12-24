//! Starting points for application layouts on Rune Kit's `SplitView` and `MasterDetail`.

use rune::El;
use rune_kit::{Kit, MasterDetail, SplitView};

use crate::view::messages::Messages;

/// The width that the main pane keeps before the side panes step aside, in points.
const MAIN_WIDTH: f32 = 480.0;

/// A `SplitView` around `main` whose panes can be resized by keyboard and are named from
/// [`Messages`]. The host adds its sidebar, inspector and toolbar and calls `build`.
pub fn application_shell(main: El, kit: &Kit) -> SplitView {
    let messages = kit.ext::<Messages>();
    SplitView::new(main)
        .grip_tab_stop(true)
        .grip_labels(
            messages.shell_resize_sidebar.clone(),
            messages.shell_resize_inspector.clone(),
        )
        .region_labels(
            messages.shell_sidebar.clone(),
            messages.shell_inspector.clone(),
        )
        .main_min_width(MAIN_WIDTH)
}

/// A list beside the detail of its chosen item; in a narrow window the detail goes below.
pub fn list_and_detail(key: impl Into<String>, list: El, detail: El, kit: &Kit) -> El {
    MasterDetail::new(list, detail).key(key).build(kit)
}
