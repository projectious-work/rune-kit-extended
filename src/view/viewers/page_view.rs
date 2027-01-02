//! `PageView`: the pages of a document one below the other (`page-view`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{
    El, GrowthSpec, Key, KeyEvent, ScrollPos, ScrollSpec, SurfaceFit, Tx, col, el, row, text,
};
use rune_kit::{Button, ButtonVariant, IconButton, Kit, SegmentedControl, TextInput, glyphs};

use super::page_state::{Found, PageContent, PageViewEvent, PageViewState};
use crate::model::base::effort::{Room, brief};
use crate::model::base::{Id, Loadable};
use crate::model::viewers::PageZoom;
use crate::view::messages::{ViewerMessages, fill};
use crate::view::patterns::{FoldedLine, StatePanel, ToolChoice, ToolItem};
use crate::view::tokens::{ViewerTokens, caption, measures, segments};

/// The widths of the field for a page and of the search field, in points.
const FIELDS: [f32; 2] = [64.0, 208.0];
/// The longest text of a page that assistive technology reads as its name, in letters. The view of
/// the text has all of it.
const SPOKEN: usize = 2_000;
/// How strongly a match is marked, so that the text below stays readable.
const MARKED: f32 = 0.3;

type Handler<S> = Rc<dyn Fn(&mut S, PageViewEvent, &mut Tx)>;
type Placed<S> = Rc<dyn Fn(&mut S, usize, [f32; 2], &mut Tx)>;

pub(in crate::view) struct Link<S> {
    key: Rc<str>,
    pub(in crate::view) get: fn(&S) -> &PageViewState,
    get_mut: fn(&mut S) -> &mut PageViewState,
    emit: Option<Handler<S>>,
    place: Option<Placed<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            emit: self.emit.clone(),
            place: self.place.clone(),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    /// Shows the text instead of the pages, or the pages again, at the same page.
    fn lay_out(&self, s: &mut S, text_only: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let page = state.page();
        state.text_only = text_only;
        self.go(s, page, tx);
    }

    fn window(&self) -> String {
        format!("{}/pages", self.key)
    }

    fn act(
        &self,
        s: &mut S,
        tx: &mut Tx,
        f: impl FnOnce(&mut PageViewState) -> Option<PageViewEvent>,
    ) {
        if let (Some(event), Some(emit)) = (f((self.get_mut)(s)), &self.emit) {
            emit(s, event, tx);
        }
    }

    /// Scrolls the window to a distance from the top, and asks for what shows there.
    fn move_to(&self, s: &mut S, x: Option<f32>, y: f64, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let y = y.max(0.0);
        let (window, density) = (state.window, state.density);
        state.scrolled(y, window, density);
        let widest = state.document().pages().iter().map(|p| p.width);
        let width = widest.fold(0.0, f32::max) * state.share() + 2.0 * state.gap;
        let x = x.unwrap_or((width - window[0]) / 2.0).max(0.0);
        tx.scroll_to_instant_f64(self.window(), f64::from(x), y);
        self.act(s, tx, PageViewState::need);
    }

    fn go(&self, s: &mut S, page: usize, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.wrong_page = false;
        state.turn_to(page);
        if state.text_only {
            tx.scroll_to_instant(format!("{}/text", self.key), 0.0, 0.0);
            self.act(s, tx, PageViewState::need);
        } else {
            let y = state.place(state.page());
            self.move_to(s, None, y, tx);
            // The last page may not reach the top, but it is the one that the user went to.
            (self.get_mut)(s).turn_to(page);
        }
    }

    /// Shows a place of a page, which is this share of its height below its top.
    pub(in crate::view) fn show(&self, s: &mut S, page: usize, top: f32, tx: &mut Tx) {
        self.go(s, page, tx);
        let state = (self.get)(s);
        let size = state.document().pages().get(page);
        let Some(size) = size.filter(|_| !state.text_only) else {
            return;
        };
        let down = top * size.height * state.share() - state.window[1] / 3.0;
        if down > 0.0 {
            let y = state.place(page) + f64::from(down);
            self.move_to(s, None, y, tx);
        }
    }

    /// The key of the picture of a page.
    pub(in crate::view) fn paper(&self, page: usize) -> String {
        format!("{}/paper/{page}", self.key)
    }

    /// The key of the text of a page.
    pub(in crate::view) fn article(&self, page: usize) -> String {
        format!("{}/article/{page}", self.key)
    }

    fn step(&self, s: &mut S, back: bool, tx: &mut Tx) {
        let page = (self.get)(s).page();
        self.go(
            s,
            if back {
                page.saturating_sub(1)
            } else {
                page + 1
            },
            tx,
        );
    }

    fn zoom(&self, s: &mut S, zoom: PageZoom, tx: &mut Tx) {
        let y = (self.get_mut)(s).zoom_to(zoom);
        self.move_to(s, None, y, tx);
    }

