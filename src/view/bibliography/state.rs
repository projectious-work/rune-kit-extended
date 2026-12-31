//! What a document with citations remembers.

use std::rc::Rc;
use std::sync::Arc;

use rune::Tx;
use rune_kit::markdown::{Block, Inline, parse_cached_with};

use crate::model::base::ModelError;
use crate::model::base::effort::brief;
use crate::model::bibliography::{Bibliography, CitationStyle, CitationWords, Cited};
use crate::view::document::{DocumentLimits, DocumentState, dialect, line_breaks};

/// How many works the list builds at first, and how many more with each press.
pub(super) const SHOWN: usize = 200;

/// The state of a [`CitedView`](super::CitedView). The host keeps it.
pub struct CitedState {
    key: String,
    document: DocumentState,
    /// Shared with the elements of each build, so that none copies the texts.
    cited: Rc<Cited>,
    hints: Rc<[String]>,
    /// Changes with the text, so that Rune asks again for the hints.
    version: u64,
    /// The works of the list as Markdown.
    lines: Vec<Arc<str>>,
    /// The block of the document in which each citation stands.
    blocks: Vec<usize>,
    bibtex: String,
    /// The works that are built.
    pub(super) shown: usize,
    /// The work that a citation led to.
    chosen: Option<usize>,
    /// The citation that led there, or to which the list led back.
    place: Option<usize>,
    /// Whether the mark is on the citation, and not on the work.
    pub(super) in_text: bool,
}

/// The top-level block of each citation, found by the links of its labels.
fn blocks(cited: &Cited) -> Vec<usize> {
    fn walk(blocks: &[Block], found: &mut dyn FnMut(&str)) {
        let mut links = |inline: &Inline| inline.links.iter().for_each(|link| found(&link.2));
        for block in blocks {
            match block {
                Block::Para(inline) | Block::Heading(_, inline) => links(inline),
                Block::Table(table) => {
                    let rows = table.rows.iter().flatten();
                    table.head.iter().chain(rows).for_each(&mut links);
                }
                _ => {}
            }
        }
        for block in blocks {
            match block {
                Block::Quote(inner) => walk(inner, found),
                Block::List { items, .. } => items.iter().for_each(|item| walk(item, found)),
                _ => {}
            }
        }
    }
    let mut out = vec![0; cited.places().len()];
    let parsed = parse_cached_with(&line_breaks(cited.markdown()), dialect());
    for (at, block) in parsed.iter().enumerate() {
        walk(std::slice::from_ref(block), &mut |target| {
            let place = target.strip_prefix('#').and_then(|own| cited.target(own));
            if let Some(own) = place.and_then(|(place, _)| out.get_mut(place)) {
                *own = at;
            }
        });
    }
    out
}

impl CitedState {
    /// The state of an empty document. `key` starts the keys of the elements.
    pub fn new(key: impl Into<String>) -> CitedState {
        let key = key.into();
        CitedState {
            document: DocumentState::new(format!("{key}/document")),
            key,
            cited: Rc::default(),
            hints: Rc::default(),
            version: 0,
            lines: Vec::new(),
            blocks: Vec::new(),
            bibtex: String::new(),
            shown: SHOWN,
            chosen: None,
            place: None,
            in_text: false,
        }
    }

    /// Shows a Markdown text with the citations that [`Cited::read`] finds in it. Above a limit of the
    /// citations or of a document nothing changes. A host calls it again when the text, the works, the
    /// style or the language changes; the chosen work stays, if it is still there.
    pub fn set_text(
        &mut self,
        source: &str,
        works: &Bibliography,
        style: &CitationStyle,
        words: &CitationWords,
        limits: &DocumentLimits,
    ) -> Result<(), ModelError> {
        if source.len() > limits.document_bytes {
            return Err(ModelError::LimitExceeded {
                limit: "document_bytes",
            });
        }
        let cited = Cited::read(source, works, style, words)?;
        let lines = cited.references().iter().map(|r| r.markdown());
        let lines: Vec<String> = lines.collect();
        // The list is a text of strangers like the document, so the same limits count.
        DocumentState::new("").set_source(lines.join("\n\n"), limits)?;
        self.document.set_source(cited.markdown(), limits)?;
        let chosen = self.chosen_key().map(str::to_owned);
        let same = |key: &String| cited.references().iter().position(|r| r.key == *key);
        self.chosen = chosen.as_ref().and_then(same);
        self.place = None;
        self.in_text = false;
        let keys = cited.references().iter().map(|r| r.key.as_str());
        self.bibtex = works.bibtex_of(keys);
        self.lines = lines.into_iter().map(Arc::from).collect();
        let hints = cited.references().iter().map(|r| brief(r.plain()));
        self.hints = hints.collect();
        self.cited = Rc::new(cited);
        self.version += 1;
        self.blocks = blocks(&self.cited);
        Ok(())
    }

