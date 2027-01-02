//! The frame around the pages: the header, which is the window's title bar, the navigation with
//! search, options and recording, and the footer of a browser without navigation (`GAL-002`,
//! `GAL-008`, `GAL-009`, `GAL-032`, `GAL-038`).

use super::catalog::{Example, examples};
use super::pages::{Choice, Group, PARTS, Page};
use super::phone::Tab;
use super::{Appearance, Gallery, platform, space, stage, themes};
use rune::{
    Current, Cx, El, FocusGroupMove, Icon, ScrollSpec, TextEdit, Tx, col, el, icon, row, text,
};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, ListRow,
    SegmentedControl, Switch, TextInput, glyphs, shell::SIDEBAR,
};

/// Opens a page, or one of its examples, at its top.
pub fn go(s: &mut Gallery, tx: &mut Tx, page: Page, example: Option<&'static str>) {
    s.phone.tab = Tab::Page;
    s.phone.aside = false;
    s.open(page, example);
    tx.scroll_to_instant(format!("page/{}", page.id()), 0.0, 0.0);
}

fn ghost(k: &Kit, glyph: &'static Icon, label: &str, key: &str, press: fn(&mut Gallery)) -> El {
    IconButton::new(glyph)
        .label(label)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Regular)
        .on_press(press)
        .build(k)
        .press_on_return()
        .key(key.to_owned())
}

/// A switch of the Kit that is seen also while it is off: the compact one disappears into a
/// light background, so light appearance takes the standard one.
pub fn switch(k: &Kit, checked: bool) -> Switch {
    let switch = Switch::new(checked);
    if k.dark { switch } else { switch.standard() }
}

pub fn appearance_control(state: &Gallery, k: &Kit) -> El {
    let titles = Choice::ALL.map(Choice::title);
    // A theme with one appearance: the control shows that one and says why it cannot change.
    let only = state.theme().only();
    let shown = match only {
        None => state.choice(),
        Some(Appearance::Light) => Choice::Light,
        Some(Appearance::Dark) => Choice::Dark,
    };
    let selected = Choice::ALL.iter().position(|&c| c == shown);
    let mut control = SegmentedControl::new(&titles, selected)
        .label("Appearance")
        .key("appearance")
        .width(Some(228.0));
    for (i, choice) in Choice::ALL.iter().enumerate() {
        control = control.segment_key(i, format!("appearance/{}", choice.id()));
        if let Some(only) = only {
            let reason = format!(
                "{} has only a {} appearance",
                state.theme().title(),
                only.id()
            );
            control = control.help(i, reason);
        }
    }
    control
        .aria_disabled(only.is_some())
        .on_pick(|s: &mut Gallery, i, tx: &mut Tx| {
            if let Some(&choice) = Choice::ALL.get(i) {
                s.choose(choice, tx);
            }
        })
        .build(k)
}

pub fn zoom_control(state: &Gallery, k: &Kit) -> El {
    let percent = Button::new(format!("{:.0}%", state.zoom() * 100.0))
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Regular)
        .press_on_return(true)
        .on_press(|s: &mut Gallery| s.reset_zoom())
        .build(k)
        .key("size/reset");
    row()
        .key("size")
        .role("group")
        .label("Size")
        .gap(space::of(k).control)
        .center_y()
        .child(ghost(k, &glyphs::MINUS, "Smaller", "size/smaller", |s| {
            s.step_zoom(false);
        }))
        .child(percent)
        .child(ghost(k, &glyphs::PLUS, "Larger", "size/larger", |s| {
            s.step_zoom(true);
        }))
}

/// `Recording <minutes>:<seconds>`.
pub fn indicator_text(seconds: f64) -> String {
    let whole = seconds.max(0.0) as u64;
    format!("Recording {}:{:02}", whole / 60, whole % 60)
}

/// What a recording says while it runs; in the header, which is always there.
pub fn indicator(state: &Gallery, k: &Kit) -> Vec<El> {
    let mut out = Vec::new();
    if let Some(message) = state.log().message() {
        out.push(
            text(message)
                .selectable(true)
                .selection_color(k.selection())
                .font(k.ty.small)
                .color(k.c.text_base)
                .truncate()
                .shrink()
                .min_w(0.0)
                .role("status"),
        );
    }
    if let Some(seconds) = state.log().elapsed() {
        // A dot in the danger colour beside the words, so that colour alone says nothing.
        let dot = el().size(space::DOT, space::DOT).radius(space::DOT / 2.0);
        out.push(dot.fill(k.c.danger.icon).a11y_hidden());
        out.push(
            text(indicator_text(seconds))
                .selectable(true)
                .selection_color(k.selection())
                .key("recording/indicator")
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .single_line()
                .role("status"),
        );
    }
    out
}