    /// Goes to the page that the user typed.
    fn go_to_typed(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        match state.document().find(&state.go_to.text) {
            Some(page) => {
                state.go_to = rune::TextEdit::default();
                self.go(s, page, tx);
            }
            None => state.wrong_page = !state.go_to.text.trim().is_empty(),
        }
    }

    /// Brings the current match into the upper part of the window.
    fn show_match(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        let Some(found) = state.current_match() else {
            return;
        };
        if state.text_only {
            return self.go(s, found.page, tx);
        }
        let Some(size) = state.document().pages().get(found.page) else {
            return;
        };
        let (share, [w, h]) = (state.share(), state.window);
        let [x, y, ..] = found.area;
        let y = state.place(found.page) + f64::from(state.gap + y * size.height * share - h / 3.0);
        let widest = state.document().pages().iter().map(|p| p.width);
        let left = (widest.fold(0.0, f32::max) - size.width) / 2.0;
        let x = state.gap + (left + x * size.width) * share - w / 3.0;
        self.move_to(s, Some(x), y, tx);
    }

    /// Brings the place into view that the host shows.
    fn show_place(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.goes = false;
        let Some((page, areas)) = &state.place else {
            return;
        };
        let (page, top) = (*page, areas.iter().map(|area| area[1]));
        let top = top.fold(f32::INFINITY, f32::min);
        self.show(s, page, if top.is_finite() { top } else { 0.0 }, tx);
    }

    /// The user chose a place of a page, in shares of it.
    fn placed(&self, s: &mut S, page: usize, at: [f32; 2], tx: &mut Tx) {
        if let Some(place) = &self.place {
            place(s, page, at.map(|v| v.clamp(0.0, 1.0)), tx);
        }
    }

    /// The place in the upper part of the window, for someone without a pointer.
    fn place_in_view(&self, s: &mut S, tx: &mut Tx) -> bool {
        let state = (self.get)(s);
        let page = state.page();
        let size = state.document().pages().get(page);
        let Some(size) = size.filter(|_| self.place.is_some() && !state.text_only) else {
            return false;
        };
        let high = f64::from(size.height * state.share()).max(1.0);
        let third = f64::from(state.window[1]) / 3.0;
        let down = (state.offset + third - state.place(page)) / high;
        self.placed(s, page, [0.5, down as f32], tx);
        true
    }

    /// Enter searches a new text and goes on in the matches of the same.
    fn search(&self, s: &mut S, back: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if matches!(state.found, Found::Matches { .. }) {
            state.step_match(back);
            self.show_match(s, tx);
        } else {
            self.act(s, tx, PageViewState::start_search);
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if event.is_command('+') || event.is_command('=') {
            let zoom = (self.get)(s).step_zoom(true);
            self.zoom(s, zoom, tx);
        } else if event.is_command('-') {
            let zoom = (self.get)(s).step_zoom(false);
            self.zoom(s, zoom, tx);
        } else if event.is_command('0') {
            self.zoom(s, PageZoom::Width, tx);
        } else if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        } else {
            match event.key {
                Key::Left => self.step(s, true, tx),
                Key::Right => self.step(s, false, tx),
                Key::Home => self.go(s, 0, tx),
                Key::End => self.go(s, usize::MAX, tx),
                Key::Enter => return self.place_in_view(s, tx),
                // The rest scrolls.
                _ => return false,
            }
        }
        true
    }
}

/// The pages of a document that the host draws: PDF pages, sheets or slides. It asks only for the
/// pages in view, in the size in which they show, and keeps a few around them. The text of a page
/// can show instead of its picture.
///
/// ```
/// # use rune_kit_extended::model::base::Loadable;
/// # use rune_kit_extended::model::viewers::{PageDocument, PageSize};
/// # use rune_kit_extended::rune::Pixels;
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::viewers::{PageContent, PageView, PageViewEvent, PageViewState};
/// struct App {
///     offer: PageViewState,
/// }
/// let document = PageDocument::new(vec![PageSize::new(595.0, 842.0); 12])?;
/// let app = App { offer: PageViewState::new(document) };
/// let element = PageView::new(
///     "offer",
///     "Offer.pdf",
///     |app: &App| &app.offer,
///     |app: &mut App| &mut app.offer,
/// )
/// .on_event(|app, event, _| {
///     if let PageViewEvent::PagesNeeded { request, pages, scale } = event {
///         for page in pages {
///             // The PDF library of the application draws here.
///             let picture = Pixels::from_rgba(1, 1, vec![255; 4]);
///             let content = PageContent::new(picture, "The text of the page");
///             let _applied = app.offer.set_page(request, page, Loadable::Ready(content));
///         }
///     }
/// })
/// .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct PageView<S> {
    link: Link<S>,
    label: String,
    notice: Option<String>,
    searches: bool,
}

