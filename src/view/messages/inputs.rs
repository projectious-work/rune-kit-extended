//! The texts of the form fields and inputs that came after [`Messages`](super::Messages)
//! (`forms-and-validation@v2`), and how a date is written.

use rune_kit::{DateLabels, DateOrder, Kit, KitExt};

/// Makes a type of texts from a table. The description of each text, its field, its English default
/// and its German text stand together, so that none can be forgotten.
macro_rules! texts {
    (
        $(#[$type_doc:meta])+ $name:ident {
            $($(#[$doc:meta])+ $field:ident: $english:literal | $german:literal,)+
        }
    ) => {
        $(#[$type_doc])+
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for $name {
            fn default() -> $name {
                $name {
                    $($field: $english.into(),)+
                }
            }
        }

        impl $name {
            /// The same texts in German.
            pub fn german() -> $name {
                $name {
                    $($field: $german.into(),)+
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
    /// The texts of the newer form fields and inputs, in English by default. The `Kit` carries it,
    /// so a host replaces it once with `Kit::with_ext`.
    InputMessages {
        /// Shown in a list to choose from while nothing is chosen.
        list_placeholder: "Choose…" | "Auswählen …",
        /// The entry that takes the choice of a field back that is not required.
        list_none: "No choice" | "Keine Auswahl",
        /// The search field over records.
        record_search: "Search" | "Suchen",
        /// How many records a search found; knows `{count}` and `{total}`.
        record_count: "{count} of {total}" | "{count} von {total}",
        /// Shown when no record holds the words of the search.
        record_none: "Nothing found" | "Nichts gefunden",
        /// Shown when a text of a fixed form was left before its end.
        mask_incomplete: "Something is missing here" | "Hier fehlt noch etwas",
        /// The name of a star, and what is said of a judgement; knows `{count}` and `{total}`.
        rating_stars: "{count} of {total} stars" | "{count} von {total} Sternen",
        /// The button that takes the stars back.
        rating_clear: "Remove the rating" | "Bewertung entfernen",
        /// Shown on an empty pad for a signature.
        signature_hint: "Sign here" | "Hier unterschreiben",
        /// Said of an empty pad for a signature.
        signature_empty: "Not signed yet" | "Noch nicht unterschrieben",
        /// Said of a pad with a signature.
        signature_there: "Signed" | "Unterschrieben",
        /// The button that takes the last line of a signature back.
        signature_undo: "Undo" | "Rückgängig",
        /// The button that empties the pad.
        signature_clear: "Clear" | "Leeren",
        /// The button that offers a field for the name instead of the pad.
        signature_type: "Type the name instead" | "Stattdessen Namen eintippen",
        /// The button that offers the pad instead of the name.
        signature_draw: "Sign by hand instead" | "Stattdessen von Hand unterschreiben",
        /// The field for the name.
        signature_name: "First and last name" | "Vor- und Nachname",
        /// The name of a row of a group; knows `{item}` and `{place}`.
        group_row: "{item} {place}" | "{item} {place}",
        /// The button that adds a row; knows `{item}`.
        group_add: "Add {item}" | "{item} hinzufügen",
        /// The button that removes a row; knows `{row}`.
        group_remove: "Remove {row}" | "{row} entfernen",
        /// The button that moves a row toward the start; knows `{row}`.
        group_up: "Move {row} up" | "{row} nach oben",
        /// The button that moves a row toward the end; knows `{row}`.
        group_down: "Move {row} down" | "{row} nach unten",
        /// Said after a row was removed; knows `{row}`.
        group_removed: "{row} removed" | "{row} entfernt",
        /// Said after a row was moved; knows `{item}`, `{place}` and `{count}`.
        group_moved: "{item} is now {place} of {count}" | "{item} steht jetzt an Stelle {place} von {count}",
        /// Shown in a group without rows.
        group_empty: "No entries yet" | "Noch keine Einträge",
        /// Shown when a group takes no more rows; knows `{max}`.
        group_full: "No more than {max} entries" | "Höchstens {max} Einträge",
        /// Shown when parts of a date are missing or the calendar has no such day.
        date_incomplete: "Enter a complete date" | "Geben Sie ein vollständiges Datum ein",
        /// Shown for a day before the first one that is allowed; knows `{date}`.
        date_early: "Not before {date}" | "Nicht vor dem {date}",
        /// Shown for a day after the last one that is allowed; knows `{date}`.
        date_late: "Not after {date}" | "Nicht nach dem {date}",
        /// Where the user is in a form with several pages; knows `{page}` and `{count}`.
        form_page: "Page {page} of {count}" | "Seite {page} von {count}",
        /// The button to the next page of a form.
        form_next: "Next" | "Weiter",
        /// The button to the page before.
        form_back: "Back" | "Zurück",
        /// The button that opens the calendar.
        date_choose: "Choose a date" | "Datum auswählen",
        /// The name of the calendar; the month follows it.
        date_calendar: "Calendar" | "Kalender",
        /// The part of a date.
        date_year: "Year" | "Jahr",
        /// The part of a date.
        date_month: "Month" | "Monat",
        /// The part of a date.
        date_day: "Day" | "Tag",
        /// Said of a part of a date without a value.
        date_empty: "Empty" | "Leer",
        /// Stands in the place of a missing year.
        date_year_sign: "yyyy" | "JJJJ",
        /// Stands in the place of a missing month.
        date_month_sign: "mm" | "MM",
        /// Stands in the place of a missing day.
        date_day_sign: "dd" | "TT",
        /// A button of the calendar.
        date_previous_year: "Previous year" | "Voriges Jahr",
        /// A button of the calendar.
        date_previous_month: "Previous month" | "Voriger Monat",
        /// A button of the calendar.
        date_next_month: "Next month" | "Nächster Monat",
        /// A button of the calendar.
        date_next_year: "Next year" | "Nächstes Jahr",
        /// The months, separated by spaces.
        date_months: "January February March April May June July August September October November December"
            | "Januar Februar März April Mai Juni Juli August September Oktober November Dezember",
        /// The short names of the months, separated by spaces.
        date_months_short: "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec"
            | "Jan Feb Mär Apr Mai Jun Jul Aug Sep Okt Nov Dez",
        /// The days of the week from Monday, separated by spaces.
        date_weekdays: "Monday Tuesday Wednesday Thursday Friday Saturday Sunday"
            | "Montag Dienstag Mittwoch Donnerstag Freitag Samstag Sonntag",
        /// The short names of the days of the week from Monday, separated by spaces.
        date_weekdays_short: "Mo Tu We Th Fr Sa Su" | "Mo Di Mi Do Fr Sa So",
        /// The heading of the calendar; knows `{month}` and `{year}`.
        date_title: "{month} {year}" | "{month} {year}",
        /// A day as it is read out; knows `{weekday}`, `{day}`, `{month}` and `{year}`.
        date_day_name: "{weekday}, {day} {month} {year}" | "{weekday}, {day}. {month} {year}",
        /// A day in a table or beside a drawing, with the short name of its month; knows `{day}`,
        /// `{month}` and `{year}`.
        written_day: "{day} {month} {year}" | "{day}. {month} {year}",
        /// A day whose year is clear from its place; knows `{day}` and `{month}`.
        written_day_short: "{day} {month}" | "{day}. {month}",
        /// A month beside a drawing, with its short name; knows `{month}` and `{year}`.
        written_month: "{month} {year}" | "{month} {year}",
    }
}

/// How a date is written: a convention of the locale (`RKA-082`) that [`Locale`](super::Locale)
/// does not hold. The `Kit` carries it. The neutral one is `2026-12-29`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DateStyle {
    /// The order of year, month and day.
    pub order: DateOrder,
    /// What stands between them.
    pub separator: char,
}

impl Default for DateStyle {
    fn default() -> DateStyle {
        DateStyle::new(DateOrder::Ymd, '-')
    }
}

impl DateStyle {
    /// Dates in this order with this sign between the parts.
    pub fn new(order: DateOrder, separator: char) -> DateStyle {
        DateStyle { order, separator }
    }

    /// `29.12.2026`.
    pub fn german() -> DateStyle {
        DateStyle::new(DateOrder::Dmy, '.')
    }
}

impl KitExt for DateStyle {
    fn derive(_: &Kit) -> DateStyle {
        DateStyle::default()
    }
}

/// The parts of a text that holds `N` words. A missing one stays empty.
fn words<const N: usize>(text: &str) -> [String; N] {
    let mut parts = text.split_whitespace();
    std::array::from_fn(|_| parts.next().unwrap_or_default().to_owned())
}

/// The words of a week from Monday, in the order from Sunday that Rune Kit asks for.
fn from_sunday(text: &str) -> [String; 7] {
    let mut days: [String; 7] = words(text);
    days.rotate_right(1);
    days
}

impl InputMessages {
    /// The texts of Rune Kit's date field and calendar.
    pub(in crate::view) fn date_labels(&self) -> DateLabels {
        DateLabels::new()
            .months(words::<12>(&self.date_months))
            .months_short(words::<12>(&self.date_months_short))
            .weekdays_full(from_sunday(&self.date_weekdays))
            .weekdays_short(from_sunday(&self.date_weekdays_short))
            .month_title_pattern(self.date_title.clone())
            .day_label_pattern(self.date_day_name.clone())
            .prev_year(self.date_previous_year.clone())
            .prev_month(self.date_previous_month.clone())
            .next_month(self.date_next_month.clone())
            .next_year(self.date_next_year.clone())
            .calendar(self.date_calendar.clone())
            .choose_date(self.date_choose.clone())
            .year(self.date_year.clone())
            .month(self.date_month.clone())
            .day(self.date_day.clone())
            .empty(self.date_empty.clone())
            .year_placeholder(self.date_year_sign.clone())
            .month_placeholder(self.date_month_sign.clone())
            .day_placeholder(self.date_day_sign.clone())
    }
}
