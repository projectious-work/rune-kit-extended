//! Button, IconButton, Switch, Checkbox and Radio.

use super::notes::pressed;
use super::*;

// Button

/// A row of a playground: the name of an option and its control.
fn option(k: &Kit, name: &str, control: El) -> El {
    row()
        .w_full()
        .gap(16.0)
        .center_y()
        .child(text(name.to_owned()).selectable(true).selection_color(k.selection()).w(80.0).font(k.ty.text_small).color(k.c.text_muted))
        .child(control)
}

fn choices(s: &G, k: &Kit, key: &'static str, label: &str, names: &'static [&'static str], first: usize) -> (usize, El) {
    let at = s.pick.get(key).and_then(|i| i.parse().ok()).unwrap_or(first).min(names.len() - 1);
    let control = SegmentedControl::new(names, Some(at))
        .label(label)
        .fit()
        .on_pick(move |s: &mut G, i: usize, _: &mut rune::Tx| {
            s.pick.insert(key.into(), i.to_string());
        })
        .build(k)
        .key(key);
    (at, control)
}

/// Shows the example in the middle, how often it was pressed, and its options below.
fn playground(s: &G, k: &Kit, count: &'static str, example: El, options: El) -> El {
    let n = s.value(count, 0.0);
    let line = match n as u32 {
        0 => "Not pressed yet".to_owned(),
        1 => "Pressed once".to_owned(),
        n => format!("Pressed {n} times"),
    };
    col()
        .w_full()
        .gap(24.0)
        .child(
            col()
                .w_full()
                .h(150.0)
                .center()
                .gap(14.0)
                .radius(k.radius.lg)
                .fill(k.c.page)
                .child(example)
                .child(text(line).selectable(true).selection_color(k.selection()).key(format!("{count}-text")).font(k.ty.text_small).color(k.c.text_muted)),
        )
        .child(options)
}

fn count_up(key: &'static str) -> impl Fn(&mut G) + 'static {
    move |s: &mut G| {
        let n = s.value(key, 0.0);
        s.set_value(key, n + 1.0);
    }
}

fn check(s: &G, k: &Kit, key: &'static str, label: &str) -> El {
    Checkbox::new(s.is(key)).label(label).on_toggle(move |s: &mut G| s.flip(key)).build(k).key(key)
}

const SIZES: [ControlSize; 5] =
    [ControlSize::Mini, ControlSize::Small, ControlSize::Regular, ControlSize::Large, ControlSize::ExtraLarge];
const SIZE_NAMES: [&str; 5] = ["Mini", "Small", "Regular", "Large", "Extra large"];

pub(super) fn button_playground(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use ButtonVariant::*;
    const NAMES: [&str; 7] = ["Neutral", "Submit", "Contrast", "Outline", "Ghost", "Danger", "Warning"];
    const VARIANTS: [ButtonVariant; 7] = [Neutral, Submit, Contrast, Outline, Ghost, Danger, Warning];
    let (variant, variants) = choices(s, k, "pg-variant", "Variant", &NAMES, 1);
    let (size, sizes) = choices(s, k, "pg-size", "Size", &SIZE_NAMES, 2);
    let mut button = Button::new("Press me")
        .variant(VARIANTS[variant])
        .control_size(SIZES[size])
        .disabled(s.is("pg-disabled"))
        .on_press(count_up("pg-count"));
    if s.is("pg-icon") {
        button = button.icon(&ic::PLUS);
    }
    let options = col()
        .w_full()
        .gap(14.0)
        .child(option(k, "Variant", variants))
        .child(option(k, "Size", sizes))
        .child(option(
            k,
            "More",
            row().gap(24.0).child(check(s, k, "pg-icon", "With icon")).child(check(s, k, "pg-disabled", "Disabled")),
        ));
    playground(s, k, "pg-count", button.build(k).key("pg-button"), options)
}

pub(super) fn button_variants(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use ButtonVariant::*;
    flex(12.0)
        .child(Button::new("Neutral").variant(Neutral).on_press(pressed("Neutral")).build(k))
        .child(Button::new("Danger").variant(Danger).on_press(pressed("Danger")).build(k))
        .child(Button::new("Warning").variant(Warning).on_press(pressed("Warning")).build(k))
        .child(Button::new("Contrast").variant(Contrast).on_press(pressed("Contrast")).build(k))
        .child(Button::new("Submit").variant(Submit).on_press(pressed("Submit")).build(k))
        .child(Button::new("Ghost").variant(Ghost).on_press(pressed("Ghost")).build(k))
        .child(Button::new("Ghost muted").variant(GhostMuted).icon(&ic::EDIT).on_press(pressed("Ghost muted")).build(k))
        .child(Button::new("Ghost faint").variant(GhostFaint).icon(&ic::EDIT).on_press(pressed("Ghost faint")).build(k))
        .child(Button::new("Loading").variant(Loading).on_press(pressed("Loading")).build(k))
}

pub(super) fn button_sizes(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    flex(12.0)
        .child(Button::new("Mini").control_size(ControlSize::Mini).on_press(pressed("Mini")).build(k))
        .child(Button::new("Small").control_size(ControlSize::Small).on_press(pressed("Small")).build(k))
        .child(Button::new("Regular").on_press(pressed("Regular")).build(k))
        .child(Button::new("Large").control_size(ControlSize::Large).on_press(pressed("Large")).build(k))
        .child(Button::new("Extra large").control_size(ControlSize::ExtraLarge).on_press(pressed("Extra large")).build(k))
}

pub(super) fn button_icon(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    flex(12.0)
        .child(Button::new("Regular").icon(&ic::PLUS).on_press(pressed("Regular")).build(k))
        .child(Button::new("Large").variant(ButtonVariant::Contrast).control_size(ControlSize::Large).icon(&ic::PLUS).on_press(pressed("Large")).build(k))
}

pub(super) fn button_shortcuts(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use ButtonVariant::*;
    col()
        .gap(12.0)
        .child(
            flex(12.0)
                .child(Button::new("Save").shortcut("cmd+s").show_shortcut().on_press(pressed("Save")).build(k))
                .child(Button::new("End it now").variant(Contrast).shortcut("⏎").show_shortcut().on_press(pressed("End it now")).build(k))
                .child(Button::new("Submit").variant(Submit).shortcut("cmd+enter").show_shortcut().on_press(pressed("Submit")).build(k))
                .child(Button::new("End run").variant(Danger).shortcut("cmd+d").show_shortcut().on_press(pressed("End run")).build(k))
                .child(Button::new("Retry").variant(Warning).shortcut("cmd+r").show_shortcut().on_press(pressed("Retry")).build(k)),
        )
        .child(
            flex(12.0)
                .child(Button::new("New").icon(&ic::PLUS).variant(Outline).shortcut("cmd+n").show_shortcut().on_press(pressed("New")).build(k))
                .child(Button::new("Stay").variant(Ghost).shortcut("esc").show_shortcut().on_press(pressed("Stay")).build(k))
                .child(Button::new("Edit").variant(GhostMuted).shortcut("E").show_shortcut().on_press(pressed("Edit")).build(k))
                .child(Button::new("More").variant(GhostFaint).shortcut("M").show_shortcut().on_press(pressed("More")).build(k))
                .child(Button::new("Disabled").shortcut("cmd+k").show_shortcut().disabled(true).build(k)),
        )
}

/// Focus options on buttons: `El::keyboard_focus_only()` (runs `on_press` on click without
/// taking focus, while Tab still visits it) and `El::focus_ring_radius(f32)` (explicit outer
/// focus-ring corner radius independent of the control's own radius).
pub(super) fn button_focus(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let last = s.picked("btn-focus", "None");
    let kbd_only = col()
        .gap(8.0)
        .items_start()
        .child(text("El::keyboard_focus_only()").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_base))
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Toolbar action")
                        .variant(ButtonVariant::Contrast)
                        .on_press(|s: &mut G| { s.pick.insert("btn-focus".into(), "Toolbar action".into()); })
                        .build(k)
                        .key("kbd-only-btn")
                        .keyboard_focus_only(),
                )
                .child(
                    Button::new("Normal button")
                        .variant(ButtonVariant::Outline)
                        .on_press(|s: &mut G| { s.pick.insert("btn-focus".into(), "Normal button".into()); })
                        .build(k)
                        .key("normal-focus-btn"),
                ),
        )
        .child(
            text(format!("Last pressed: {last} — click Toolbar action without taking focus; Tab visits both.")).selectable(true).selection_color(k.selection())
                .font(k.ty.small)
                .color(k.c.text_muted),
        );
    let ring_radii = col()
        .gap(8.0)
        .items_start()
        .child(text("El::focus_ring_radius(f32)").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_base))
        .child(
            row()
                .gap(12.0)
                .child(
                    Button::new("Pill ring")
                        .on_press(pressed("Pill ring"))
                        .variant(ButtonVariant::Contrast)
                        .build(k)
                        .key("pill-ring-btn")
                        .radius(999.0)
                        .focus_ring_radius(999.0),
                )
                .child(
                    Button::new("4pt box, 8pt ring")
                        .on_press(pressed("4pt box, 8pt ring"))
                        .variant(ButtonVariant::Outline)
                        .build(k)
                        .key("row-ring-btn")
                        .radius(4.0)
                        .focus_ring(2.0, 2.0, k.c.border_focus)
                        .focus_ring_radius(8.0),
                )
                .child(
                    Button::new("Square ring (0pt)")
                        .on_press(pressed("Square ring (0pt)"))
                        .variant(ButtonVariant::Outline)
                        .build(k)
                        .key("square-ring-btn")
                        .radius(6.0)
                        .focus_ring_radius(0.0),
                ),
        )
        .child(
            text("Tab through these buttons to compare pill, 8pt and square focus rings.").selectable(true).selection_color(k.selection())
                .font(k.ty.small)
                .color(k.c.text_muted),
        );
    col().gap(20.0).items_start().child(kbd_only).child(ring_radii)
}