impl<S: 'static> PageView<S> {
    /// The view of the host's state. `label` names the document to assistive technology.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: fn(&S) -> &PageViewState,
        state_mut: fn(&mut S) -> &mut PageViewState,
    ) -> PageView<S> {
        PageView {
            link: Link {
                key: key.into().into(),
                get: state,
                get_mut: state_mut,
                emit: None,
                place: None,
            },
            label: label.into(),
            notice: None,
            searches: false,
        }
    }

    /// Reports what the view needs.
    pub fn on_event(mut self, f: impl Fn(&mut S, PageViewEvent, &mut Tx) + 'static) -> PageView<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Reports a place of a page that the user chose with a double press, or with a press while Cmd or
    /// Ctrl is held: the page, from 0, and the place from its left and top edge in shares of it. Enter
    /// chooses the place in the upper part of the window. A host leads from there to the source of the
    /// page, for example.
    pub fn on_place(
        mut self,
        f: impl Fn(&mut S, usize, [f32; 2], &mut Tx) + 'static,
    ) -> PageView<S> {
        self.link.place = Some(Rc::new(f));
        self
    }

    /// How to find and show its pages.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn link(&self) -> Link<S> {
        self.link.clone()
    }

    /// Offers a search, which the host does.
    pub fn searches(mut self) -> PageView<S> {
        self.searches = true;
        self
    }

    /// A sentence above the pages, such as that they were converted from another format and may
    /// look different there.
    pub fn notice(mut self, notice: impl Into<String>) -> PageView<S> {
        self.notice = Some(notice.into());
        self
    }

    /// The element, which takes the size its parent gives it. An open menu of its buttons is part of
    /// it, which a page that scrolls may cut off; [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let link = &self.link;
        let messages = kit.ext::<ViewerMessages>().into_owned();
        let layout = measures(kit);
        let state = (link.get)(s);
        let mut parts = vec![tools(link, state, (kit, layer), &messages, self.searches)];
        parts.extend(self.notice.map(|notice| {
            text(notice)
                .readable(kit)
                .key(format!("{}/notice", link.key))
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap()
                .self_stretch()
        }));
        if !state.document().parts().is_empty() {
            parts.push(sections(link, state, kit, &messages));
        }
        parts.push(if state.text_only {
            words(link, state, kit, &messages, self.label)
        } else {
            pages(link, state, kit, &messages, self.label)
        });
        if let Some(needs) = needs(link, state, layout.space.group) {
            parts.push(needs);
        }
        parts.extend(arrives(link, state));
        parts.extend(places(link, state));
        col()
            .key(link.key.to_string())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .children(parts)
    }
}

/// Asks for the pages in view where nothing moved that would do it: for a document that took the
/// place of another one, and for its text.
fn needs<S: 'static>(link: &Link<S>, state: &PageViewState, gap: f32) -> Option<El> {
    let of = if state.text_only { "text" } else { "pages" };
    let size = rune::memo::layout_size(&format!("{}/{of}", link.key))?;
    let fresh = state.window == [0.0; 2];
    if size[0] <= 0.0 || (!fresh && !state.is_needy()) {
        return None;
    }
    let asks = link.clone();
    let name = if fresh { "fresh" } else { "needs" };
    let element = el()
        .key(format!("{}/{name}/{}", link.key, state.shown.start))
        .absolute(0.0, 0.0)
        .on_mount(move |s: &mut S, tx: &mut Tx| {
            if fresh {
                let state = (asks.get_mut)(s);
                state.gap = gap;
                state.scrolled(0.0, size, tx.scale());
                tx.scroll_to_instant(asks.window(), 0.0, 0.0);
            }
            asks.act(s, tx, PageViewState::need);
        });
    Some(element)
}

/// Brings the place into view that the host shows.
fn places<S: 'static>(link: &Link<S>, state: &PageViewState) -> Option<El> {
    let laid_out = state.goes && state.window != [0.0; 2];
    let shows = link.clone();
    laid_out.then(|| {
        el().key(format!("{}/place/{}", link.key, state.places))
            .absolute(0.0, 0.0)
            .on_mount(move |s: &mut S, tx: &mut Tx| shows.show_place(s, tx))
    })
}

/// The areas of that place on one page.
fn place_marks(
    state: &PageViewState,
    page: usize,
    [w, h]: [f32; 2],
    tokens: &ViewerTokens,
    line: f32,
) -> Vec<El> {
    let place = state.place.as_ref().filter(|(at, _)| *at == page);
    let air = 2.0 * line;
    let areas = place.into_iter().flat_map(|(_, areas)| areas);
    let mark = |[x, y, wide, high]: &[f32; 4]| {
        // The line around it leaves the letters free.
        el().absolute(x * w - air, y * h - air)
            .size(wide * w + 2.0 * air, high * h + 2.0 * air)
            .fill(tokens.search_current.alpha(MARKED))
            .border(line, tokens.search_current)
    };
    areas.map(mark).collect()
}

