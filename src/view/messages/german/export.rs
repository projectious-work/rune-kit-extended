//! The German texts of [`ExportMessages`] and `PrintMessages`.

use crate::view::messages::ExportMessages;
#[cfg(feature = "print")]
use crate::view::messages::PrintMessages;

german_texts! {
    ExportMessages {
        export: "Exportieren",
        export_as: "Als {format} exportieren",
        exporting: "Das Bild wird erstellt …",
        csv: "CSV",
        tsv: "TSV",
        excel: "Excel",
        png: "PNG",
        svg: "SVG",
        pdf: "PDF",
        link_from: "Von",
        link_to: "Nach",
    }
}

#[cfg(feature = "print")]
german_texts! {
    PrintMessages {
        preview: "Druckvorschau",
        paper: "Papier",
        orientation: "Ausrichtung",
        portrait: "Hochformat",
        landscape: "Querformat",
        print: "Drucken",
        cancel: "Abbrechen",
        printing: "Seite {number} von {count} wird gezeichnet …",
        previous: "Vorige Seite",
        next: "Nächste Seite",
        page: "Seite {number} von {count}",
        too_long: "Das Dokument ist zum Drucken zu lang.",
        task: "Vorgang",
        start: "Anfang",
        end: "Ende",
        yes: "Ja",
        no: "Nein",
    }
}
