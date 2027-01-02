//! `DocumentView`: draws the document.

use std::rc::Rc;

use rune::{El, Image, ScrollSpec, Tx, col};
use rune_kit::{Highlight, Kit, Markdown, MarkdownRenderers, MarkdownStyle, MissingImage};

use super::block_view::{BlockViews, Report, renderers};
use super::pictures::Described;
use super::state::{DocumentLimits, DocumentState, dialect};
use super::{LINK_SCHEMES, LinkTarget};
use crate::model::base::Loadable;
use crate::view::patterns::{StatePanel, loadable};
use crate::view::tokens::{DocumentTokens, measures, text_roles};

/// What the user did in a document.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentEvent {
    /// The user activated a link. The host decides whether and how to open it.
    Link(LinkTarget),
    /// The committed state of a block changed, such as the viewport of a chart. The state is
    /// in [`DocumentState::block`] already.
    Block {
        /// Which block, from 0.
        number: usize,
    },
}

type Handler<S> = Rc<dyn Fn(&mut S, DocumentEvent, &mut Tx)>;
/// Gives the picture for the source of an image, as the document writes it.
type Resolver = Rc<dyn Fn(&str) -> Option<Image>>;

/// Whether an image that the host decoded may be drawn. One that has no size yet, because it is
/// still decoding or failed, cannot be checked and may not.
pub(in crate::view) fn fits(image: &Image, limits: DocumentLimits) -> bool {
    image.size().is_some_and(|[width, height]| {
        u64::from(width) * u64::from(height) <= limits.image_pixels as u64
    }) && image.decoded_bytes() <= limits.image_bytes
}

/// A document that the user can read, select and copy.
#[must_use = "build gives the element"]
pub struct DocumentView<S> {
    emit: Option<Handler<S>>,
    schemes: Vec<String>,
    images: Option<Resolver>,
    limits: DocumentLimits,
    renderers: MarkdownRenderers,
    blocks: Option<BlockViews<S>>,
    data: Loadable<()>,
}

impl<S: 'static> Default for DocumentView<S> {
    fn default() -> Self {
        DocumentView::new()
    }
}