/// Brings the first match of a search into view, once the host has answered.
fn arrives<S: 'static>(link: &Link<S>, state: &PageViewState) -> Option<El> {
    let request = state.arrived?;
    let shows = link.clone();
    let element = el()
        .key(format!("{}/arrived/{}", link.key, request.0))
        .absolute(0.0, 0.0)
        .on_mount(move |s: &mut S, tx: &mut Tx| {
            if (shows.get_mut)(s).arrived.take().is_some() {
                shows.show_match(s, tx);
            }
        });
    Some(element)
}

/// The pages, of which only those in view are built.
fn pages<S: 'static>(
    link: &Link<S>,
    state: &PageViewState,
    kit: &Kit,
    messages: &ViewerMessages,
    label: String,
) -> El {
    let layout = measures(kit);
    let gap = layout.space.group;
    let (key, keys, scrolls, zooms) = (
        Rc::clone(&link.key),
        link.clone(),
        link.clone(),
        link.clone(),
    );
    let (of_rows, kit_of_rows, messages) = (link.clone(), kit.clone(), messages.clone());
    let get = link.get;
    let share = state.share();
    let widest = state.document().pages().iter().map(|p| p.width);
    let width = (widest.fold(0.0, f32::max) * share + 2.0 * gap).max(state.window[0]);
    let list = col()
        .w(width)
        .growth(GrowthSpec::default())
        .virtual_rows(
            state.document().pages().len(),
            gap,
            move |_: &S, at| format!("{key}/page/{at}").into(),
            move |s: &S, at| page(&of_rows, s, &kit_of_rows, &messages, at, gap),
        )
        .virtual_row_heights(move |s: &S, at| {
            let state = get(s);
            let page = state.document().pages().get(at);
            page.map_or(0.0, |page| page.height * state.share() + gap)
        })
        .virtual_row_heights_version((share.to_bits(), state.document().pages().len()));
    col()
        .key(link.window())
        .role("document")
        .label(label)
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .min_w(0.0)
        .self_stretch()
        .radius(layout.shape.panel)
        .border(layout.shape.line, kit.c.border_base)
        .fill(kit.ext::<ViewerTokens>().stage)
        .scroll_xy()
        .on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx: &mut Tx| {
            let density = tx.scale();
            let state = (scrolls.get_mut)(s);
            state.gap = gap;
            if state.scrolled(f64::from(at.offset[1]), at.viewport, density) {
                scrolls.act(s, tx, PageViewState::need);
            } else {
                tx.live_only();
            }
        })
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
        .on_magnify(move |s: &mut S, event, tx| {
            let share = (zooms.get)(s).share() * (1.0 + event.delta);
            zooms.zoom(s, PageZoom::Share(share), tx);
            true
        })
        .child(list)
}

/// One page with the matches on it, or how it stands with it.
fn page<S: 'static>(
    link: &Link<S>,
    s: &S,
    kit: &Kit,
    messages: &ViewerMessages,
    at: usize,
    gap: f32,
) -> El {
    let state = (link.get)(s);
    let Some(size) = state.document().pages().get(at) else {
        return col();
    };
    let share = state.share();
    let (w, h) = (size.width * share, size.height * share);
    let name = page_name(state, messages, at);
    let tokens = kit.ext::<ViewerTokens>();
    let paper = col()
        .key(link.paper(at))
        .size(w, h)
        .fill(tokens.paper)
        .clip_soft(0.0)
        .border(measures(kit).shape.line, kit.c.border_base);
    let paper = match state.content(at) {
        Some(Loadable::Ready(content)) => {
            let line = measures(kit).shape.line_strong;
            sheet(paper, content, name)
                .children(marks(state, at, [w, h], &tokens, line))
                .children(place_marks(state, at, [w, h], &tokens, line))
        }
        Some(Loadable::Failed(reason)) => paper
            .fill(kit.c.bg_base)
            .items_center()
            .justify_center()
            .child(failed(link, kit, messages, at, name, reason)),
        Some(Loadable::Empty) => paper.role("image").label(name),
        Some(Loadable::Loading) | None => paper
            .fill(kit.c.bg_base)
            .items_center()
            .justify_center()
            .child(StatePanel::loading(format!("{}/wait/{at}", link.key)).build(kit)),
    };
    let paper = match &link.place {
        Some(_) => {
            let chooses = link.clone();
            paper.on_press(move |s: &mut S, tx: &mut Tx| {
                let mods = tx.mods();
                let chosen = tx.press_clicks() == 2 || mods.cmd || mods.ctrl;
                if let Some(point) = tx.press_point().filter(|_| chosen) {
                    let share = [point.x / point.w.max(1.0), point.y / point.h.max(1.0)];
                    chooses.placed(s, at, share, tx);
                }
            })
        }
        None => paper,
    };
    col()
        .w_full()
        .h(h + gap)
        .items_center()
        .child(el().h(gap))
        .child(paper)
}