pub(super) fn button_all_states(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use ButtonVariant::*;
    let variants = [
        ("neutral", Neutral),
        ("danger", Danger),
        ("warning", Warning),
        ("contrast", Contrast),
        ("submit", Submit),
        ("ghost", Ghost),
        ("ghost-muted", GhostMuted),
        ("ghost-faint", GhostFaint),
        ("loading", Loading),
    ];
    let mut c = col().gap(12.0);
    for (name, v) in variants {
        let mut r = row().gap(8.0).flex_wrap();
        for (state, st) in STATES {
            r = r.child(Button::new(cap_first(state)).variant(v).state(st).build(k).key([name, "-", state].concat()));
        }
        c = c.child(col().gap(8.0).child(caption(k, &title_case(name))).child(r));
    }
    c
}

// IconButton

pub(super) fn icon_button_playground(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use IconButtonVariant::*;
    const NAMES: [&str; 4] = ["Neutral", "Submit", "Contrast", "Ghost"];
    const VARIANTS: [IconButtonVariant; 4] = [Neutral, Submit, Contrast, Ghost];
    let (variant, variants) = choices(s, k, "pi-variant", "Variant", &NAMES, 1);
    let (size, sizes) = choices(s, k, "pi-size", "Size", &SIZE_NAMES, 2);
    let button = IconButton::new(&ic::PLUS)
        .label("Add")
        .variant(VARIANTS[variant])
        .control_size(SIZES[size])
        .disabled(s.is("pi-disabled"))
        .on_press(count_up("pi-count"))
        .build(k)
        .key("pi-button");
    let options = col()
        .w_full()
        .gap(14.0)
        .child(option(k, "Variant", variants))
        .child(option(k, "Size", sizes))
        .child(option(k, "More", check(s, k, "pi-disabled", "Disabled")));
    playground(s, k, "pi-count", button, options)
}

