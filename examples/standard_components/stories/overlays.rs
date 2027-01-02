//! Popover, Menu, Tooltip, HoverCard and Toast.

use super::*;

mod menus;

pub(super) use menus::{
    menu_appearances, menu_basic, menu_checkbox, menu_radio, menu_rich, menu_submenu,
    menu_submenu_options, popup_list_rich_inline,
};

fn trigger_text(k: &Kit, s: &str) -> El {
    body_text(k, s)
}

pub(super) fn popover_basic(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    row().child(
        Popover::new("popover-basic")
            .trigger(trigger_text(k, "Open popover"))
            .title("Popover")
            .description("Optional description")
            .child(overlay_text(k, "Popover content"))
            .open(is_open(s, "popover-basic"))
            .on_close(close)
            .build(k, layer)
            .on_press(toggle("popover-basic")),
    )
}

pub(super) fn popover_controlled(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    row().child(
        Popover::new("popover-controlled")
            .trigger(trigger_text(k, "Toggle popover"))
            .title("Controlled")
            .description("Open state is controlled")
            .child(overlay_text(k, "Controlled content"))
            .open(is_open(s, "popover-controlled"))
            .on_close(close)
            .build(k, layer)
            .on_press(toggle("popover-controlled")),
    )
}

/// A popover card clamped inside a list pane via `El::anchored_in` beside an adjacent drawer,
/// displaying its resolved `anchor_placement` as the trigger moves across the pane.
pub(super) fn popover_bounded(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let open = is_open(s, "popover-bounded");
    let at_left = s.is("bounded-left");
    let resolved = rune::memo::anchor_placement("bounded-card");
    let placement_label = match resolved {
        Some((side, align)) => format!("Resolved: {side:?} / {align:?}"),
        None => "Resolved: closed".to_owned(),
    };
    if open {
        let card = popover::raised(
            k,
            col()
                .w(180.0)
                .padding(12.0)
                .gap(4.0)
                .child(text("Row details").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_strong))
                .child(text("Authored: Right / Start").selectable(true).selection_color(k.selection()).font(k.ty.small).color(k.c.text_weak))
                .child(text(placement_label.clone()).selectable(true).selection_color(k.selection()).key("bounded-placement").font(k.ty.small_medium).color(k.c.text_base)),
            k.radius.md,
        )
        .key("bounded-card")
        .anchored("bounded-trigger", rune::Side::Right, rune::Align::Start, 6.0)
        .anchored_in("bounded-list-pane");
        layer.push(card);
    }
    let trigger = Button::new("Inspect row")
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::Small)
        .expanded(open)
        .on_press(toggle("popover-bounded"))
        .build(k)
        .key("bounded-trigger");
    let trigger_row = if at_left {
        row().w_full().child(trigger)
    } else {
        row().w_full().justify_end().child(trigger)
    };
    let list_pane = col()
        .key("bounded-list-pane")
        .w(380.0)
        .h(220.0)
        .padding(12.0)
        .gap(12.0)
        .radius(k.radius.md)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_weak)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(text("List pane (boundary)").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_strong))
                .child(
                    Button::new(if at_left { "Move trigger right" } else { "Move trigger left" })
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(flip("bounded-left"))
                        .build(k)
                        .key("bounded-move"),
                ),
        )
        .child(trigger_row)
        .child(text(placement_label).selectable(true).selection_color(k.selection()).font(k.ty.small).color(k.c.text_weak));
    let drawer_pane = col()
        .key("bounded-drawer-pane")
        .w(240.0)
        .h(220.0)
        .padding(12.0)
        .gap(6.0)
        .radius(k.radius.md)
        .fill(k.c.surface_base)
        .border(1.0, k.c.border_weak)
        .child(text("Inspector drawer").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_strong))
        .child(text("The anchored card stays inside the list pane and flips left instead of covering this drawer.").selectable(true).selection_color(k.selection()).font(k.ty.small).color(k.c.text_weak).wrap());
    row().gap(8.0).child(list_pane).child(drawer_pane)
}