    /// The text with its labels, the works and the citations.
    pub fn cited(&self) -> &Cited {
        &self.cited
    }

    /// The cited works in the notation of BibTeX.
    pub fn bibtex(&self) -> &str {
        &self.bibtex
    }

    /// The name of the work that a citation led to.
    pub fn chosen_key(&self) -> Option<&str> {
        let reference = self.cited.references().get(self.chosen?)?;
        Some(&reference.key)
    }

    /// Goes to a work in the list. Whether the text cites it.
    pub fn show(&mut self, key: &str, tx: &mut Tx) -> bool {
        let found = self.cited.references().iter().position(|r| r.key == key);
        if let Some(reference) = found {
            self.go_to_work(reference, None, tx);
        }
        found.is_some()
    }

    pub(super) fn key(&self) -> &str {
        &self.key
    }

    pub(super) fn document(&self) -> &DocumentState {
        &self.document
    }

    /// What the pointer shows over a link of the text: the work that it cites.
    pub(super) fn hint(&self) -> (u64, impl Fn(&str) -> Option<String> + 'static) {
        let (cited, hints) = (Rc::clone(&self.cited), Rc::clone(&self.hints));
        let hint = move |target: &str| {
            let (_, reference) = cited.target(target.strip_prefix('#')?)?;
            hints.get(reference).cloned()
        };
        (self.version, hint)
    }

    pub(super) fn line(&self, reference: usize) -> Option<Arc<str>> {
        self.lines.get(reference).map(Arc::clone)
    }

    pub(super) fn chosen(&self) -> Option<usize> {
        self.chosen
    }

    pub(super) fn place(&self) -> Option<usize> {
        self.place
    }

    pub(super) fn work_key(&self, reference: usize) -> String {
        format!("{}/work/{reference}", self.key)
    }

    pub(super) fn back_key(&self, reference: usize, at: usize) -> String {
        format!("{}/back/{at}", self.work_key(reference))
    }

    /// The key of the marked citation in the text.
    pub(super) fn place_key(&self, place: usize) -> String {
        format!("{}/place/{place}", self.key)
    }

    /// The citation at `place` leads to a work.
    pub(super) fn go_to_work(&mut self, reference: usize, place: Option<usize>, tx: &mut Tx) {
        let Some(work) = self.cited.references().get(reference) else {
            return;
        };
        let at = place.and_then(|place| work.places.iter().position(|own| *own == place));
        self.chosen = Some(reference);
        self.place = place;
        self.in_text = false;
        self.shown = self.shown.max(reference + 1);
        let back = self.back_key(reference, at.unwrap_or(0));
        // The way back is the next thing that a keyboard reaches.
        tx.focus(back, tx.by_keys());
        tx.scroll_into_view_in(self.key.clone(), self.work_key(reference));
    }

    /// The list leads back to a citation.
    pub(super) fn go_to_place(&mut self, reference: usize, place: usize, tx: &mut Tx) {
        if self.cited.places().get(place).is_none() {
            return;
        }
        self.chosen = Some(reference);
        self.place = Some(place);
        self.in_text = true;
        tx.focus(self.key.clone(), tx.by_keys());
        let (view, mark) = (self.key.clone(), self.place_key(place));
        match self.blocks.get(place) {
            // The block may be far away and not built yet.
            Some(block) => tx.scroll_center_highlight_in(view, format!("b{block}"), mark),
            None => tx.scroll_into_view_in(view, mark),
        }
    }
}
