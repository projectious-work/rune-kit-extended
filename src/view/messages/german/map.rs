//! The German texts of [`MapMessages`].

use crate::view::messages::MapMessages;

german_texts! {
    MapMessages {
        item: "Bezeichnung",
        value: "Wert",
        place_value: "Größe",
        link_value: "Menge",
        link: "{from} – {to}",
        no_value: "Kein Wert",
        legend: "Legende",
        below: "Unter {high}",
        between: "{low} bis {high}",
        from: "{low} und mehr",
        summary_regions: "Gebiete mit einem Wert: {count}. Höchster Wert: {highest}, {high}. Niedrigster Wert: {lowest}, {low}.",
        summary_places: "Orte: {count}.",
        summary_links: "Verbindungen: {count}.",
        summary_plain: "Gebiete: {count}.",
        summary_missing: "Ohne Wert: {count}.",
        off_map: "Nicht auf dieser Karte: {count}. Die Tabelle enthält sie.",
        point: "{name}: {values}",
    }
}