/// An anchored modal popover over a scrollable list with `El::modal_wheel_outside(true)`:
/// scrolling over the list dismisses the popover and scrolls the list in one gesture, while
/// scrolling inside the popover scrolls its own body without closing it.
pub(super) fn popover_wheel_outside(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let open = is_open(s, "popover-wheel-outside");
    let wheel_outside = !s.is("wheel-outside-off");
    if open {
        let mut details = col().gap(4.0);
        for i in 1..=10 {
            details = details.child(
                text(format!("Metadata field {i}: value-{i:02}")).selectable(true).selection_color(k.selection())
                    .font(k.ty.small)
                    .color(k.c.text_weak),
            );
        }
        let body = col()
            .w(220.0)
            .padding(12.0)
            .gap(8.0)
            .child(text("Item details").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_strong))
            .child(
                text(if wheel_outside {
                    "Scroll the file list outside to close this popover and scroll it at once."
                } else {
                    "modal_wheel_outside(false): outside wheels are blocked while open."
                }).selectable(true).selection_color(k.selection())
                .font(k.ty.small)
                .color(k.c.text_muted)
                .wrap(),
            )
            .child(
                col()
                    .key("wheel-outside-popover-scroll")
                    .w_full()
                    .h(88.0)
                    .padding(6.0)
                    .radius(k.radius.sm)
                    .fill(k.c.layer_01)
                    .scroll(rune::ScrollSpec { stick_bottom: false })
                    .child(details),
            );
        let surface = popover::raised(k, body, k.radius.md)
            .key("wheel-outside-card")
            .role("dialog")
            .label("Item details")
            .modal(true, close)
            .modal_wheel_outside(wheel_outside);
        layer.push(popover::anchored(k, surface, "wheel-outside-trigger", Placement::RightStart, 8.0));
    }
    let mut rows = col().gap(2.0).padding(6.0);
    for i in 1..=24 {
        rows = rows.child(
            row()
                .key(format!("file-row-{i}"))
                .w_full()
                .h(28.0)
                .px(8.0)
                .center_y()
                .justify_between()
                .radius(4.0)
                .fill(if i % 2 == 0 { k.c.layer_01 } else { k.c.surface_base })
                .child(text(format!("document-{i:02}.rs")).selectable(true).selection_color(k.selection()).font(k.ty.ui_compact).color(k.c.text_base))
                .child(text(format!("{} KB", i * 4)).selectable(true).selection_color(k.selection()).font(k.ty.small).color(k.c.text_faint)),
        );
    }
    let list = scroll_bar(
        k,
        "wheel-outside-list-area",
        "wheel-outside-list",
        col()
            .key("wheel-outside-list")
            .w_full()
            .h(220.0)
            .scroll(rune::ScrollSpec { stick_bottom: false })
            .child(rows),
    )
    .w(320.0)
    .radius(k.radius.md)
    .fill(k.c.surface_base)
    .border(1.0, k.c.border_weak);
    let controls = row()
        .gap(12.0)
        .center_y()
        .child(
            Button::new(if open { "Close popover" } else { "Open popover" })
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .expanded(open)
                .on_press(toggle("popover-wheel-outside"))
                .build(k)
                .key("wheel-outside-trigger"),
        )
        .child(
            Switch::new(wheel_outside)
                .label("modal_wheel_outside")
                .on_toggle(flip("wheel-outside-off"))
                .build(k)
                .key("wheel-outside-toggle"),
        );
    col().gap(10.0).items_start().child(controls).child(list)
}

/// The tooltip stories' frame: 80 points of padding, centred.
fn tip_frame(e: El) -> El {
    row().w_full().padding(80.0).center().child(e)
}

