//! The open page: the start page with its tiles, a component page with its examples, one example
//! alone, or a component that fills the window.

use super::catalog::{Example, examples, planned};
use super::pages::{Group, PAGES, PARTS, Page};
use super::shell::go;
use super::{Gallery, phone, plot_view, space};
use rune::{Color, Cx, El, ScrollSpec, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{
    Badge, Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, glyphs,
};

/// The text of the mark (`mark.text`).
pub const MARK: &str = "Extended";

/// The name of a page for a screen reader, with the mark (`mark.name`).
pub fn spoken(page: Page) -> String {
    match page.adds() {
        Some(_) => format!("{}, {MARK}", page.title()),
        None => page.title().to_owned(),
    }
}

/// A title: the body text, larger.
fn title(k: &Kit, key: &str, words: &str, scale: f32) -> El {
    let style = TextStyle {
        size: k.ty.body.size * scale,
        line_height: k.ty.body.line_height * scale,
        weight: k.ty.body_medium.weight,
        ..k.ty.body
    };
    text(words.to_owned())
        .key(key.to_owned())
        .role("heading")
        .font(style)
        .color(k.c.text_base)
}

/// The mark of what this library adds to Rune (`mark`). `words` is its text, or the short one.
pub fn mark(k: &Kit, words: &str) -> El {
    Badge::new(words)
        .colors(k.c.layer_01, k.c.text_accent, Some(k.c.text_accent))
        .build(k)
}

/// The mark with the sentence that says what the page adds.
fn beyond(k: &Kit, page: Page) -> Option<El> {
    let words = text(page.adds()?)
        .font(k.ty.body)
        .color(k.c.text_base)
        .wrap()
        .w(0.0)
        .grow(1.0)
        .min_w(0.0);
    Some(
        row()
            .key("adds")
            .w_full()
            .gap(space::of(k).related)
            .items_start()
            .child(mark(k, MARK))
            .child(words),
    )
}

fn lead(k: &Kit, words: &str) -> El {
    text(words.to_owned())
        .font(k.ty.body)
        .color(k.c.text_muted)
        .wrap()
}

/// The way back from an example that stands alone: a button to its page.
fn trail(k: &Kit, page: Page) -> El {
    let parent = Button::new(page.title())
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .leading(icon(&glyphs::CHEVRON_LEFT, space::ICON).color(k.c.icon_muted))
        .press_on_return(true)
        .on_press(move |s: &mut Gallery, tx: &mut Tx| go(s, tx, page, None))
        .build(k)
        .key("trail/page");
    row().key("trail").child(parent)
}

/// The pages before and after the open one in the navigation.
fn around(page: Page) -> [Option<Page>; 2] {
    let at = PAGES.iter().position(|&p| p == page).unwrap_or(0);
    [
        at.checked_sub(1).map(|i| PAGES[i]),
        PAGES.get(at + 1).copied(),
    ]
}

/// Links to the page before and after, below a page that scrolls.
fn neighbours(k: &Kit, page: Page) -> El {
    let link = |to: Option<Page>, forward: bool| match to {
        None => el(),
        Some(to) => {
            let glyph = if forward {
                &glyphs::CHEVRON_RIGHT
            } else {
                &glyphs::CHEVRON_LEFT
            };
            let glyph = icon(glyph, space::ICON).color(k.c.icon_muted);
            let button = Button::new(to.title()).variant(ButtonVariant::Neutral);
            let button = if forward {
                button.trailing(glyph)
            } else {
                button.leading(glyph)
            };
            button
                .press_on_return(true)
                .on_press(move |s: &mut Gallery, tx: &mut Tx| go(s, tx, to, None))
                .build(k)
                .role("link")
                .label(if forward {
                    format!("Next page: {}", to.title())
                } else {
                    format!("Previous page: {}", to.title())
                })
                .key(if forward {
                    "page-next"
                } else {
                    "page-previous"
                })
        }
    };
    let [before, after] = around(page);
    row()
        .key("neighbours")
        .w_full()
        // Two long titles have no room beside each other on a phone.
        .flex_wrap()
        .pt(space::of(k).related)
        .gap(space::of(k).related)
        .justify_between()
        .child(link(before, false))
        .child(link(after, true))
}

/// The same as two small buttons in the head of the page.
fn steps(k: &Kit, page: Page) -> El {
    let button = |to: Option<Page>, forward: bool| {
        let (glyph, key, words) = if forward {
            (&glyphs::CHEVRON_RIGHT, "head-next", "Next page")
        } else {
            (&glyphs::CHEVRON_LEFT, "head-previous", "Previous page")
        };
        let label = to.map_or_else(|| words.to_owned(), |to| format!("{words}: {}", to.title()));
        IconButton::new(glyph)
            .label(label)
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .disabled(to.is_none())
            .on_press(move |s: &mut Gallery, tx: &mut Tx| {
                if let Some(to) = to {
                    go(s, tx, to, None);
                }
            })
            .build(k)
            .press_on_return()
            .key(key)
    };
    let [before, after] = around(page);
    row()
        .gap(space::of(k).related)
        .child(button(before, false))
        .child(button(after, true))
}

/// An example in its frame, below its name and the button that opens it alone.
fn framed(state: &Gallery, k: &Kit, page: Page, example: &'static Example) -> El {
    let open = Button::new("Open")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .on_press(move |s: &mut Gallery, tx: &mut Tx| go(s, tx, page, Some(example.id)))
        .build(k)
        .label(format!("Open {}", example.title))
        .key(format!("open/{}", example.id));
    let head = row()
        .w_full()
        .gap(space::of(k).related)
        .center_y()
        .justify_between()
        .child(title(
            k,
            &format!("name/{}", example.id),
            example.title,
            1.1,
        ))
        .child(open);
    col()
        .key(format!("example/{}", example.id))
        .w_full()
        .gap(space::of(k).related)
        .child(head)
        .child(frame(k, example.view(state, k)))
}

fn frame(k: &Kit, body: El) -> El {
    col()
        .w_full()
        .padding(space::of(k).s5)
        .radius(k.radius.lg)
        .border(1.0, k.c.border_muted)
        .child(body)
}

/// A component page: the examples and the pages around it, or one example alone.
fn component(state: &Gallery, k: &Kit, page: Page) -> El {
    let all = examples(page);
    let body = col().w_full().gap(space::of(k).section);
    let body = match (alone(state, page), page) {
        (Some(example), _) => body.child(frame(k, example.view(state, k))),
        (None, Page::Planned(p)) => body.child(planned(k, p.roadmap)),
        (None, _) => body.children(all.iter().map(|e| framed(state, k, page, e))),
    };
    body.child(neighbours(k, page))
}

/// The example that is open alone, if any.
pub fn open(state: &Gallery) -> Option<&'static Example> {
    alone(state, state.page())
}

