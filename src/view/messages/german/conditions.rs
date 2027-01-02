//! The German texts of [`ConditionMessages`].

use crate::view::messages::ConditionMessages;

german_texts! {
    ConditionMessages {
        conditions: "Bedingungen",
        match_all: "Alle davon treffen zu",
        match_any: "Mindestens eine davon trifft zu",
        match_by: "Wie die Bedingungen zusammenwirken",
        add: "Bedingung hinzufügen",
        add_group: "Gruppe hinzufügen",
        remove: "Entfernen: {label}",
        remove_group: "Gruppe entfernen",
        field: "Feld",
        operator: "Vergleich",
        value: "Wert",
        none: "Keine Bedingungen",
        open: "…",
        no_value: "Geben Sie einen Wert ein",
        no_number: "Geben Sie eine Zahl ein",
        unknown_field: "Das Feld „{label}“ gibt es nicht mehr. Wählen Sie ein anderes.",
        unfit_operator: "Dieses Feld lässt sich so nicht vergleichen. Wählen Sie einen anderen Vergleich.",
        unfit_value: "Dieses Feld hat den Wert nicht mehr. Wählen Sie einen anderen.",
        gone: "{label} (gibt es nicht mehr)",
        yes: "ja",
        no: "nein",
        word_and: " und ",
        word_or: " oder ",
        op_is: "ist",
        op_is_not: "ist nicht",
        op_contains: "enthält",
        op_contains_not: "enthält nicht",
        op_at_least: "ist mindestens",
        op_at_most: "ist höchstens",
        op_from: "ist ab",
        op_until: "ist bis",
        op_missing: "ist leer",
        op_present: "ist nicht leer",
    }
}
