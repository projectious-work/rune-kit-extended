//! Module `model.references`: numbers for theorems, formulas, figures, tables and headings, and the
//! references to them (`cross-references`).
//!
//! It knows the signs of a label, a head and a reference in a text, counts what gets a number, and
//! says how a reference reads. Where the texts of a document are is up to its reader.

#[cfg(feature = "document-reader")]
mod aid;
mod count;
mod marks;
#[cfg(any(feature = "print-view", feature = "editors-base"))]
mod plain;
mod say;
#[cfg(test)]
mod tests;

pub use count::{Numbering, ReferenceFault, ReferenceTarget, References};
#[cfg(feature = "formulas")]
pub(crate) use marks::bare_tex;
#[cfg(any(feature = "document-reader", feature = "formulas"))]
pub(crate) use marks::tex_marks;
pub use marks::{Mention, MentionForm, mentions, theorem_sign};
#[cfg(feature = "document-reader")]
pub(crate) use marks::{caption_label, caption_lead, tail_label};
#[cfg(any(feature = "print-view", feature = "editors-base"))]
pub(crate) use plain::{TextRole, TextSigns, text_signs};
pub(crate) use say::{PROOF_END, head_words};
pub use say::{ReferencePart, ReferenceRules, ReferenceWords};

macro_rules! kinds {
    ($($(#[$doc:meta])+ $name:ident $word:literal,)+) => {
        /// What a number and a reference stand for.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum ReferenceKind {
            $($(#[$doc])+ $name,)+
        }

        impl ReferenceKind {
            /// Every kind, in the order of the enum.
            pub const ALL: &'static [ReferenceKind] = &[$(ReferenceKind::$name,)+];

            /// The word that stands for it in a document, whatever the language, as in
            /// `[!theorem]`.
            pub fn sign(self) -> &'static str {
                match self {
                    $(ReferenceKind::$name => $word,)+
                }
            }
        }
    };
}

kinds! {
    /// A theorem.
    Theorem "theorem",
    /// A lemma.
    Lemma "lemma",
    /// A proposition.
    Proposition "proposition",
    /// A corollary.
    Corollary "corollary",
    /// A conjecture.
    Conjecture "conjecture",
    /// A claim.
    Claim "claim",
    /// An axiom.
    Axiom "axiom",
    /// An assumption.
    Assumption "assumption",
    /// A definition.
    Definition "definition",
    /// An example.
    Example "example",
    /// An exercise.
    Exercise "exercise",
    /// A remark.
    Remark "remark",
    /// A proof. It has no number and ends with a sign.
    Proof "proof",
    /// A formula on a line of its own.
    Formula "formula",
    /// A picture or diagram.
    Figure "figure",
    /// A table.
    Table "table",
    /// Lines of code.
    Listing "listing",
    /// A heading.
    Section "section",
}

impl ReferenceKind {
    /// Whether it stands in a block that begins with its sign, such as a theorem.
    pub fn is_statement(self) -> bool {
        self <= ReferenceKind::Proof
    }
}