/// The window's title bar: it keeps clear of the window's buttons and moves the window.
pub fn header(state: &Gallery, cx: &mut Cx<Gallery>, k: &Kit) -> El {
    let insets = cx.chrome_insets();
    let width = cx.window_size().0;
    let open = state.navigation_open(width);
    let toggle = IconButton::new(&SIDEBAR)
        .label(if open {
            "Hide navigation"
        } else {
            "Show navigation"
        })
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Regular)
        .on_press(move |s: &mut Gallery| s.show_navigation(!open))
        .build(k)
        .press_on_return()
        .key("navigation-toggle");
    let name = text("rune-kit-extended")
        .selectable(true)
        .selection_color(k.selection())
        .font(space::heading(k, |t| t.h5))
        .color(k.c.text_base)
        .single_line();
    let home = row()
        .key("home")
        .role("link")
        .label("Gallery, start page")
        .focusable(true)
        .press_on_return()
        .px(space::of(k).related)
        .py(space::of(k).control)
        .radius(k.radius.md)
        .hover(k.c.hover)
        .on_press(|s: &mut Gallery, tx: &mut Tx| go(s, tx, Page::Start, None))
        .child(
            text("Gallery")
                .selectable(true)
                .selection_color(k.selection())
                .font(k.ty.body)
                .color(k.c.text_muted)
                .single_line(),
        );
    let mut left = row()
        .gap(space::of(k).related)
        .center_y()
        .child(toggle)
        .child(name);
    if width >= space::NARROW {
        left = left.child(home);
    }
    row()
        .key("header")
        .role("banner")
        .w_full()
        .h(space::BAR)
        .pl(insets.leading + space::of(k).page)
        .pr(insets.trailing + space::of(k).page)
        .gap(space::of(k).group)
        .center_y()
        .fill(k.c.bg_deep)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_muted)
        .window_drag()
        .child(left)
        .child(el().grow(1.0))
        .children(indicator(state, k))
        .child(zoom_control(state, k))
        .child(themes::control(state, k, width))
        .child(appearance_control(state, k))
}

/// One line of the navigation: a page, or an example below the open page.
struct Line {
    page: Page,
    example: Option<&'static Example>,
    selected: bool,
}

impl Line {
    fn build(&self, k: &Kit, inside: bool) -> El {
        let (page, example) = (self.page, self.example.map(|e| e.id));
        let (plain, medium) = (k.ty.text_small, k.ty.text_small_medium);
        let (strong, muted) = (k.c.text_base, k.c.text_muted);
        let (title, key) = match self.example {
            None => (page.title(), format!("nav/{}", page.id())),
            Some(e) => (e.title, format!("nav/{}/{}", page.id(), e.id)),
        };
        let selected = self.selected;
        // The open page stays clear while one of its examples is chosen.
        let clear = selected || (inside && self.example.is_none());
        let row = ListRow::new(title)
            .key(key)
            .selected(selected)
            .control_size(ControlSize::Small)
            .title_with(move |_, _| {
                let (font, colour) = if clear {
                    (medium, strong)
                } else {
                    (plain, muted)
                };
                text(title).font(font).color(colour).truncate().w_full()
            })
            .on_press(move |s: &mut Gallery, tx: &mut Tx| go(s, tx, page, example));
        let row = match self.example {
            None => {
                let colour = if inside {
                    k.c.icon_accent
                } else {
                    k.c.icon_muted
                };
                row.leading(icon(page.icon(), space::ICON).color(colour))
            }
            // The place of the icon keeps the names in one line.
            Some(_) => row.leading(el().size(space::ICON, space::ICON)),
        };
        let row = row.build(k);
        // The mark is in the name alone: a badge on every line would say nothing any more.
        let row = if self.example.is_none() && page.adds().is_some() {
            row.label(stage::spoken(page))
        } else {
            row
        };
        let row = row.role("button").a11y_selected(self.selected);
        // A browser passes on no selected state for a button, but it does pass on this.
        if self.selected {
            row.current(Current::Page)
        } else {
            row
        }
    }
}

