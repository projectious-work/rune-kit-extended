//! `CitedView`: a document whose citations lead to its list of works and back.

use std::ops::Range;
use std::rc::Rc;

use rune::{El, ScrollSpec, Tx, col};
use rune_kit::{Highlight, Kit, Markdown, MarkdownRenderers, MissingImage};

use super::list::list;
use super::state::CitedState;
use crate::view::document::{LINK_SCHEMES, LinkTarget, dialect, document_style};
use crate::view::patterns::StatePanel;
use crate::view::tokens::{DocumentTokens, measures};

/// The most names of missing works that are marked in the text.
const MARKS: usize = 500;

/// What the user did in a [`CitedView`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CitedViewEvent {
    /// The user activated a link of the text or the address of a work. The host decides whether and how
    /// to open it.
    Link(LinkTarget),
}

type Handler<S> = Rc<dyn Fn(&mut S, CitedViewEvent, &mut Tx)>;

pub(super) struct Link<S> {
    pub(super) get: fn(&S) -> &CitedState,
    pub(super) get_mut: fn(&mut S) -> &mut CitedState,
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    pub(super) fn tell(&self, s: &mut S, event: CitedViewEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }
}

/// A document with its citations and, below it, the works that it cites. A press on a citation goes to
/// the work and marks it; from there a press goes back to the place in the text.
///
/// ```
/// # use rune_kit_extended::model::bibliography::{
/// #     Bibliography, BibliographyLimits, CitationStyle, CitationWords,
/// # };
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::bibliography::{CitedState, CitedView, CitedViewEvent};
/// # use rune_kit_extended::view::document::DocumentLimits;
/// struct App {
///     paper: CitedState,
/// }
/// let file = "@book{knuth84, author = {Donald E. Knuth}, title = {The TeXbook}, year = 1984}";
/// let works = Bibliography::read(file, &BibliographyLimits::default())?.bibliography;
/// let mut app = App { paper: CitedState::new("paper") };
/// app.paper.set_text(
///     "Typesetting is an art [@knuth84].",
///     &works,
///     &CitationStyle::numbers(),
///     &CitationWords::default(),
///     &DocumentLimits::default(),
/// )?;
/// let element = CitedView::new(|app: &App| &app.paper, |app: &mut App| &mut app.paper)
///     .on_event(|_app, event, _| {
///         if let CitedViewEvent::Link(_target) = event {
///             // Ask the user, then open it.
///         }
///     })
///     .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct CitedView<S> {
    link: Link<S>,
    renderers: MarkdownRenderers,
}

impl<S: 'static> CitedView<S> {
    /// The view of the document that these functions find in the host's state.
    pub fn new(
        state: fn(&S) -> &CitedState,
        state_mut: fn(&mut S) -> &mut CitedState,
    ) -> CitedView<S> {
        CitedView {
            link: Link {
                get: state,
                get_mut: state_mut,
                emit: None,
            },
            renderers: MarkdownRenderers::new(),
        }
    }

    /// Reports what the user does.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, CitedViewEvent, &mut Tx) + 'static,
    ) -> CitedView<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Renderers of formulas and fenced blocks in the text.
    pub fn renderers(mut self, renderers: MarkdownRenderers) -> CitedView<S> {
        self.renderers = renderers;
        self
    }

    /// The element, which takes the size its parent gives it and scrolls. Images are their description.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let layout = measures(kit);
        let list = list(&self.link, s, kit);
        if list.is_none() && state.document().source().trim().is_empty() {
            return StatePanel::empty(format!("{}/state", state.key())).build(kit);
        }
        let width = kit.ext::<DocumentTokens>().content_width;
        let written = !state.document().source().trim().is_empty();
        let words = written.then(|| self.text(state, kit).w_full());
        col()
            .key(state.key().to_owned())
            .role("document")
            .focusable(true)
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .fill(kit.c.bg_base)
            .scroll(ScrollSpec::default())
            .child(
                col()
                    .w_full()
                    .items_center()
                    .padding(layout.space.section)
                    .child(
                        col()
                            .w_full()
                            .max_w(width)
                            .gap(layout.space.section)
                            .children(words)
                            .children(list),
                    ),
            )
    }

    fn text(&self, state: &CitedState, kit: &Kit) -> El {
        let schemes = Rc::new(LINK_SCHEMES.map(String::from));
        let allowed = Rc::clone(&schemes);
        let link = self.link.clone();
        let (version, hint) = state.hint();
        Markdown::from_shared(state.document().shared_source())
            .key(format!("{}/text", state.key()))
            .style(document_style(kit))
            .dialect(dialect())
            .highlights(marks(state, kit))
            .windowed(true)
            .selectable(true)
            .renderers(self.renderers.clone())
            .missing_image(MissingImage::AltText)
            .link_targets(move |target| LinkTarget::read(target, &*allowed).is_some())
            .link_menu(false)
            .link_help(hint)
            .link_help_key(version)
            .on_link_tx(move |s: &mut S, target, tx| {
                let own = target.strip_prefix('#');
                let own = own.and_then(|anchor| (link.get)(s).cited().target(anchor));
                if let Some((place, reference)) = own {
                    (link.get_mut)(s).go_to_work(reference, Some(place), tx);
                } else if let Some(target) = LinkTarget::read(target, &*schemes) {
                    link.tell(s, CitedViewEvent::Link(target), tx);
                }
            })
            .build(kit)
    }
}

/// The marks in the text: the names that are not there, and the citation that the list led back to.
fn marks(state: &CitedState, kit: &Kit) -> Vec<(Vec<Range<usize>>, Highlight)> {
    let tokens = kit.ext::<DocumentTokens>();
    let places = state.cited().places().iter().enumerate();
    let current = state.place().filter(|_| state.in_text);
    let missing = places
        .clone()
        .filter(|(_, place)| place.missing)
        .take(MARKS);
    let missing = missing.filter(|(at, _)| Some(*at) != current);
    let mut marks: Vec<_> = missing
        .map(|(_, place)| {
            let mark = Highlight::new()
                .bg(tokens.embed_error.alpha(0.0))
                .fg(tokens.embed_error);
            (vec![place.span.clone()], mark)
        })
        .collect();
    let here = places.filter(|(at, _)| Some(*at) == current);
    marks.extend(here.map(|(at, place)| {
        let mark = Highlight::new()
            .bg(tokens.search_match)
            .current_match(true)
            .ring(tokens.search_current, measures(kit).shape.line_strong)
            .key(state.place_key(at));
        (vec![place.span.clone()], mark)
    }));
    marks
}
