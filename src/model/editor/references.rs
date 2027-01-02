//! Numbers and references in a document of blocks (`cross-references`).

use std::collections::HashMap;
use std::ops::Range;

use super::{BlockDocument, BlockId, BlockKind, RichText, TextStyle};
use crate::model::references::{
    Numbering, PROOF_END, ReferenceKind, ReferenceRules, References, TextRole, TextSigns, mentions,
    tex_marks, text_signs, theorem_sign,
};

/// The numbers of a document of blocks, and what is shown in place of the signs in its texts.
#[derive(Clone, Debug, Default)]
pub(crate) struct BlockReferences {
    pub(crate) references: References,
    signs: HashMap<BlockId, TextSigns>,
    /// The numbers of formulas with a label.
    formulas: HashMap<BlockId, String>,
}

#[cfg_attr(not(feature = "formulas"), allow(dead_code))] // Only set texts show them.
impl BlockReferences {
    pub(crate) fn new(document: &BlockDocument, rules: &ReferenceRules) -> BlockReferences {
        let blocks = document.blocks();
        let levels = blocks.iter().filter_map(|block| match block.kind {
            BlockKind::Heading(level) => Some(level),
            _ => None,
        });
        let mut count = Numbering::new(rules, levels.collect::<Vec<_>>());
        let mut out = BlockReferences::default();
        // The last paragraph of a proof that has not ended.
        let mut proof: Option<BlockId> = None;
        for (at, block) in blocks.iter().enumerate() {
            let text = block.text.text();
            let quote = block.kind == BlockKind::Quote;
            let head = quote && theorem_sign(text).is_some();
            if (!quote || head)
                && let Some(last) = proof.take()
            {
                out.end(document, last);
            }
            let role = match block.kind {
                BlockKind::Heading(level) => TextRole::Heading(level),
                BlockKind::Quote => TextRole::Statement,
                BlockKind::Paragraph => {
                    let before = at.checked_sub(1).and_then(|at| blocks.get(at));
                    let picture = before.filter(|b| matches!(b.kind, BlockKind::Image { .. }));
                    TextRole::Paragraph(picture.map(|b| b.text.text()))
                }
                BlockKind::Formula => {
                    let marks = tex_marks(text);
                    if let Some(tag) = marks.tag {
                        count.tagged(marks.label.as_deref(), &tag);
                    } else if let Some(label) = marks.label {
                        let number = count.count(ReferenceKind::Formula, Some(&label), "");
                        out.formulas.insert(block.id, format!("({number})"));
                    }
                    continue;
                }
                _ => continue,
            };
            let signs = text_signs(text, role, &mut count, rules);
            if signs.head == Some(ReferenceKind::Proof) || (quote && proof.is_some()) {
                proof = Some(block.id);
            }
            if !signs.signs.is_empty() {
                out.signs.insert(block.id, signs);
            }
        }
        if let Some(last) = proof {
            out.end(document, last);
        }
        out.references = count.finish();
        out
    }

    /// Puts the sign at the end of a proof.
    fn end(&mut self, document: &BlockDocument, last: BlockId) {
        let end = document
            .get(last)
            .map_or(0, |block| block.text.text().len());
        let signs = self.signs.entry(last).or_default();
        signs.signs.push((end..end, PROOF_END.to_owned()));
    }

    /// The number of a formula, in brackets.
    pub(crate) fn formula(&self, block: BlockId) -> Option<&str> {
        self.formulas.get(&block).map(String::as_str)
    }

    /// What is shown in a text in place of its signs and references. `block` names it, unless it is a
    /// cell of a table.
    pub(crate) fn signs(
        &self,
        block: Option<BlockId>,
        text: &RichText,
        rules: &ReferenceRules,
    ) -> TextSigns {
        let own = block.and_then(|block| self.signs.get(&block));
        let mut out = own.cloned().unwrap_or_default();
        let fixed = |range: &Range<usize>| {
            text.styles().iter().any(|s| {
                let whole = matches!(
                    s.style,
                    TextStyle::Code | TextStyle::Link(_) | TextStyle::Mention(_)
                );
                whole && s.range.start < range.end && range.start < s.range.end
            })
        };
        for mention in mentions(text.text()) {
            if !fixed(&mention.range)
                && let Some(words) = self.references.words(&mention, rules)
            {
                out.signs.push((mention.range, words));
            }
        }
        out.signs.sort_by_key(|(range, _)| (range.start, range.end));
        // A sign that another one holds, such as a reference in the title of a picture.
        let mut end = 0;
        out.signs.retain(|(range, _)| {
            let free = range.start >= end;
            end = end.max(range.end);
            free
        });
        out
    }
}