/// The example of the page that is open alone.
fn alone(state: &Gallery, page: Page) -> Option<&'static Example> {
    let id = state.example()?;
    examples(page).iter().find(|e| e.id == id)
}

fn tile(k: &Kit, page: Page) -> El {
    let count = examples(page).len();
    let mut head = row()
        .w_full()
        .gap(space::of(k).related)
        .center_y()
        .child(icon(page.icon(), space::ICON_TILE).color(k.c.text_base))
        .child(el().grow(1.0));
    if count > 0 {
        let words = if count == 1 {
            "1 example".to_owned()
        } else {
            format!("{count} examples")
        };
        head = head.child(text(words).font(k.ty.small).color(k.c.text_muted));
    }
    let head = head.children(page.adds().map(|_| mark(k, MARK)));
    col()
        .key(format!("tile/{}", page.id()))
        .role("link")
        .label(spoken(page))
        .focusable(true)
        .press_on_return()
        .w(0.0)
        .grow(1.0)
        .min_w(0.0)
        .padding(space::of(k).page)
        .gap(space::of(k).related)
        .radius(k.radius.lg)
        .border(1.0, k.c.border_muted)
        .hover(k.c.hover)
        .on_press(move |s: &mut Gallery, tx: &mut Tx| go(s, tx, page, None))
        .child(head)
        .child(
            text(page.title())
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .single_line(),
        )
        .child(
            text(page.adds().unwrap_or(page.lead()))
                .font(k.ty.small)
                .color(k.c.text_muted)
                .wrap(),
        )
}

