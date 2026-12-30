//! `ReferenceMessages`: the words for numbered parts of a document and for references to them.

use super::set::message_set;
use crate::model::references::ReferenceWords;

message_set! {
    /// Every word that numbers and references in documents supply, in English by default. The `Kit`
    /// carries them, as it does [`Messages`](super::Messages).
    ReferenceMessages {
        /// Before the number of one theorem.
        theorem: "Theorem",
        /// Before the numbers of several.
        theorem_several: "Theorems",
        /// Before the number of one lemma.
        lemma: "Lemma",
        /// Before the numbers of several.
        lemma_several: "Lemmas",
        /// Before the number of one proposition.
        proposition: "Proposition",
        /// Before the numbers of several.
        proposition_several: "Propositions",
        /// Before the number of one corollary.
        corollary: "Corollary",
        /// Before the numbers of several.
        corollary_several: "Corollaries",
        /// Before the number of one conjecture.
        conjecture: "Conjecture",
        /// Before the numbers of several.
        conjecture_several: "Conjectures",
        /// Before the number of one claim.
        claim: "Claim",
        /// Before the numbers of several.
        claim_several: "Claims",
        /// Before the number of one axiom.
        axiom: "Axiom",
        /// Before the numbers of several.
        axiom_several: "Axioms",
        /// Before the number of one assumption.
        assumption: "Assumption",
        /// Before the numbers of several.
        assumption_several: "Assumptions",
        /// Before the number of one definition.
        definition: "Definition",
        /// Before the numbers of several.
        definition_several: "Definitions",
        /// Before the number of one example.
        example: "Example",
        /// Before the numbers of several.
        example_several: "Examples",
        /// Before the number of one exercise.
        exercise: "Exercise",
        /// Before the numbers of several.
        exercise_several: "Exercises",
        /// Before the number of one remark.
        remark: "Remark",
        /// Before the numbers of several.
        remark_several: "Remarks",
        /// Before the number of one proof.
        proof: "Proof",
        /// Before the numbers of several.
        proof_several: "Proofs",
        /// Before the number of one formula.
        formula: "Equation",
        /// Before the numbers of several.
        formula_several: "Equations",
        /// Before the number of one figure.
        figure: "Figure",
        /// Before the numbers of several.
        figure_several: "Figures",
        /// Before the number of one table.
        table: "Table",
        /// Before the numbers of several.
        table_several: "Tables",
        /// Before the number of one listing.
        listing: "Listing",
        /// Before the numbers of several.
        listing_several: "Listings",
        /// Before the number of one section.
        section: "Section",
        /// Before the numbers of several.
        section_several: "Sections",
        /// Between the last two of several numbers.
        and: "and",
        /// Between the ends of a range of numbers.
        to: "to",
        /// The start of a proof that says of what.
        proof_of: "Proof of {what}",
    }
}

impl ReferenceMessages {
    /// The words as the rules for numbers take them.
    pub fn words(&self) -> ReferenceWords {
        let names = [
            [&self.theorem, &self.theorem_several],
            [&self.lemma, &self.lemma_several],
            [&self.proposition, &self.proposition_several],
            [&self.corollary, &self.corollary_several],
            [&self.conjecture, &self.conjecture_several],
            [&self.claim, &self.claim_several],
            [&self.axiom, &self.axiom_several],
            [&self.assumption, &self.assumption_several],
            [&self.definition, &self.definition_several],
            [&self.example, &self.example_several],
            [&self.exercise, &self.exercise_several],
            [&self.remark, &self.remark_several],
            [&self.proof, &self.proof_several],
            [&self.formula, &self.formula_several],
            [&self.figure, &self.figure_several],
            [&self.table, &self.table_several],
            [&self.listing, &self.listing_several],
            [&self.section, &self.section_several],
        ];
        ReferenceWords {
            names: names.map(|names| names.map(String::clone)).into(),
            and: self.and.clone(),
            to: self.to.clone(),
            proof_of: self.proof_of.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ReferenceMessages;
    use crate::model::references::ReferenceKind;

    #[test]
    fn xrf021_each_kind_has_its_own_words() {
        for messages in [ReferenceMessages::default(), ReferenceMessages::german()] {
            assert_eq!(messages.words().names.len(), ReferenceKind::ALL.len());
        }
        let words = ReferenceMessages::default().words();
        for kind in ReferenceKind::ALL {
            let name = words.name(*kind, false).to_lowercase();
            let sign = if *kind == ReferenceKind::Formula {
                "equation"
            } else {
                kind.sign()
            };
            assert_eq!(name, sign);
        }
    }
}
