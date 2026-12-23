//! The frame around the pages: navigation, header with the appearance, footer with the recording
//! (`GAL-002`, `GAL-008`, `GAL-009`, `GAL-032`, `GAL-038`).

use super::pages::{Appearance, PAGES, Page};
use super::{Gallery, platform, space};
use rune::{Current, Cx, El, FocusGroupMove, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{Button, ControlSize, Kit, ListRow, SegmentedControl, Switch};

/// The navigation list: one tab stop, Up and Down select a page.
pub fn navigation(state: &Gallery, k: &Kit) -> El {
    let entries = PAGES.map(|page| {
        let selected = page == state.page();
        let row = ListRow::new(page.title())
            .key(format!("nav/{}", page.id()))
            .control_size(ControlSize::Small)
            .selected(selected)
            .on_press(move |s: &mut Gallery| s.set_page(page))
            .build(k)
            .role("button")
            .a11y_selected(selected);
        // A browser passes on no selected state for a button, but it does pass on this.
        if selected {
            row.current(Current::Page)
        } else {
            row
        }
    });
    let list = col()
        .key("nav")
        .role("list")
        .label("Pages")
        .gap(space::XS)
        .focus_group()
        .on_focus_group_move(|s: &mut Gallery, moved: FocusGroupMove, _: &mut Tx| {
            let id = moved.key.as_deref().and_then(|k| k.strip_prefix("nav/"));
            if let Some(page) = id.and_then(Page::from_id) {
                s.set_page(page);
            }
        })
        .children(entries);
    col()
        .w(space::NAV)
        .self_stretch()
        .padding(space::S)
        .gap(space::M)
        .fill(k.c.bg_deep)
        .border_sides([0.0, 1.0, 0.0, 0.0], k.c.border_muted)
        .child(
            text("rune-kit-extended")
                .font(k.ty.small_medium)
                .color(k.c.text_muted)
                .padding(space::S),
        )
        .child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

fn appearance_control(state: &Gallery, k: &Kit) -> El {
    let titles = Appearance::ALL.map(Appearance::title);
    let selected = Appearance::ALL
        .iter()
        .position(|&a| a == state.appearance());
    let mut control = SegmentedControl::new(&titles, selected)
        .label("Appearance")
        .key("appearance")
        .width(Some(144.0));
    for (i, appearance) in Appearance::ALL.iter().enumerate() {
        control = control.segment_key(i, format!("appearance/{}", appearance.id()));
    }
    control
        .on_pick(|s: &mut Gallery, i, _| {
            if let Some(&appearance) = Appearance::ALL.get(i) {
                s.set_appearance(appearance);
            }
        })
        .build(k)
}

/// A switch of the Kit that is seen also while it is off: the compact one disappears into a
/// light background, so light appearance takes the standard one.
pub fn switch(k: &Kit, checked: bool) -> Switch {
    let switch = Switch::new(checked);
    if k.dark { switch } else { switch.standard() }
}

/// The title of the page and the appearance control.
pub fn header(state: &Gallery, k: &Kit) -> El {
    row()
        .h(space::BAR)
        .px(space::L)
        .gap(space::M)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_muted)
        .child(
            text(state.page().title())
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .single_line(),
        )
        .child(el().grow(1.0))
        .child(appearance_control(state, k))
}

/// `Recording <minutes>:<seconds>`.
pub fn indicator_text(seconds: f64) -> String {
    let whole = seconds.max(0.0) as u64;
    format!("Recording {}:{:02}", whole / 60, whole % 60)
}

fn recording_controls(state: &Gallery, k: &Kit, mut bar: El) -> El {
    let running = state.log().running();
    bar = bar
        .child(
            switch(k, running)
                .label("Record")
                .key("recording/switch")
                .on_toggle(|s: &mut Gallery| s.toggle_recording())
                .build(k),
        )
        .child(
            Button::new("Run standard test")
                .control_size(ControlSize::Small)
                .on_press(|s: &mut Gallery| s.start_recording(true, None))
                .build(k)
                .key("recording/standard-test"),
        );
    #[allow(unused_mut)]
    let mut save = Button::new("Save recording")
        .control_size(ControlSize::Small)
        .disabled(!state.log().saved_ready());
    #[cfg(target_arch = "wasm32")]
    {
        save = save.on_press(super::web::save);
    }
    bar.child(save.build(k).key("recording/save"))
}

/// The footer: the recording controls in a browser, and the indicator while a recording runs.
/// `None` in a native window that does not record.
pub fn footer(state: &Gallery, _: &mut Cx<Gallery>, k: &Kit) -> Option<El> {
    let elapsed = state.log().elapsed();
    if !platform::BROWSER && elapsed.is_none() {
        return None;
    }
    let mut bar = row()
        .h(space::BAR)
        .px(space::L)
        .gap(space::M)
        .center_y()
        .fill(k.c.bg_deep)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_muted);
    if platform::BROWSER {
        bar = recording_controls(state, k, bar);
    }
    bar = bar.child(el().grow(1.0));
    if let Some(message) = state.log().message() {
        bar = bar.child(
            text(message)
                .font(k.ty.ui)
                .color(k.c.text_base)
                .single_line()
                .role("status"),
        );
    }
    if let Some(seconds) = elapsed {
        // A dot in the danger colour beside the words, so that colour alone says nothing.
        let dot = el().size(8.0, 8.0).radius(4.0).fill(k.c.danger.icon);
        bar = bar.child(dot.a11y_hidden()).child(
            text(indicator_text(seconds))
                .key("recording/indicator")
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .single_line()
                .role("status"),
        );
    }
    Some(bar)
}