fn matches(query: &str, texts: &[&str]) -> bool {
    let texts: Vec<String> = texts.iter().map(|t| t.to_lowercase()).collect();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| texts.iter().any(|t| t.contains(word)))
}

/// The lines of a page: itself, and its examples while it is open or the search finds them.
fn lines(state: &Gallery, page: Page, query: &str) -> Vec<Line> {
    let open = state.page() == page;
    let group = page.group().map_or("", |g| g.title);
    let mark = page.adds().map_or("", |_| stage::MARK);
    let own = matches(query, &[page.title(), page.lead(), group, mark]);
    let all = examples(page);
    let listed: Vec<&Example> = all
        .iter()
        .filter(|e| {
            if query.is_empty() {
                open && (all.len() > 1 || state.example().is_some())
            } else {
                !own && matches(query, &[e.title, page.title()])
            }
        })
        .collect();
    if !own && listed.is_empty() {
        return Vec::new();
    }
    let mut out = vec![Line {
        page,
        example: None,
        selected: open && state.example().is_none(),
    }];
    out.extend(listed.into_iter().map(|e| Line {
        page,
        example: Some(e),
        selected: open && state.example() == Some(e.id),
    }));
    out
}

/// The heading of a group, which shows and hides its pages. While `held`, a search shows them.
fn group_line(k: &Kit, group: &'static Group, open: bool, held: bool) -> El {
    let (font, colour) = (k.ty.text_small_medium, k.c.text_base);
    let glyph = if open {
        &glyphs::CHEVRON_DOWN
    } else {
        &glyphs::CHEVRON_RIGHT
    };
    let row = ListRow::new(group.title)
        .key(format!("nav-group/{}", group.id))
        .control_size(ControlSize::Small)
        .title_with(move |_, _| {
            text(group.title)
                .font(font)
                .color(colour)
                .truncate()
                .w_full()
        })
        .trailing_accessory(icon(glyph, space::ICON).color(k.c.icon_muted))
        .on_press(move |s: &mut Gallery| {
            if !held {
                s.fold(group.id);
            }
        });
    row.build(k).role("button").expanded(open)
}