pub(super) fn icon_button_variants(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use IconButtonVariant::*;
    flex(12.0)
        .child(IconButton::new(&ic::PLUS).label("Add").variant(Neutral).on_press(pressed("Neutral")).build(k))
        .child(IconButton::new(&ic::PLUS).label("Add").variant(Contrast).on_press(pressed("Contrast")).build(k))
        .child(IconButton::new(&ic::ARROW_UP).label("Send").variant(Submit).on_press(pressed("Submit")).build(k))
        .child(IconButton::new(&ic::PLUS).label("Add").variant(Ghost).on_press(pressed("Ghost")).build(k))
}

pub(super) fn icon_button_sizes(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    flex(12.0)
        .child(IconButton::new(&ic::PLUS).label("Add").control_size(ControlSize::Mini).on_press(pressed("Mini")).build(k))
        .child(IconButton::new(&ic::PLUS).label("Add").control_size(ControlSize::Small).on_press(pressed("Small")).build(k))
        .child(IconButton::new(&ic::PLUS).label("Add").on_press(pressed("Regular")).build(k))
        .child(IconButton::new(&ic::PLUS).label("Add").control_size(ControlSize::Large).on_press(pressed("Large")).build(k))
        .child(IconButton::new(&ic::PLUS).label("Add").control_size(ControlSize::ExtraLarge).on_press(pressed("ExtraLarge")).build(k))
}