/// The picture of a page. Assistive technology reads its text.
fn sheet(paper: El, content: &PageContent, name: String) -> El {
    let mut spoken: String = content.text.trim().chars().take(SPOKEN).collect();
    if !spoken.is_empty() {
        spoken.insert_str(0, ": ");
    }
    paper
        .pixels_fit(&content.picture, SurfaceFit::Fill)
        .role("image")
        .label(format!("{name}{spoken}"))
}

fn page_name(state: &PageViewState, messages: &ViewerMessages, at: usize) -> String {
    let count = state.document().pages().len().to_string();
    let page = state.document().label_of(at);
    fill(&messages.page_name, &[("page", &page), ("count", &count)])
}

fn failed<S: 'static>(
    link: &Link<S>,
    kit: &Kit,
    messages: &ViewerMessages,
    at: usize,
    name: String,
    reason: &str,
) -> El {
    let again = link.clone();
    StatePanel::failed(format!("{}/failed/{at}", link.key))
        .title(name)
        .detail(reason)
        .action(
            messages.page_again.clone(),
            move |s: &mut S, tx: &mut Tx| {
                again.act(s, tx, |state| state.again(at));
            },
        )
        .build(kit)
}

/// The matches of the search on one page.
fn marks(
    state: &PageViewState,
    page: usize,
    [w, h]: [f32; 2],
    tokens: &ViewerTokens,
    line: f32,
) -> Vec<El> {
    let Found::Matches { all, at } = &state.found else {
        return Vec::new();
    };
    let first = all.partition_point(|m| m.page < page);
    let on_it = all.iter().enumerate().skip(first);
    on_it
        .take_while(|(_, m)| m.page == page)
        .map(|(i, m)| {
            let [x, y, wide, high] = m.area;
            let mark = el()
                .absolute(x * w, y * h)
                .size(wide * w, high * h)
                .fill(tokens.search_current.alpha(MARKED));
            if i == *at {
                mark.border(line, tokens.search_current)
            } else {
                mark
            }
        })
        .collect()
}

/// The text of the current page.
fn words<S: 'static>(
    link: &Link<S>,
    state: &PageViewState,
    kit: &Kit,
    messages: &ViewerMessages,
    label: String,
) -> El {
    let layout = measures(kit);
    let at = state.page();
    let quiet = |words: &str| {
        text(words.to_owned())
            .readable(kit)
            .font(kit.ty.body)
            .color(kit.c.text_muted)
    };
    let body = match state.content(at) {
        Some(Loadable::Ready(content)) if content.text.trim().is_empty() => {
            vec![quiet(&messages.page_no_text)]
        }
        Some(Loadable::Ready(content)) => Room::new()
            .whole(content.text.trim())
            .into_iter()
            .map(|piece| {
                text(piece.to_owned())
                    .font(kit.ty.body)
                    .color(kit.c.text_base)
                    .wrap()
                    .selectable(true)
                    .selection_color(kit.selection())
                    .self_stretch()
            })
            .collect(),
        Some(Loadable::Failed(reason)) => {
            let name = page_name(state, messages, at);
            vec![failed(link, kit, messages, at, name, reason)]
        }
        Some(Loadable::Empty) => vec![quiet(&messages.page_no_text)],
        Some(Loadable::Loading) | None => {
            vec![StatePanel::loading(format!("{}/wait/{at}", link.key)).build(kit)]
        }
    };
    let keys = link.clone();
    let article = col()
        .key(link.article(at))
        .role("article")
        .label(page_name(state, messages, at))
        .w_full()
        .max_w(layout.size.reading)
        .children(body);
    col()
        .key(format!("{}/text", link.key))
        .role("document")
        .label(label)
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .items_center()
        .padding(layout.space.group)
        .radius(layout.shape.panel)
        .border(layout.shape.line, kit.c.border_base)
        .scroll(ScrollSpec::default())
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
        .child(article)
}

/// The named parts of the document in one line that scrolls sideways.
fn sections<S: 'static>(
    link: &Link<S>,
    state: &PageViewState,
    kit: &Kit,
    messages: &ViewerMessages,
) -> El {
    let document = state.document();
    let now = document.part_of(state.page());
    let parts = document.parts().iter().enumerate().map(|(at, part)| {
        let (goes, first) = (link.clone(), part.first);
        let variant = if Some(at) == now {
            ButtonVariant::Neutral
        } else {
            ButtonVariant::Ghost
        };
        let button = Button::new(brief(part.name.clone()))
            .variant(variant)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| goes.go(s, first, tx))
            .build(kit)
            .key(format!("{}/part/{at}", link.key));
        if Some(at) == now {
            button.current(rune::Current::Location)
        } else {
            button
        }
    });
    row()
        .key(format!("{}/parts", link.key))
        .role("navigation")
        .label(messages.page_parts.clone())
        .w_full()
        .gap(measures(kit).space.related)
        // The edges of the buttons lie inside the clip of the line.
        .padding(measures(kit).space.hairline)
        .scroll_x()
        .children(parts)
}