/// What the mark says, on the start page.
fn legend(k: &Kit) -> El {
    row()
        .key("legend")
        .w_full()
        .gap(space::of(k).related)
        .items_start()
        .child(mark(k, MARK))
        .child(
            lead(k, "marks what rune-kit-extended adds to Rune.")
                .w(0.0)
                .grow(1.0)
                .min_w(0.0),
        )
}

/// The sentence of the start page.
const INTRO: &str = "Components on top of Rune Kit for data, charts, plans and documents, to try by pointer and keyboard.";

/// The start page: every group with a tile of each page. `width` is the room for the tiles.
fn start(k: &Kit, width: f32) -> El {
    let gap = space::of(k).group;
    let columns = (((width + gap) / (space::TILE + gap)) as usize).clamp(1, 4);
    let group = |group: &Group| {
        let rows = group.pages.chunks(columns).map(|pages| {
            // Empty places keep the tiles of the last row as wide as the others.
            let blank = || el().w(0.0).grow(1.0).min_w(0.0).px(space::of(k).page);
            let empty = (pages.len()..columns).map(|_| blank().border(1.0, Color::TRANSPARENT));
            row()
                .w_full()
                .gap(gap)
                .items_stretch()
                .children(pages.iter().map(|&page| tile(k, page)))
                .children(empty)
        });
        let tiles = col().w_full().gap(gap).children(rows);
        col()
            .w_full()
            .gap(space::of(k).related)
            .child(title(k, &format!("group/{}", group.id), group.title, 1.1))
            .child(tiles)
    };
    let mut groups = Vec::new();
    for part in &PARTS {
        let heading = |name| title(k, &format!("part/{name}"), name, 1.5);
        groups.extend(part.title.map(heading));
        groups.extend(part.groups.iter().map(group));
    }
    col().w_full().gap(space::of(k).section).children(groups)
}

/// The head on a phone, whose bar has the title and the way back already.
fn short_head(state: &Gallery, k: &Kit, page: Page) -> El {
    let marked = page.fills() && page.adds().is_some();
    let words = lead(k, page.lead()).w(0.0).grow(1.0).min_w(0.0);
    let line = row()
        .w_full()
        .gap(space::of(k).related)
        .items_start()
        .children(marked.then(|| mark(k, MARK)))
        .child(words)
        .children(commands(k, page));
    let whole = !page.fills() && alone(state, page).is_none();
    col()
        .key("head")
        .w_full()
        .gap(space::of(k).control)
        .child(line)
        .children(whole.then(|| beyond(k, page)).flatten())
}

/// The button of the command palette, on the pages that have one.
fn commands(k: &Kit, page: Page) -> Option<El> {
    page.group()
        .filter(|g| g.id == "workbenches")
        .map(|_| super::benches::commands_button(k))
}

/// The head of every page: the title, the sentence below it and the buttons at the right.
fn head(state: &Gallery, k: &Kit, page: Page) -> El {
    if phone::compact(k).on && page != Page::Start {
        return short_head(state, k, page);
    }
    let alone = alone(state, page);
    let (name, words) = match (page, alone) {
        (Page::Start, _) => ("All components", INTRO),
        (_, Some(example)) => (example.title, page.lead()),
        (_, None) => (page.title(), page.lead()),
    };
    // A page that fills the window has no room for the sentence that the others show.
    let marked = page.fills() && page.adds().is_some();
    let line = row()
        .w_full()
        .gap(space::of(k).related)
        .center_y()
        .child(
            row()
                .w(0.0)
                .grow(1.0)
                .min_w(0.0)
                .gap(space::of(k).related)
                .center_y()
                .child(title(k, "page-title", name, 1.6).single_line().min_w(0.0))
                .children(marked.then(|| mark(k, MARK))),
        )
        .children(commands(k, page))
        .children((page != Page::Start).then(|| steps(k, page)));
    col()
        .key("head")
        .w_full()
        .gap(space::of(k).control)
        .children(alone.map(|_| trail(k, page)))
        .child(line)
        .child(lead(k, words))
        .children((page == Page::Start).then(|| legend(k)))
        .children((!page.fills()).then(|| beyond(k, page)).flatten())
}