/// Opens `id` while the pointer or the keyboard focus is on `trigger`.
fn hovers(id: &'static str) -> impl Fn(&mut G, bool) + Clone + 'static {
    move |s: &mut G, over: bool| {
        if over {
            s.open = Some(id.into());
        } else if is_open(s, id) {
            s.open = None;
        }
    }
}

fn tip_trigger(k: &Kit, id: &'static str) -> El {
    let (hover, focus) = (hovers(id), hovers(id));
    Button::new("Point at me")
        .variant(ButtonVariant::Outline)
        .build(k)
        .key(format!("{id}-button"))
        .on_hover_change(move |s: &mut G, over, _| hover(s, over))
        .on_focus_change(move |s: &mut G, on, _| focus(s, on))
}

pub(super) fn tooltip_simple(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let t = Tooltip::new("tip-simple").trigger(tip_trigger(k, "tip-simple")).on_escape(|s: &mut G, _| s.open = None).open(is_open(s, "tip-simple"));
    tip_frame(t.text(k, "Tooltip Text").build(k, layer))
}

pub(super) fn tooltip_keybind(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let t = Tooltip::new("tip-keybind").trigger(tip_trigger(k, "tip-keybind")).on_escape(|s: &mut G, _| s.open = None).open(is_open(s, "tip-keybind"));
    tip_frame(t.text(k, "Tooltip Text").child(Keybind::new(&["⌘", "⌘"]).build(k)).build(k, layer))
}

pub(super) fn tooltip_path(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let t = Tooltip::new("tip-path").trigger(tip_trigger(k, "tip-path")).on_escape(|s: &mut G, _| s.open = None).open(is_open(s, "tip-path"));
    let font = t.font(k);
    let parts = row()
        .gap(3.0)
        .child(text("Components").selectable(true).selection_color(k.selection()).font(font).color(k.c.text_base))
        .child(text("/").selectable(true).selection_color(k.selection()).font(font).color(k.c.text_faint))
        .child(text("Tooltip").selectable(true).selection_color(k.selection()).font(font).color(k.c.text_base));
    tip_frame(t.child(parts).build(k, layer))
}

pub(super) fn tooltip_title_description(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let t = Tooltip::new("tip-title-description").trigger(tip_trigger(k, "tip-title-description")).on_escape(|s: &mut G, _| s.open = None).open(is_open(s, "tip-title-description"));
    let font = t.font(k);
    tip_frame(
        t.child(text("Title").selectable(true).selection_color(k.selection()).font(font).color(k.c.text_base))
            .child(text("·").selectable(true).selection_color(k.selection()).font(font).color(k.c.text_faint))
            .child(text("Description").selectable(true).selection_color(k.selection()).font(font).color(k.c.text_faint))
            .build(k, layer),
    )
}

/// Drawn `El::help` tooltips configured with `HelpLook::side(Side::Top).arrow(5.0)` and
/// per-element `El::help_side` overrides.
pub(super) fn tooltip_help_arrow(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    tip_frame(
        row()
            .gap(16.0)
            .center_y()
            .child(
                Button::new("Default (Top)")
                    .on_press(toggle("help-arrow"))
                    .build(k)
                    .key("help-default")
                    .help("Opens above by default")
                    .help_keys(["⌘", "K"])
                    .help_open(is_open(s, "help-arrow")),
            )
            .child(
                Button::new("Bottom override")
                    .on_press(super::notes::pressed("Bottom override"))
                    .variant(ButtonVariant::Outline)
                    .build(k)
                    .key("help-bottom")
                    .help("Overridden below")
                    .help_side(rune::Side::Bottom),
            )
            .child(
                Button::new("Right override")
                    .on_press(super::notes::pressed("Right override"))
                    .variant(ButtonVariant::Outline)
                    .build(k)
                    .key("help-right")
                    .help("Overridden right")
                    .help_side(rune::Side::Right),
            ),
    )
}

pub(super) fn hover_card_basic(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    row().child(
        HoverCard::new("card")
            .trigger(body_text(k, "Hover me"))
            .child(
                col()
                    .gap(6.0)
                    .child(text("Preview").selectable(true).selection_color(k.selection()).font(TextStyle::new(13.0, 600.0).lh(24.0)).color(k.c.std_text))
                    .child(
                        text("Short supporting text.").selectable(true).selection_color(k.selection()).font(TextStyle::new(12.0, 440.0).lh(24.0)).color(k.c.text_weak),
                    ),
            )
            .on_hover(hovers("card"))
            .on_trigger_focus(hovers("card"))
            .open(is_open(s, "card"))
            .build(k, layer),
    )
}

/// HoverCard with `LeftStart`, `LeftEnd`, and `RightEnd` placements, custom gutter/width,
/// accessible role/label, and `on_hover_tx` so moving onto the surface keeps the card open.
pub(super) fn hover_card_placements(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let card = |id: &'static str, title: &'static str, placement: Placement, gutter: f32, width: f32, layer: &mut Vec<El>| {
        let trig_flag = format!("{id}-t");
        let surf_flag = format!("{id}-s");
        let open = is_open(s, id) || s.is(&trig_flag) || s.is(&surf_flag);
        let t_flag = trig_flag.clone();
        let s_flag = surf_flag.clone();
        let trigger = Button::new(title)
            .variant(ButtonVariant::Outline)
            .build(k)
            .on_hover_change(move |s: &mut G, over, _| {
                if over {
                    s.on.insert(t_flag.clone());
                    s.open = Some(id.to_owned());
                } else {
                    s.on.remove(&t_flag);
                    if !s.is(&s_flag) && s.open.as_deref() == Some(id) {
                        s.open = None;
                    }
                }
            });
        let t_flag_s = trig_flag;
        let s_flag_s = surf_flag;
        HoverCard::new(id)
            .trigger(trigger)
            .placement(placement)
            .gutter(gutter)
            .width(width)
            .role("dialog")
            .label(format!("{title} preview"))
            .open(open)
            .on_hover_tx(move |s: &mut G, over, tx: &mut Tx| {
                if over {
                    s.on.insert(s_flag_s.clone());
                    tx.instant();
                } else {
                    s.on.remove(&s_flag_s);
                    if !s.is(&t_flag_s) && s.open.as_deref() == Some(id) {
                        s.open = None;
                    }
                }
            })
            .child(
                col()
                    .gap(6.0)
                    .padding(4.0)
                    .child(text(format!("{title} ({placement:?})")).selectable(true).selection_color(k.selection()).font(k.ty.body_medium).color(k.c.text_strong))
                    .child(
                        text("Move the pointer onto this surface: on_hover_tx keeps it open.").selectable(true).selection_color(k.selection())
                            .font(k.ty.text_small)
                            .color(k.c.text_weak)
                            .wrap(),
                    ),
            )
            .build(k, layer)
    };
    col()
        .w_full()
        .py(48.0)
        .px(240.0)
        .gap(16.0)
        .items_start()
        .child(card("hc-left-start", "LeftStart", Placement::LeftStart, 8.0, 210.0, layer))
        .child(card("hc-left-end", "LeftEnd", Placement::LeftEnd, 8.0, 210.0, layer))
        .child(card("hc-right-end", "RightEnd", Placement::RightEnd, 10.0, 220.0, layer))
}

/// Popover and Select using `on_close_tx` and `on_toggle_tx` to move focus to the target button
/// in the same commit.
pub(super) fn overlays_tx_callbacks(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    const OPTIONS: [&str; 3] = ["Apple", "Pear", "Plum"];
    let popover = Popover::new("tx-popover")
        .trigger(Button::new("Open popover").on_press(toggle("tx-popover")).build(k))
        .title("Popover (on_close_tx)")
        .description("Closing moves focus to the button on the right.")
        .child(overlay_text(k, "Click Close or outside to test on_close_tx."))
        .open(is_open(s, "tx-popover"))
        .on_close_tx(|s: &mut G, tx: &mut Tx| {
            s.open = None;
            tx.focus("tx-after", true);
        })
        .build(k, layer);
    let select = Select::new("tx-select", &OPTIONS)
        .label("Fruit")
        .placeholder("Choose fruit")
        .appearance(SelectAppearance::Field)
        .width(160.0)
        .current(s.pick.get("tx-select").map(String::as_str))
        .open(is_open(s, "tx-select"))
        .on_toggle_tx(|s: &mut G, tx: &mut Tx| {
            s.toggle_open("tx-select");
            if s.open.is_none() {
                tx.focus("tx-after", true);
            }
        })
        .on_close_tx(|s: &mut G, tx: &mut Tx| {
            s.open = None;
            tx.focus("tx-after", true);
        })
        .on_choose(|s: &mut G, v, tx| {
            s.pick.insert("tx-select".into(), v.to_owned());
            s.open = None;
            tx.focus("tx-after", true);
        })
        .build(k, layer);
    let target = Button::new("Focus target after close").on_press(super::notes::pressed("Focus target")).variant(ButtonVariant::Outline).build(k).key("tx-after");
    row().gap(16.0).center_y().child(popover).child(select).child(target)
}

/// Keyboard focus features: `El::press_on_return()` on an individual button (ahead of a window
/// `default_button()`), and entering a `focus_group` menu's items directly from its focused
/// container via arrows, Home/End, PageUp/PageDown or typeahead.
pub(super) fn focus_keyboard(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let last_btn = s.picked("focus-btn", "None");
    let last_item = s.picked("focus-item", "None");
    let buttons = col()
        .gap(8.0)
        .items_start()
        .child(text("El::press_on_return()").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_base))
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Apply (Return)")
                        .variant(ButtonVariant::Contrast)
                        .on_press(|s: &mut G| { s.pick.insert("focus-btn".into(), "Apply (Return)".into()); })
                        .build(k)
                        .key("return-btn")
                        .press_on_return(),
                )
                .child(
                    Button::new("Ordinary (Space)")
                        .variant(ButtonVariant::Outline)
                        .on_press(|s: &mut G| { s.pick.insert("focus-btn".into(), "Ordinary (Space)".into()); })
                        .build(k)
                        .key("ordinary-btn"),
                )
                .child(
                    Button::new("Default")
                        .variant(ButtonVariant::Ghost)
                        .on_press(|s: &mut G| { s.pick.insert("focus-btn".into(), "Default".into()); })
                        .build(k)
                        .key("default-btn")
                        .default_button(),
                ),
        )
        .child(text(format!("Last button: {last_btn}")).selectable(true).selection_color(k.selection()).font(k.ty.small).color(k.c.text_muted));

    const ITEMS: [(&str, &str); 4] = [("alpha", "Alpha"), ("alpine", "Alpine"), ("bravo", "Bravo"), ("charlie", "Charlie")];
    let mut menu = col()
        .key("focus-menu")
        .role("menu")
        .label("Actions")
        .focus_group()
        .focusable(true)
        .tab_index(-1)
        .w(220.0)
        .padding(8.0)
        .gap(2.0)
        .radius(k.radius.md)
        .fill(k.c.layer_01)
        .outline(1.0, 0.0, k.c.border_base);
    for (key, label) in ITEMS {
        menu = menu.child(
            row()
                .key(key)
                .role("menuitem")
                .label(label)
                .focusable(true)
                .focus_highlight(k.c.hover)
                .w_full()
                .h(28.0)
                .px(8.0)
                .center_y()
                .radius(4.0)
                .on_press(move |s: &mut G| { s.pick.insert("focus-item".into(), label.into()); })
                .child(text(label).selectable(true).selection_color(k.selection()).font(k.ty.ui_compact).color(k.c.text_base)),
        );
    }
    let group = col()
        .gap(8.0)
        .items_start()
        .child(text("focus_group container entry").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_base))
        .child(
            Button::new("Focus menu container")
                .variant(ButtonVariant::Outline)
                .on_press(|_: &mut G, tx: &mut Tx| tx.focus("focus-menu", true))
                .build(k)
                .key("focus-menu-btn"),
        )
        .child(menu)
        .child(
            text(format!("Chosen item: {last_item} — focus menu, then press Down, End, or type a/c.")).selectable(true).selection_color(k.selection())
                .font(k.ty.small)
                .color(k.c.text_muted),
        );
    col().gap(20.0).items_start().child(buttons).child(group)
}

pub(super) fn toast_all(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use super::notes::{Kind, show};
    let button = |label: &str, kind| {
        Button::new(label).variant(ButtonVariant::Outline).on_press(show(kind)).build(k).key(format!("toast-{kind:?}"))
    };
    row()
        .gap(12.0)
        .flex_wrap()
        .child(button("Download", Kind::Download))
        .child(button("Saved", Kind::Saved))
        .child(button("Saving, then saved", Kind::Saving))
        .child(button("Unsaved changes", Kind::Unsaved))
}