/// The controls. A narrow view has one line, with the rest in a menu.
fn tools<S: 'static>(
    link: &Link<S>,
    state: &PageViewState,
    (kit, layer): (&Kit, &mut Vec<El>),
    messages: &ViewerMessages,
    searches: bool,
) -> El {
    let layout = measures(kit);
    let narrow = rune::memo::layout_size(&link.key).is_some_and(|[w, _]| is_narrow(w, kit));
    let sign = |part: &str, glyph, name: &str, off: bool, press: fn(&Link<S>, &mut S, &mut Tx)| {
        let link = link.clone();
        let key = format!("{}/{part}", link.key);
        IconButton::new(glyph)
            .help(name)
            .press_on_return(true)
            // The focus stays on a button that has come to the end.
            .aria_disabled(off)
            .on_press(move |s: &mut S, tx: &mut Tx| press(&link, s, tx))
            .build(kit)
            .key(key)
            .label(name.to_owned())
    };
    let group = |part: &str, items: Vec<El>| {
        row()
            .key(format!("{}/{part}", link.key))
            .items_center()
            .gap(layout.space.related)
            .children(items)
    };
    let quiet = |part: &str, words: String| {
        text(words)
            .readable(kit)
            .key(format!("{}/{part}", link.key))
            .font(caption(kit))
            .color(kit.c.text_muted)
            .single_line()
    };
    let count = state.document().pages().len();
    let place = [
        col().w(FIELDS[0]).child(field(link, state, kit, messages)),
        quiet(
            "count",
            fill(&messages.page_count, &[("count", &count.to_string())]),
        )
        .role("status")
        .label(page_name(state, messages, state.page())),
    ];
    if narrow {
        let line = row()
            .key(format!("{}/line", link.key))
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .children(place)
            .child(folded(link, state, kit, messages, searches).beside(&state.tools, kit, layer));
        let finds = searches && state.finding;
        let finder =
            finds.then(|| finder(link, state, kit, messages, &sign, &group, &quiet).w_full());
        return col()
            .key(format!("{}/tools", link.key))
            .w_full()
            .gap(layout.space.related)
            .child(line)
            .children(finder);
    }
    let mut groups = vec![
        group(
            "place",
            vec![
                sign(
                    "previous",
                    &glyphs::CHEVRON_UP,
                    &messages.page_previous,
                    state.page() == 0,
                    |link, s, tx| link.step(s, true, tx),
                ),
                sign(
                    "next",
                    &glyphs::CHEVRON_DOWN,
                    &messages.page_next,
                    state.page() + 1 >= count,
                    |link, s, tx| link.step(s, false, tx),
                ),
            ],
        )
        .children(place),
    ];
    groups.push(modes(link, state, kit, messages));
    if !state.text_only {
        groups.push(sizes(link, state, kit, messages, &sign, &group, &quiet));
    }
    if searches {
        groups.push(finder(link, state, kit, messages, &sign, &group, &quiet));
    }
    row()
        .key(format!("{}/tools", link.key))
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(layout.space.group)
        .children(groups)
}

/// The field for the page to go to.
fn field<S: 'static>(
    link: &Link<S>,
    state: &PageViewState,
    kit: &Kit,
    messages: &ViewerMessages,
) -> El {
    let (edits, typed) = (link.get_mut, link.clone());
    TextInput::new(&state.go_to)
        .width(None)
        .label(messages.page_field.clone())
        .placeholder(state.document().label_of(state.page()))
        .invalid(state.wrong_page)
        .on_edit(move |s: &mut S| &mut edits(s).go_to)
        .on_change(move |s: &mut S, _: &mut Tx| edits(s).wrong_page = false)
        .on_submit(move |s: &mut S, tx: &mut Tx| typed.go_to_typed(s, tx))
        .build(kit)
        .key(format!("{}/go", link.key))
}

/// The choice between the pages and their text.
fn modes<S: 'static>(
    link: &Link<S>,
    state: &PageViewState,
    kit: &Kit,
    messages: &ViewerMessages,
) -> El {
    let modes = [&messages.page_layout_pages, &messages.page_layout_text];
    let turns = link.clone();
    SegmentedControl::new(&modes, Some(usize::from(state.text_only)))
        .key(format!("{}/layout", link.key))
        .segment_key(0, format!("{}/layout/pages", link.key))
        .segment_key(1, format!("{}/layout/text", link.key))
        .label(messages.page_layout.clone())
        .fit()
        .on_pick(move |s: &mut S, at, tx| {
            turns.lay_out(s, at == 1, tx);
        })
        .build(&segments(kit))
}