pub(super) fn icon_button_all_states(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use IconButtonVariant::*;
    let variants = [("neutral", Neutral), ("contrast", Contrast), ("submit", Submit), ("ghost", Ghost)];
    let mut c = col().gap(12.0);
    for (name, v) in variants {
        let mut r = row().gap(8.0).flex_wrap();
        for (state, st) in STATES {
            r = r.child(IconButton::new(&ic::PLUS).label("Add").variant(v).state(st).build(k).key([name, "-", state].concat()));
        }
        c = c.child(col().gap(8.0).child(caption(k, &title_case(name))).child(r));
    }
    c
}

// Switch

/// `defaultChecked` items read as on until toggled.
fn on_by_default(s: &G, key: &str) -> bool {
    !s.is(key)
}

pub(super) fn switch_basic(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    row().child(Switch::new(on_by_default(s, "sw")).label("Enable notifications").on_toggle(flip("sw")).build(k))
}

pub(super) fn switch_appearances(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    col()
        .gap(12.0)
        .child(Switch::new(on_by_default(s, "std")).label("Standard").standard().on_toggle(flip("std")).build(k))
        .child(Switch::new(on_by_default(s, "cmp")).label("Compact").on_toggle(flip("cmp")).build(k))
}

pub(super) fn switch_states(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    col()
        .gap(12.0)
        .child(Switch::new(on_by_default(s, "a")).label("Enabled").on_toggle(flip("a")).build(k))
        .child(Switch::new(s.is("b")).label("Disabled").on_toggle(flip("b")).build(k))
        .child(Switch::new(false).label("Disabled switch").disabled(true).build(k))
}

/// Every control size off, on, hovered and pressed.
pub(super) fn switch_sizes(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let sizes = [("Mini", ControlSize::Mini), ("Small", ControlSize::Small), ("Regular", ControlSize::Regular),
        ("Large", ControlSize::Large), ("Extra large", ControlSize::ExtraLarge)];
    col().gap(12.0).children(sizes.into_iter().map(|(name, size)| {
        let key = format!("size-{name}");
        let sw = |on: bool, st: State| Switch::new(on).label(name).hide_label().control_size(size).state(st).build(k);
        row().gap(12.0).center_y()
            .child(caption(k, name).w(80.0))
            .child(Switch::new(s.is(&key)).control_size(size).label(name).hide_label().on_toggle(move |s: &mut G| s.flip(&key)).build(k))
            .child(sw(true, State::Rest))
            .child(sw(false, State::Hover))
            .child(sw(true, State::Pressed))
    }))
}

