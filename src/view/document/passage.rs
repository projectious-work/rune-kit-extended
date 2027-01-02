//! A document inside another view, such as an answer in a conversation. It takes the height of its
//! text and does not scroll by itself; its limits and the rules for links are those of a document.

use std::rc::Rc;

use rune::{El, Tx};
#[cfg(feature = "formulas")]
use rune_kit::MarkdownRenderers;
use rune_kit::{Kit, Markdown, MissingImage};

use super::state::{DocumentState, dialect};
use super::{LINK_SCHEMES, LinkTarget};

/// Draws the text. Images are their description, because nobody asked the user whether to load them.
/// `streaming` keeps a text steady of which the end is not there yet.
pub(in crate::view) fn passage<S: 'static>(
    state: &DocumentState,
    kit: &Kit,
    streaming: bool,
    open: impl Fn(&mut S, LinkTarget, &mut Tx) + 'static,
) -> El {
    let schemes = Rc::new(LINK_SCHEMES.map(String::from));
    let allowed = Rc::clone(&schemes);
    let text = Markdown::from_shared(state.shared_source())
        .key(format!("{}/text", state.key))
        .dialect(dialect())
        .selectable(true)
        .streaming(streaming)
        // Words that move while one reads them are hard to follow.
        .streaming_motion(false)
        .missing_image(MissingImage::AltText)
        .link_targets(move |target| LinkTarget::read(target, &*allowed).is_some())
        // Rune's own menu would open a link without asking the host.
        .link_menu(false)
        .on_link_tx(move |s: &mut S, target, tx| {
            if let Some(target) = LinkTarget::read(target, &*schemes) {
                open(s, target, tx);
            }
        });
    #[cfg(feature = "formulas")]
    let text = state
        .formulas
        .draw(text, MarkdownRenderers::new(), &state.key, kit);
    let text = text.build(kit);
    #[cfg(feature = "formulas")]
    let text = state.formulas.watch(text);
    text
}