/// Whether a view of this width has the controls of a phone.
fn is_narrow(width: f32, kit: &Kit) -> bool {
    width > 0.0 && width < measures(kit).size.touch * 12.0
}

/// The controls of a narrow view: the search in the line, all else in the menu.
fn folded<S: 'static>(
    link: &Link<S>,
    state: &PageViewState,
    kit: &Kit,
    messages: &ViewerMessages,
    searches: bool,
) -> FoldedLine<S> {
    let get_mut = link.get_mut;
    let mut line = FoldedLine::actions(&link.key, kit, move |s: &mut S| &mut get_mut(s).tools);
    if searches {
        let find = ToolItem::switch(Id::new("find"), messages.page_search.clone(), state.finding);
        let field = format!("{}/search", link.key);
        let act = move |s: &mut S, tx: &mut Tx| {
            let state = get_mut(s);
            state.finding = !state.finding;
            if state.finding {
                tx.focus(field.clone(), false);
            }
        };
        line.add(find.icon_only(kit.glyph.search).keep(1), Rc::new(act));
    }
    let mut add = |part: &str, name: &str, off: bool, press: fn(&Link<S>, &mut S, &mut Tx)| {
        let link = link.clone();
        let item = ToolItem::action(Id::new(part), name).in_menu();
        line.add(item.ended(off), Rc::new(move |s, tx| press(&link, s, tx)));
    };
    let last = state.page() + 1 >= state.document().pages().len();
    add(
        "previous",
        &messages.page_previous,
        state.page() == 0,
        |link, s, tx| {
            link.step(s, true, tx);
        },
    );
    add("next", &messages.page_next, last, |link, s, tx| {
        link.step(s, false, tx);
    });
    if !state.text_only {
        add("larger", &messages.page_larger, false, |link, s, tx| {
            let zoom = (link.get)(s).step_zoom(true);
            link.zoom(s, zoom, tx);
        });
        add("smaller", &messages.page_smaller, false, |link, s, tx| {
            let zoom = (link.get)(s).step_zoom(false);
            link.zoom(s, zoom, tx);
        });
        let zoom = state.zoom();
        let choices = [
            ("width", &messages.page_fit_width, zoom == PageZoom::Width),
            ("whole", &messages.page_fit, zoom == PageZoom::Page),
        ];
        let choices = choices.map(|(id, name, on)| ToolChoice::of(Id::new(id), name.clone(), on));
        let zooms = link.clone();
        let fit = ToolItem::menu(Id::new("fit"), messages.page_size.clone(), choices).in_menu();
        line = line.menu(fit, move |s, id, tx| {
            let zoom = if id.as_str() == "width" {
                PageZoom::Width
            } else {
                PageZoom::Page
            };
            zooms.zoom(s, zoom, tx);
        });
    }
    let modes = [
        ("pages", &messages.page_layout_pages, !state.text_only),
        ("text", &messages.page_layout_text, state.text_only),
    ];
    let modes = modes.map(|(id, name, on)| ToolChoice::of(Id::new(id), name.clone(), on));
    let turns = link.clone();
    let mode = ToolItem::menu(Id::new("layout"), messages.page_layout.clone(), modes).in_menu();
    line.menu(mode, move |s, id, tx| {
        turns.lay_out(s, id.as_str() == "text", tx);
    })
}

/// Makes a button from its part of the key, its sign, its name, whether it is off and its action.
type Sign<'a, S> =
    &'a dyn Fn(&str, &'static rune::Icon, &str, bool, fn(&Link<S>, &mut S, &mut Tx)) -> El;
type Group<'a> = &'a dyn Fn(&str, Vec<El>) -> El;
type Quiet<'a> = &'a dyn Fn(&str, String) -> El;

/// The size of the pages.
fn sizes<S: 'static>(
    link: &Link<S>,
    state: &PageViewState,
    kit: &Kit,
    messages: &ViewerMessages,
    sign: Sign<'_, S>,
    group: Group<'_>,
    quiet: Quiet<'_>,
) -> El {
    let percent = (state.share() * 100.0).round().to_string();
    let fits = [&messages.page_fit_width, &messages.page_fit];
    let now = match state.zoom() {
        PageZoom::Width => Some(0),
        PageZoom::Page => Some(1),
        PageZoom::Share(_) => None,
    };
    let zooms = link.clone();
    let fits = SegmentedControl::new(&fits, now)
        .key(format!("{}/fit", link.key))
        .segment_key(0, format!("{}/fit/width", link.key))
        .segment_key(1, format!("{}/fit/page", link.key))
        .label(messages.page_size.clone())
        .fit()
        .on_pick(move |s: &mut S, at, tx| {
            let zoom = if at == 0 {
                PageZoom::Width
            } else {
                PageZoom::Page
            };
            zooms.zoom(s, zoom, tx);
        })
        .build(&segments(kit));
    group(
        "size",
        vec![
            sign(
                "smaller",
                &glyphs::MINUS,
                &messages.page_smaller,
                false,
                |link, s, tx| {
                    let zoom = (link.get)(s).step_zoom(false);
                    link.zoom(s, zoom, tx);
                },
            ),
            quiet(
                "share",
                fill(&messages.page_share, &[("percent", &percent)]),
            )
            .role("status"),
            sign(
                "larger",
                &glyphs::PLUS,
                &messages.page_larger,
                false,
                |link, s, tx| {
                    let zoom = (link.get)(s).step_zoom(true);
                    link.zoom(s, zoom, tx);
                },
            ),
            fits,
        ],
    )
}