/// The compact switch as the web draws it (`Switch::web`): off and on, at rest, hovered,
/// keyboard-focused and disabled.
pub(super) fn switch_web(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let states = [("Rest", State::Rest), ("Hover", State::Hover), ("Focus", State::Focus), ("Disabled", State::Disabled)];
    col().gap(12.0)
        .child(row().gap(12.0).center_y().child(caption(k, "Live").w(80.0))
            .child(Switch::new(s.is("web")).web().label("Web").hide_label().on_toggle(flip("web")).build(k)))
        .children(states.into_iter().map(|(name, st)| {
            row().gap(16.0).center_y()
                .child(caption(k, name).w(80.0))
                .child(Switch::new(false).web().label(format!("{name} off")).hide_label().state(st).build(k))
                .child(Switch::new(true).web().label(format!("{name} on")).hide_label().state(st).build(k))
        }))
}

pub(super) fn switch_hidden_label(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    row().child(Switch::new(on_by_default(s, "sw")).label("Hidden label").hide_label().on_toggle(flip("sw")).build(k))
}

// Checkbox

pub(super) fn checkbox_basic(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    row().child(Checkbox::new(on_by_default(s, "cb")).label("Checkbox").on_toggle(flip("cb")).build(k))
}

pub(super) fn checkbox_states(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    col()
        .gap(12.0)
        .child(Checkbox::new(on_by_default(s, "a")).label("Checked").on_toggle(flip("a")).build(k))
        .child(Checkbox::new(s.is("b")).label("Unchecked").on_toggle(flip("b")).build(k))
        .child(Checkbox::new(false).label("Disabled").disabled(true).build(k))
        .child(
            Checkbox::new(s.is("d")).label("With description").description("Helper text").on_toggle(flip("d")).build(k),
        )
}

pub(super) fn checkbox_custom_icon(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    row().child(
        Checkbox::new(on_by_default(s, "cb")).label("Custom icon").icon(&ic::CHECK).on_toggle(flip("cb")).build(k),
    )
}

pub(super) fn checkbox_hidden_label(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    row().child(Checkbox::new(s.is("cb")).label("Hidden label").hide_label().on_toggle(flip("cb")).build(k))
}

// Radio

