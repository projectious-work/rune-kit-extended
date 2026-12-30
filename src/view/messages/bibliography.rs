//! The texts of the list of works (`bibliography`). The words inside of citations and of the list are
//! [`CitationWords`](crate::model::bibliography::CitationWords).

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// The texts around citations and works, in English by default. The `Kit` carries them.
    BibliographyMessages {
        /// The heading of the list.
        title: "References",
        /// The button that copies the list as text.
        copy: "Copy list",
        /// The button that copies the works in the notation of BibTeX.
        copy_bibtex: "Copy BibTeX",
        /// What is said when something was copied.
        copied: "Copied",
        /// Before the numbers of the citations of a work.
        places: "Cited:",
        /// Behind them, if there are more; `{count}` is the number of all.
        places_all: "of {count}",
        /// The name of the button that goes to a citation in the text.
        place: "Go to citation {number} of {count}",
        /// The button that goes back to the citation that was pressed.
        back: "Back to the text",
        /// The button that shows more works; `{count}` is the number of those that are left.
        more: "Show more ({count})",
        /// Citations of works that are not there.
        missing: "Not in the bibliography: {names}",
        /// The number of mistakes in a file.
        faults: "Mistakes in the file: {count}",
        /// Behind the mistakes that are shown.
        faults_more: "and {count} more",
        /// A mistake; `{what}` is one of the next texts.
        fault: "Line {line}: {what}",
        /// A mistake in an entry with a name.
        fault_of: "Line {line}, {key}: {what}",
        /// An entry without a name.
        fault_no_key: "The entry has no name and is left out.",
        /// Two entries with one name.
        fault_key_twice: "The name is there already; the first entry counts.",
        /// A brace or quotation mark without its end.
        fault_open: "A brace or quotation mark does not end, or a value is too long; the entry is left out.",
        /// No comma between two fields.
        fault_separator: "A comma is missing before the next field.",
        /// Something that is no field.
        fault_field: "What stands here is no field; the rest of the entry is left out.",
        /// A word without a text.
        fault_unknown_word: "A word without quotation marks stands for no text.",
        /// Two fields with one name.
        fault_field_twice: "A field is there twice; the first one counts.",
        /// Above the limit of fields.
        fault_many_fields: "The entry has too many fields.",
        /// Above the limit of mistakes.
        fault_many: "There are too many mistakes; the rest was not read.",
    }
}