/// The search and the way through its matches.
fn finder<S: 'static>(
    link: &Link<S>,
    state: &PageViewState,
    kit: &Kit,
    messages: &ViewerMessages,
    sign: Sign<'_, S>,
    group: Group<'_>,
    quiet: Quiet<'_>,
) -> El {
    let (edits, enter) = (link.get_mut, link.clone());
    let input = TextInput::new(&state.search)
        .width(None)
        .leading_icon(kit.glyph.search)
        .label(messages.page_search.clone())
        .placeholder(messages.page_search.clone())
        .on_edit(move |s: &mut S| &mut edits(s).search)
        // The old matches do not belong to the new text.
        .on_change(move |s: &mut S, _: &mut Tx| edits(s).found = Found::Nothing)
        .on_submit(move |s: &mut S, tx: &mut Tx| enter.search(s, false, tx))
        .build(kit)
        .key(format!("{}/search", link.key));
    let (words, none) = match &state.found {
        Found::Nothing => (String::new(), true),
        Found::Searching(_) => (messages.page_searching.clone(), true),
        Found::Matches { all, .. } if all.is_empty() => (messages.data_none.clone(), true),
        Found::Matches { all, at } => (
            fill(
                &messages.data_found,
                &[
                    ("at", &(at + 1).to_string()),
                    ("count", &all.len().to_string()),
                ],
            ),
            false,
        ),
    };
    // In a narrow view the field leaves room for the way through the matches.
    let place = if rune::memo::layout_size(&link.key).is_some_and(|[w, _]| is_narrow(w, kit)) {
        col().w(0.0).grow(1.0).max_w(FIELDS[1])
    } else {
        col().w(FIELDS[1])
    };
    let mut items = vec![place.child(input)];
    if !none {
        items.push(sign(
            "match-previous",
            &glyphs::CHEVRON_LEFT,
            &messages.data_previous,
            false,
            |link, s, tx| link.search(s, true, tx),
        ));
        items.push(sign(
            "match-next",
            &glyphs::CHEVRON_RIGHT,
            &messages.data_next,
            false,
            |link, s, tx| link.search(s, false, tx),
        ));
    }
    items.push(quiet("found", words).role("status"));
    group("finder", items)
}

/// The story: a page with two matches, one that is on its way, and the controls.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_pages(kit: &Kit) -> El {
    use super::picture::striped;
    use crate::model::viewers::PageMatch;

    let messages = kit.ext::<ViewerMessages>();
    let tokens = kit.ext::<ViewerTokens>();
    let layout = measures(kit);
    let [w, h] = [STORY[0] - 4.0 * layout.space.group, STORY[1]];
    let mut mark = 0.0;
    let marks = [[0.1, 0.2, 0.3, 0.1], [0.5, 0.6, 0.3, 0.1]].map(|area| {
        mark += 1.0;
        let found = PageMatch { page: 0, area };
        let [x, y, wide, high] = found.area;
        let element = el()
            .absolute(x * w, y * h)
            .size(wide * w, high * h)
            .fill(tokens.search_current.alpha(MARKED));
        if mark < 2.0 {
            element.border(layout.shape.line_strong, tokens.search_current)
        } else {
            element
        }
    });
    let picture = striped([300, 200], [tokens.paper, kit.c.info.bg]);
    let content = PageContent::new(picture, "Offer for the new roof");
    let paper = || {
        col()
            .size(w, h)
            .fill(tokens.paper)
            .clip_soft(0.0)
            .border(layout.shape.line, kit.c.border_base)
    };
    let name = fill(&messages.page_name, &[("page", "1"), ("count", "2")]);
    col()
        .role("document")
        .label("Offer.pdf")
        .w(STORY[0])
        .items_center()
        .gap(layout.space.group)
        .py(layout.space.group)
        .fill(tokens.stage)
        .child(sheet(paper(), &content, name).children(marks))
        .child(
            paper()
                .fill(kit.c.bg_base)
                .items_center()
                .justify_center()
                .child(StatePanel::loading("wait").build(kit)),
        )
        .inert()
}

#[cfg(feature = "stories")]
const STORY: [f32; 2] = [400.0, 220.0];
