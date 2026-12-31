//! The texts of the formula input (`formula-input`).

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// The texts that the formula input supplies, in English by default. The `Kit` carries them, so
    /// a host replaces them once with `Kit::with_ext`.
    MathInputMessages {
        /// The field while it is empty.
        placeholder: r"Type TeX, such as \frac{a}{b}",
        /// The name of the preview for assistive technology; `{formula}` is the formula in words.
        preview: "Preview: {formula}",
        /// The preview while nothing is typed.
        empty: "The formula appears here",
        /// The toolbar.
        signs: "Insert signs",
        /// The choice of what the toolbar offers.
        groups: "Kind of signs",
        /// Fractions, roots, sums and the like.
        structures: "Structures",
        /// Greek letters.
        greek: "Greek",
        /// Operators and relations.
        operators: "Signs",
        /// Arrows and logic.
        arrows: "Arrows",
        /// `\frac`.
        fraction: "Fraction",
        /// `\sqrt`.
        root: "Square root",
        /// `\sqrt[n]`.
        nth_root: "Root with index",
        /// `^`.
        power: "Superscript",
        /// `_`.
        index: "Subscript",
        /// `\sum`.
        sum: "Sum",
        /// `\prod`.
        product: "Product",
        /// `\int`.
        integral: "Integral",
        /// `\lim`.
        limit: "Limit",
        /// `\left( \right)`.
        parentheses: "Parentheses that grow",
        /// `\left| \right|`.
        absolute: "Absolute value",
        /// `pmatrix`.
        matrix: "Matrix",
        /// `cases`.
        cases: "Cases",
        /// `\vec`.
        vector: "Vector",
        /// `\overline`.
        overline: "Line above",
        /// `\text`.
        words: "Words",
        /// The button and the box in the toolbar of an editor.
        formula: "Formula",
        /// The choice between a formula within a sentence and one of its own.
        place: "Place",
        /// Within a sentence.
        in_line: "In the line",
        /// As a paragraph of its own.
        own_line: "On its own line",
        /// The button that puts the formula in the text.
        insert: "Insert formula",
        /// The button that changes the formula at the caret.
        change: "Change formula",
    }
}