fn radio_group(
    s: &G,
    group: &'static str,
    default: &str,
    label: &str,
    items: &[(&'static str, &str, Option<&str>)],
) -> RadioGroup {
    let current = s.picked(group, default).to_owned();
    let mut g = RadioGroup::new().label(label);
    for (value, l, d) in items {
        let v = *value;
        let mut item = RadioItem::new(*l, current == v).on_select(move |s: &mut G| {
            s.pick.insert(group.to_owned(), v.to_owned());
        });
        if let Some(d) = d {
            item = item.description(*d);
        }
        g = g.item(item);
    }
    g
}

pub(super) fn radio_basic(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    radio_group(
        s,
        "freq",
        "daily",
        "Notification frequency",
        &[
            ("daily", "Daily", Some("Once per day at 9am.")),
            ("weekly", "Weekly", Some("Every Monday morning.")),
            ("never", "Never", Some("No notifications.")),
        ],
    )
    .build(k)
}

pub(super) fn radio_controlled(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let v = s.picked("ctl", "daily").to_owned();
    col()
        .gap(12.0)
        .child(
            radio_group(
                s,
                "ctl",
                "daily",
                "Controlled",
                &[("daily", "Daily", None), ("weekly", "Weekly", None), ("never", "Never", None)],
            )
            .build(k),
        )
        .child(text(format!("Value: {v}")).selectable(true).selection_color(k.selection()).font(TextStyle::new(12.0, 440.0).lh(24.0)).color(k.c.text_faint))
}

pub(super) fn radio_states(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let disabled_item = RadioGroup::new()
        .label("Disabled item")
        .item(RadioItem::new("Enabled", s.picked("di", "a") == "a").on_select(|s: &mut G| {
            s.pick.insert("di".into(), "a".into());
        }))
        .item(RadioItem::new("Disabled", false).disabled(true));
    col()
        .gap(20.0)
        .child(
            radio_group(
                s,
                "def",
                "a",
                "Default",
                &[("a", "Option A", None), ("b", "Option B", Some("Has a description."))],
            )
            .build(k),
        )
        .child(
            RadioGroup::new()
                .label("Disabled group")
                .disabled(true)
                .item(RadioItem::new("Option A", true))
                .item(RadioItem::new("Option B", false))
                .build(k),
        )
        .child(disabled_item.build(k))
        .child(
            radio_group(s, "inv", "a", "Invalid", &[("a", "Option A", None), ("b", "Option B", None)])
                .description("Pick one option.")
                .invalid(true)
                .build(k),
        )
}

/// `ui-radio--surfaces`: the controls on the base background and on layer 1, each default,
/// selected and disabled, then invalid.
pub(super) fn radio_surfaces(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let column = |label: &str, surface: RadioSurface| {
        col()
            .gap(20.0)
            .child(
                RadioGroup::new()
                    .label(label)
                    .surface(surface)
                    .item(RadioItem::new("Default", false))
                    .item(RadioItem::new("Selected", true))
                    .item(RadioItem::new("Disabled", false).disabled(true))
                    .build(k),
            )
            .child(
                RadioGroup::new()
                    .label("Invalid")
                    .surface(surface)
                    .invalid(true)
                    .item(RadioItem::new("Invalid", false))
                    .build(k),
            )
    };
    row().gap(32.0).items_start().child(column("Base", RadioSurface::Base)).child(column("Layer 1", RadioSurface::Layer1))
}

// Slider

pub(super) fn slider_basic(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let vol = s.value("slider-vol", 50.0);
    let thumb = s.value("slider-thumb", 240.0);
    let scrub = s.value("slider-scrub", 42.0);
    let hidden = s.value("slider-hidden", 0.65);
    let mixed_preview = s.values.get("slider-mixed").copied();
    let is_mixed = mixed_preview.is_none();
    let mixed_val = mixed_preview.unwrap_or(50.0);
    let mixed_text = if is_mixed { "Mixed".to_owned() } else { format!("{mixed_val:.0}%") };
    col()
        .gap(16.0)
        .child(
            row().gap(12.0).center_y()
                .child(
                    Slider::new("slider-vol", vol)
                        .range(0.0..=100.0)
                        .label("Volume")
                        .value_text(format!("{vol:.0}%"))
                        .on_change(|s: &mut G, v, _| s.set_value("slider-vol", v))
                        .build(k),
                )
                .child(caption(k, &format!("{vol:.0}%")).w(44.0)),
        )
        .child(
            row().gap(12.0).center_y()
                .child(
                    Slider::new("slider-thumb", thumb)
                        .range(160.0..=420.0)
                        .step(20.0)
                        .label("Thumbnail size")
                        .value_text(format!("{thumb:.0} px"))
                        .on_change(|s: &mut G, v, _| s.set_value("slider-thumb", v))
                        .build(k),
                )
                .child(caption(k, &format!("{thumb:.0} px")).w(52.0)),
        )
        .child(
            row().gap(12.0).center_y()
                .child(
                    Slider::new("slider-scrub", scrub)
                        .range(0.0..=120.0)
                        .knobless()
                        .keyboard_step(5.0)
                        .label("Playback scrub bar")
                        .value_text(format!("{scrub:.1} s"))
                        .on_change(|s: &mut G, v, _| s.set_value("slider-scrub", v))
                        .build(k),
                )
                .child(caption(k, &format!("{scrub:.1} s")).w(52.0)),
        )
        .child(
            row().gap(12.0).center_y()
                .child(
                    Slider::new("slider-mixed", mixed_val)
                        .range(0.0..=100.0)
                        .label("Opacity (multi-select)")
                        .value_text(mixed_text.clone())
                        .mixed(is_mixed)
                        .on_change(|s: &mut G, v, done| {
                            s.set_value("slider-mixed", v);
                            if done {
                                s.set_value("slider-mixed-committed", v);
                            }
                        })
                        .on_cancel(|s: &mut G| {
                            if let Some(prev) = s.values.get("slider-mixed-committed").copied() {
                                s.set_value("slider-mixed", prev);
                            } else {
                                s.values.remove("slider-mixed");
                            }
                        })
                        .build(k),
                )
                .child(caption(k, &mixed_text).w(48.0)),
        )
        .child(
            row().gap(12.0).center_y()
                .child(caption(k, "Hidden label").w(88.0))
                .child(
                    Slider::new("slider-hidden", hidden)
                        .label("Hidden label")
                        .hide_label()
                        .on_change(|s: &mut G, v, _| s.set_value("slider-hidden", v))
                        .build(k),
                ),
        )
}

pub(super) fn slider_sizes(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let sizes = [
        ("Mini", ControlSize::Mini),
        ("Small", ControlSize::Small),
        ("Regular", ControlSize::Regular),
        ("Large", ControlSize::Large),
        ("Extra large", ControlSize::ExtraLarge),
    ];
    col().gap(12.0).children(sizes.into_iter().map(|(name, size)| {
        let key = format!("slider-size-{name}");
        let v = s.value(&key, 0.5);
        let key_cb = key.clone();
        row().gap(12.0).center_y()
            .child(caption(k, name).w(80.0))
            .child(
                Slider::new(key, v)
                    .control_size(size)
                    .label(name)
                    .hide_label()
                    .on_change(move |s: &mut G, v, _| s.set_value(&key_cb, v))
                    .build(k),
            )
    }))
}

pub(super) fn slider_states(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let knobless = [
        ("Knobless", "slider-state-knobless-knobless", State::Rest),
        ("Knobless focus", "slider-state-knobless-knobless-focus", State::Focus),
        ("Knobless disabled", "slider-state-knobless-knobless-disabled", State::Disabled),
    ];
    let mixed = [
        ("Mixed", "slider-state-mixed-mixed", State::Rest),
        ("Mixed focus", "slider-state-mixed-mixed-focus", State::Focus),
        ("Mixed disabled", "slider-state-mixed-mixed-disabled", State::Disabled),
    ];
    col()
        .gap(12.0)
        .children(STATES.into_iter().map(|(name, st)| {
            let label = cap_first(name);
            row().gap(12.0).center_y()
                .child(caption(k, &label).w(104.0))
                .child(
                    Slider::new(format!("slider-state-{name}"), 0.55)
                        .label(label)
                        .hide_label()
                        .state(st)
                        .build(k),
                )
        }))
        .children(knobless.into_iter().map(|(name, id, st)| {
            row().gap(12.0).center_y()
                .child(caption(k, name).w(104.0))
                .child(
                    Slider::new(id, 0.55)
                        .label(name)
                        .hide_label()
                        .knobless()
                        .state(st)
                        .build(k),
                )
        }))
        .children(mixed.into_iter().map(|(name, id, st)| {
            row().gap(12.0).center_y()
                .child(caption(k, name).w(104.0))
                .child(
                    Slider::new(id, 0.55)
                        .label(name)
                        .hide_label()
                        .value_text("Mixed")
                        .mixed(true)
                        .state(st)
                        .build(k),
                )
        }))
}
