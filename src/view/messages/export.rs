//! The texts of exporting and printing (`chart-export`, `print-view`).

use rune_kit::{Kit, KitExt};

/// Makes a type of texts from a table: the description of each text, its field and its English
/// default stand together, so that none can be forgotten.
macro_rules! texts {
    ($(#[$about:meta])+ $name:ident { $($(#[$doc:meta])+ $field:ident: $text:literal,)+ }) => {
        $(#[$about])+
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for $name {
            fn default() -> $name {
                $name {
                    $($field: $text.into(),)+
                }
            }
        }

        impl KitExt for $name {
            fn derive(_: &Kit) -> $name {
                $name::default()
            }
        }
    };
}

texts! {
    /// The texts of the export buttons, in English by default. The `Kit` carries them, so a host
    /// replaces them once with `Kit::with_ext`.
    ExportMessages {
        /// The name of the group of buttons.
        export: "Export",
        /// The name of a button; knows `{format}`.
        export_as: "Export as {format}",
        /// While a picture is made.
        exporting: "Making the picture…",
        /// The name of the format for the rows as text.
        csv: "CSV",
        /// The name of the format with tabs.
        tsv: "TSV",
        /// The name of the format for Excel.
        excel: "Excel",
        /// The name of the format for a picture.
        png: "PNG",
        /// The name of the format for a drawing.
        svg: "SVG",
        /// The name of the format for pages.
        pdf: "PDF",
        /// The title of the column with the node that a link of a flow comes from.
        link_from: "From",
        /// The title of the column with the node that a link of a flow goes to.
        link_to: "To",
    }
}

#[cfg(feature = "print")]
texts! {
    /// The texts of the print view and of the pages, in English by default.
    PrintMessages {
        /// The name of the view.
        preview: "Print preview",
        /// The name of the choice of the paper.
        paper: "Paper",
        /// The name of the choice of how the paper lies.
        orientation: "Orientation",
        /// Paper that stands upright.
        portrait: "Portrait",
        /// Paper that lies across.
        landscape: "Landscape",
        /// The button that prints.
        print: "Print",
        /// The button that stops printing.
        cancel: "Cancel",
        /// While pages are drawn; knows `{number}` and `{count}`.
        printing: "Drawing page {number} of {count}…",
        /// The button to the page before.
        previous: "Previous page",
        /// The button to the next page.
        next: "Next page",
        /// The number of a page; knows `{number}` and `{count}`.
        page: "Page {number} of {count}",
        /// Said instead of the pages of a document that is too long.
        too_long: "The document is too long to print.",
        /// The title of the column with the tasks of a plan.
        task: "Task",
        /// The title of the column with the first days.
        start: "Start",
        /// The title of the column with the last days.
        end: "End",
        /// A cell of a table that holds yes.
        yes: "Yes",
        /// A cell of a table that holds no.
        no: "No",
    }
}