/// The component of a page that fills the window.
fn whole(state: &Gallery, cx: &mut Cx<Gallery>, k: &Kit, page: Page, room: f32) -> El {
    match page {
        Page::DataGrid => super::parts::grid_page(state, k),
        Page::RemoteGrid => super::remote::page(state, k),
        Page::Documents => super::parts::document_page(state, k),
        Page::Customers | Page::Analytics | Page::Project | Page::Report => {
            super::benches::page(state, k, cx.window_size().0)
        }
        Page::Board => super::board::page(state, k),
        Page::Network => super::network::page(state, k),
        Page::Capacity => super::workload::page(state, k),
        Page::Portfolio => super::folio::page(state, k),
        Page::Pivot => super::pivot::page(state, k),
        Page::MarkdownEditor | Page::BlockEditor => super::editors::page(state, k),
        Page::Comments => super::editors::comments::page(state, k, &mut Vec::new()),
        Page::ChartBuilder => super::special::builder(state, k),
        Page::Conversation => super::conversation::page(state, k),
        Page::Logs => super::logs::page(state, k, cx.window_size().0 < space::NARROW),
        Page::Services => super::services::page(state, k, cx.window_size().0 < space::NARROW),
        Page::Print => super::printing::page(state, k),
        Page::Exchange => super::exchange::page(state, k),
        Page::Phones => super::phones::page(state, cx, k),
        Page::TaskList => super::task_list::page(state, k, cx.window_size().0),
        Page::Budget => super::budget::page(state, k, cx.window_size().0),
        Page::Appointments => super::appointments::page(state, k, room),
        Page::Bookings => super::bookings::page(state, k),
        Page::JsonTree => super::viewers::json_page(state, k),
        Page::ImageEditing => super::viewers::editor_page(state, k),
        Page::FileManager => super::file_manager::page(state, k),
        Page::Paged => super::viewers::offer_page(state, k),
        Page::Networks | Page::Hierarchy | Page::Topology | Page::NodeEditor => {
            super::graphs::page(state, k, page)
        }
        Page::Docking => super::docking::page(state, k),
        Page::Ribbon => super::ribbon::page(state, k),
        Page::Notifications => super::notices::notifications(state, k),
        Page::Activity => super::notices::activity(state, k),
        Page::Tours => super::tours::page(state, k),
        _ => super::planning::page(state, k),
    }
}

/// The open page as the main region of the window. `room` is the width beside the navigation.
pub fn content(state: &Gallery, cx: &mut Cx<Gallery>, k: &Kit, room: f32) -> El {
    let page = state.page();
    let space = space::of(k);
    // One margin for every page, so that all pages have the same left edge.
    let margin = if room < space::NARROW {
        space.s4
    } else {
        space.s5
    };
    let region = col()
        .key(format!("page/{}", page.id()))
        .role("region")
        .label(page.title())
        .focusable(true)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(margin);
    let head = head(state, k, page);
    // These scroll by themselves in a narrow window.
    let scrolls = matches!(
        page,
        Page::Customers | Page::Analytics | Page::Project | Page::TaskList | Page::Budget
    );
    let region = if page.fills() && phone::compact(k).on && !scrolls {
        // Little room is left below the controls: the page scrolls, the component stays usable.
        region
            .gap(space.group)
            .scroll(ScrollSpec::default())
            .child(head)
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .min_h(match page {
                        Page::Networks | Page::Topology => space::LISTED,
                        _ => space::USABLE,
                    })
                    .child(whole(state, cx, k, page, room)),
            )
    } else if page.fills() {
        region
            .gap(space.group)
            .child(head)
            .child(whole(state, cx, k, page, room))
    } else if page == Page::Plot {
        // The plots need the whole width.
        region
            .gap(space.group)
            .scroll(ScrollSpec::default())
            .child(head)
            .child(plot_view::page(state, k))
    } else {
        let (body, most) = match page {
            Page::Start => (
                start(k, (room - 2.0 * margin).min(space::START)),
                space::START,
            ),
            _ => (component(state, k, page), space::PAGE),
        };
        let column = col().w_full().max_w(most).gap(space.section);
        region
            .items_start()
            .scroll(ScrollSpec::default())
            .child(column.child(head).child(body))
    };
    region.focus_ring(2.0, -2.0, k.c.border_focus)
}