pub fn list(state: &Gallery, k: &Kit) -> El {
    let query = state.search.text.trim();
    let mut list = col()
        .key("nav")
        .role("list")
        .label("Pages")
        .w_full()
        .gap(space::of(k).hairline)
        .focus_group()
        .on_focus_group_move(|s: &mut Gallery, moved: FocusGroupMove, tx: &mut Tx| {
            let id = moved.key.as_deref().and_then(|k| k.strip_prefix("nav/"));
            let Some(id) = id else { return };
            let (page, example) = id.split_once('/').map_or((id, None), |(p, e)| (p, Some(e)));
            let Some(page) = Page::from_id(page) else {
                return;
            };
            let example = examples(page).iter().find(|e| Some(e.id) == example);
            // The keys move on in the list; on a phone it stays in sight.
            let tab = s.phone.tab;
            go(s, tx, page, example.map(|e| e.id));
            s.phone.tab = tab;
        });
    let mut found = false;
    for line in lines(state, Page::Start, query) {
        found = true;
        list = list.child(line.build(k, line.selected));
    }
    for part in &PARTS {
        let groups: Vec<(&'static Group, Vec<Line>)> = part
            .groups
            .iter()
            .map(|group| {
                let pages = group.pages.iter();
                (group, pages.flat_map(|&p| lines(state, p, query)).collect())
            })
            .filter(|(_, lines): &(_, Vec<Line>)| !lines.is_empty())
            .collect();
        if groups.is_empty() {
            continue;
        }
        found = true;
        list = list.children(part.title.map(|title| {
            text(title)
                .selectable(true)
                .selection_color(k.selection())
                .key(format!("nav-part/{title}"))
                .role("heading")
                .font(k.ty.small_medium)
                .color(k.c.text_muted)
                .px(space::of(k).related)
                .pt(space::of(k).section)
                .pb(space::of(k).control)
        }));
        for (group, lines) in groups {
            let held = !query.is_empty();
            let open = held || state.unfolded(group.id);
            list = list.child(group_line(k, group, open, held));
            if !open {
                continue;
            }
            for line in lines {
                list = list.child(line.build(k, line.page == state.page()));
            }
        }
    }
    if !found {
        list = list.child(
            text("Nothing found. Try form, chart or grid.")
                .selectable(true)
                .selection_color(k.selection())
                .key("nav-empty")
                .role("status")
                .font(k.ty.small)
                .color(k.c.text_muted)
                .padding(space::of(k).related)
                .wrap(),
        );
    }
    list
}

pub fn search(state: &Gallery, k: &Kit) -> El {
    let field = TextInput::new(&state.search)
        .label("Search pages")
        .placeholder("Search pages")
        .width(None)
        .on_edit(|s: &mut Gallery| &mut s.search)
        .build(k)
        .w_full()
        .key("search");
    let mut line = row()
        .w_full()
        .gap(space::of(k).related)
        .center_y()
        .child(col().w(0.0).grow(1.0).min_w(0.0).child(field));
    if !state.search.text.is_empty() {
        line = line.child(ghost(
            k,
            &glyphs::CLOSE,
            "Clear search",
            "search/clear",
            |s| s.search = TextEdit::new(""),
        ));
    }
    line
}

/// The switch that records, the standard test and the button that saves (`GAL-032`).
pub fn recording_controls(state: &Gallery, k: &Kit) -> [El; 3] {
    let running = state.log().running();
    let record = switch(k, running)
        .label("Record")
        .key("recording/switch")
        .on_toggle(|s: &mut Gallery| s.toggle_recording())
        .build(k);
    let test = Button::new("Run standard test")
        .control_size(ControlSize::Small)
        .on_press(|s: &mut Gallery| s.start_recording(true, None))
        .build(k)
        .key("recording/standard-test");
    #[allow(unused_mut)]
    let mut save = Button::new("Save recording")
        .control_size(ControlSize::Small)
        .disabled(!state.log().saved_ready());
    #[cfg(target_arch = "wasm32")]
    {
        save = save.on_press(super::web::save);
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        save = save.on_press(super::phone::share);
    }
    [record, test, save.build(k).key("recording/save")]
}

/// The switch that asks for less motion.
pub fn motion_switch(state: &Gallery, k: &Kit) -> El {
    switch(k, state.less_motion())
        .label("Less motion")
        .key("less-motion")
        .on_toggle(|s: &mut Gallery| s.toggle_motion())
        .build(k)
}

fn options(state: &Gallery, k: &Kit) -> El {
    let mut options = col()
        .key("options")
        .w_full()
        .padding(space::of(k).panel)
        .gap(space::of(k).related)
        .items_start()
        .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_muted)
        .child(motion_switch(state, k));
    if platform::BROWSER {
        options = options.children(recording_controls(state, k));
    }
    options
}

/// Brings the line of the open page into sight whenever another page or example is opened,
/// however that happened: by a link, by the address, by the standard test or with the navigation
/// shown again. It draws nothing.
fn follow(state: &Gallery) -> El {
    let page = state.page().id();
    let line = match state.example() {
        Some(example) => format!("nav/{page}/{example}"),
        None => format!("nav/{page}"),
    };
    el().key(format!("at/{line}"))
        .on_mount(move |_: &mut Gallery, tx: &mut Tx| {
            tx.scroll_into_view_in("nav-scroll", line.clone());
        })
}

/// The navigation: search, the list of pages and the options.
pub fn navigation(state: &Gallery, k: &Kit, width: f32) -> El {
    let wide = width >= space::COMPACT;
    col()
        .key("navigation")
        .role("navigation")
        .label("Gallery")
        .w(if wide { space::NAV } else { space::NAV_NARROW })
        .self_stretch()
        .fill(k.c.bg_deep)
        .border_sides([0.0, 1.0, 0.0, 0.0], k.c.border_muted)
        .child(
            col()
                .w_full()
                .padding(space::of(k).panel)
                .child(search(state, k)),
        )
        .child(
            col()
                .key("nav-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(space::of(k).panel)
                .pb(space::of(k).group)
                .scroll(ScrollSpec::default())
                .child(list(state, k))
                .child(follow(state)),
        )
        .child(options(state, k))
}

/// The recording controls of a browser while the navigation, which holds them, is hidden.
pub fn footer(state: &Gallery, k: &Kit) -> El {
    row()
        .key("footer")
        .h(space::FOOT)
        .px(space::of(k).page)
        .gap(space::of(k).related)
        .center_y()
        .fill(k.c.bg_deep)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_muted)
        .children(recording_controls(state, k))
}