impl<S: 'static> DocumentView<S> {
    /// A view whose links do nothing and whose images are placeholders.
    pub fn new() -> DocumentView<S> {
        DocumentView {
            emit: None,
            schemes: LINK_SCHEMES.map(String::from).into(),
            images: None,
            limits: DocumentLimits::default(),
            renderers: MarkdownRenderers::new(),
            blocks: None,
            data: Loadable::Ready(()),
        }
    }

    /// Reports what the user does.
    pub fn on_event(mut self, f: impl Fn(&mut S, DocumentEvent, &mut Tx) + 'static) -> Self {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The schemes of addresses that a link may have, instead of [`LINK_SCHEMES`].
    pub fn link_schemes(mut self, schemes: impl IntoIterator<Item = String>) -> Self {
        self.schemes = schemes.into_iter().collect();
        self
    }

    /// Asks the host for the picture of an image. The host decides whether to load it.
    pub fn images(mut self, f: impl Fn(&str) -> Option<Image> + 'static) -> Self {
        self.images = Some(Rc::new(f));
        self
    }

    /// The limits; the view uses those for images.
    pub fn limits(mut self, limits: DocumentLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Renderers of fenced blocks for this document only (`RKA-043`).
    pub fn renderers(mut self, renderers: MarkdownRenderers) -> Self {
        self.renderers = renderers;
        self
    }

    /// Draws the data blocks of the document, those of [`DocumentState::set_kinds`].
    pub fn blocks(mut self, blocks: BlockViews<S>) -> Self {
        self.blocks = Some(blocks);
        self
    }

    /// Whether the document is there; the view shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// The element, which takes the size its parent gives it and scrolls.
    pub fn build(self, state: &DocumentState, kit: &Kit) -> El {
        let place = format!("{}/state", state.key);
        if !matches!(self.data, Loadable::Ready(())) {
            return loadable(place, &self.data, kit, |()| col());
        }
        if state.source().trim().is_empty() {
            return StatePanel::empty(place).build(kit);
        }
        let tokens = kit.ext::<DocumentTokens>();
        let ring = measures(kit).shape.line_strong;
        let current = state.current();
        let (first, marked) = state.marked();
        let marks = marked.iter().enumerate().map(|(at, ranges)| {
            let at = first + at;
            let mark = Highlight::new().bg(tokens.search_match);
            let mark = if Some(at) == current {
                mark.current_match(true).ring(tokens.search_current, ring)
            } else {
                mark
            };
            (ranges.clone(), mark)
        });
        let fences = match self.blocks {
            Some(blocks) => {
                let report = self.emit.clone().map(|emit| -> Report<S> {
                    Rc::new(move |s, number, tx| emit(s, DocumentEvent::Block { number }, tx))
                });
                renderers(blocks, state, report, self.renderers, kit)
            }
            None => self.renderers,
        };
        let schemes = Rc::new(self.schemes);
        let allowed = Rc::clone(&schemes);
        let (images, limits) = (self.images, self.limits);
        let style = style(kit);
        let described = Described::new(state).map(Rc::new);
        let stand_in = described.clone();
        let mut text = Markdown::from_shared(state.shared_source())
            .key(format!("{}/text", state.key))
            .style(style.clone())
            .dialect(dialect())
            .highlights(marks)
            .windowed(true)
            .selectable(true)
            .missing_image(MissingImage::AltText)
            .link_targets(move |target| LinkTarget::read(target, &allowed).is_some())
            // Rune's own menu would open a link without asking the host.
            .link_menu(false)
            .images(move |source| {
                let image = images.as_ref().and_then(|resolve| resolve(source));
                let image = image.filter(|image| fits(image, limits));
                image.or_else(|| stand_in.as_ref()?.stand_in(source))
            });
        if let Some(described) = described {
            let kit = kit.clone();
            text = text.image_frame(move |image, frame| described.draw(image, frame, &style, &kit));
        }
        let labels = Rc::clone(&state.labels);
        if self.emit.is_some() || !labels.is_empty() {
            let (emit, key) = (self.emit, state.key.clone());
            text = text.on_link_tx(move |s: &mut S, target, tx| {
                let Some(target) = LinkTarget::read(target, &schemes) else {
                    return;
                };
                if let LinkTarget::Anchor(label) = &target
                    && let Some(block) = labels.get(label)
                {
                    tx.scroll_into_view_in(key.clone(), block.clone());
                }
                if let Some(emit) = &emit {
                    emit(s, DocumentEvent::Link(target), tx);
                }
            });
        }
        #[cfg(feature = "math")]
        let text = state.formulas.draw(text, fences, &state.key, kit);
        #[cfg(not(feature = "math"))]
        let text = text.renderers(fences);
        let text = text.build(kit).w_full().max_w(tokens.content_width);
        #[cfg(feature = "math")]
        let text = state.formulas.watch(text);
        col()
            .key(state.key.clone())
            .role("document")
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .fill(kit.c.bg_base)
            .scroll(ScrollSpec::default())
            .child(
                col()
                    .w_full()
                    .items_center()
                    .padding(measures(kit).space.section)
                    .child(text),
            )
    }
}

/// How a document looks: the headings in the letters and sizes of the layer, one step below those of
/// a page, because a document stands inside one.
pub(in crate::view) fn style(kit: &Kit) -> MarkdownStyle {
    let roles = text_roles(kit);
    [roles.h2, roles.h3, roles.h4, roles.h5]
        .into_iter()
        .zip(1..)
        .fold(MarkdownStyle::from_kit(kit), |style, (role, level)| {
            style.heading_font(level, roles.style(role))
        })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rune::image::ImageCache;

    use super::{DocumentLimits, fits};

    #[test]
    fn doc023_an_image_without_a_size_may_not_be_drawn() {
        let cache = ImageCache::new(Arc::new(|| {}));
        let broken = cache.load(&b"no picture"[..]);
        assert!(broken.wait().is_err());
        assert!(!fits(&broken, DocumentLimits::default()));
    }
}
