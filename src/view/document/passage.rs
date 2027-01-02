//! A document inside another view, such as an answer in a conversation. It takes the height of its
//! text and does not scroll by itself; its limits and the rules for links are those of a document.

use std::rc::Rc;

#[cfg(feature = "mailbox")]
use rune::Image;
use rune::{El, Tx};
#[cfg(feature = "math")]
use rune_kit::MarkdownRenderers;
use rune_kit::{Kit, Markdown, MissingImage};

#[cfg(feature = "mailbox")]
use super::state::DocumentLimits;
use super::state::{DocumentState, dialect};
#[cfg(feature = "mailbox")]
use super::surface::{fits, style};
use super::{LINK_SCHEMES, LinkTarget};

/// Draws the text. Images are their description, because nobody asked the user whether to load them.
/// `streaming` keeps a text steady of which the end is not there yet.
#[cfg(feature = "assistant")]
pub(in crate::view) fn passage<S: 'static>(
    state: &DocumentState,
    kit: &Kit,
    streaming: bool,
    open: impl Fn(&mut S, LinkTarget, &mut Tx) + 'static,
) -> El {
    let text = linked(state, open)
        .streaming(streaming)
        // Words that move while one reads them are hard to follow.
        .streaming_motion(false);
    finish(state, kit, text)
}

/// Draws the text of a message, of which only what is near the view is built. `images` gives the
/// picture for its place, if the user may see it; all others are their description.
#[cfg(feature = "mailbox")]
pub(in crate::view) fn letter<S: 'static>(
    state: &DocumentState,
    kit: &Kit,
    images: impl Fn(&str) -> Option<Image> + 'static,
    open: impl Fn(&mut S, LinkTarget, &mut Tx) + 'static,
) -> El {
    let limits = DocumentLimits::default();
    let text = linked(state, open)
        .style(style(kit))
        .windowed(true)
        .images(move |source| images(source).filter(|image| fits(image, limits)));
    finish(state, kit, text)
}

fn linked<S: 'static>(
    state: &DocumentState,
    open: impl Fn(&mut S, LinkTarget, &mut Tx) + 'static,
) -> Markdown {
    let schemes = Rc::new(LINK_SCHEMES.map(String::from));
    let allowed = Rc::clone(&schemes);
    Markdown::from_shared(state.shared_source())
        .key(format!("{}/text", state.key))
        .dialect(dialect())
        .selectable(true)
        .missing_image(MissingImage::AltText)
        .link_targets(move |target| LinkTarget::read(target, &*allowed).is_some())
        // Rune's own menu would open a link without asking the host.
        .link_menu(false)
        .on_link_tx(move |s: &mut S, target, tx| {
            if let Some(target) = LinkTarget::read(target, &*schemes) {
                open(s, target, tx);
            }
        })
}

fn finish(state: &DocumentState, kit: &Kit, text: Markdown) -> El {
    // Only the formulas have something to keep.
    #[cfg(not(feature = "math"))]
    let _ = state;
    #[cfg(feature = "math")]
    let text = state
        .formulas
        .draw(text, MarkdownRenderers::new(), &state.key, kit);
    let text = text.build(kit);
    #[cfg(feature = "math")]
    let text = state.formulas.watch(text);
    text
}
