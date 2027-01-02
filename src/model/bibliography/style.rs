//! How citations and the list look.

/// What stands in the text for a work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CitationLabel {
    /// Its number in the list: `[1]`.
    #[default]
    Number,
    /// Who wrote it, and when: `(Knuth 1984)`.
    AuthorYear,
    /// The first letters of the names, and the year: `[Knu84]`.
    Letters,
}

/// The order of the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ReferenceOrder {
    /// As the text cites the works.
    #[default]
    Cited,
    /// By the names of the authors, the year and the title. Accents and the words before a family name
    /// do not count.
    Name,
}

/// How citations and the list look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CitationStyle {
    /// What stands in the text.
    pub label: CitationLabel,
    /// The order of the list. With [`CitationLabel::AuthorYear`] it is always the one by name, because a
    /// reader looks for the name.
    pub order: ReferenceOrder,
    /// With more authors than that, a citation names the first one and `et al.`
    pub names_in_text: usize,
    /// The same for the list.
    pub names_in_list: usize,
    /// Whether the list shortens given names to their first letters.
    pub initials: bool,
}

impl CitationStyle {
    /// Numbers in the order of the text.
    pub fn numbers() -> CitationStyle {
        CitationStyle {
            label: CitationLabel::Number,
            order: ReferenceOrder::Cited,
            names_in_text: 2,
            names_in_list: 10,
            initials: false,
        }
    }

    /// Names and years.
    pub fn author_year() -> CitationStyle {
        CitationStyle {
            label: CitationLabel::AuthorYear,
            order: ReferenceOrder::Name,
            ..CitationStyle::numbers()
        }
    }

    /// Letters of the names and the year.
    pub fn letters() -> CitationStyle {
        CitationStyle {
            label: CitationLabel::Letters,
            ..CitationStyle::author_year()
        }
    }

    pub(super) fn by_name(&self) -> bool {
        self.order == ReferenceOrder::Name || self.label == CitationLabel::AuthorYear
    }
}

impl Default for CitationStyle {
    fn default() -> CitationStyle {
        CitationStyle::numbers()
    }
}

macro_rules! words {
    ($($(#[$doc:meta])+ $field:ident: $text:literal,)+) => {
        /// The words of citations and of the list, in English by default. `German` texts come with
        /// `view::messages`.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct CitationWords {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for CitationWords {
            fn default() -> CitationWords {
                CitationWords { $($field: $text.into(),)+ }
            }
        }
    };
}

words! {
    /// Between the last two names.
    and: "and",
    /// Instead of further names.
    others: "et al.",
    /// Before one page.
    page: "p.",
    /// Before several pages.
    pages: "pp.",
    /// Before the work that contains another one.
    inside: "In:",
    /// Behind the name of an editor.
    editor: "(ed.)",
    /// Behind the names of several editors.
    editors: "(eds.)",
    /// Before the editors of the work that contains another one.
    edited_by: "Ed. by",
    /// An edition; `{number}` is its number as the next text writes it.
    edition: "{number} ed.",
    /// The ends of the numbers 1, 2, 3 and of the others, with a space between two.
    ordinals: "st nd rd th",
    /// A volume of a book; `{number}` is its number.
    volume: "Vol. {number}",
    /// A thesis for a doctorate.
    doctoral: "PhD thesis",
    /// A thesis for a master's degree.
    master: "Master's thesis",
    /// A report whose type the entry does not name.
    report: "Tech. rep.",
    /// When a page on the web was read; `{date}` is the day.
    visited: "visited on {date}",
    /// Instead of a year that is not known.
    no_date: "n.d.",
    /// Before the title of an article.
    quote_open: "“",
    /// Behind it.
    quote_close: "”",
    /// The months in short, with a space between two.
    months: "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec",
    /// A day; `{day}`, `{month}` and `{year}` are its parts.
    day: "{day} {month} {year}",
    /// A month; `{month}` and `{year}` are its parts.
    month: "{month} {year}",
}

/// Puts values into a text.
pub(super) fn filled(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let named = values.iter().find_map(|(name, value)| {
            let after = rest[1..].strip_prefix(name)?.strip_prefix('}')?;
            Some((value, after))
        });
        match named {
            Some((value, after)) => {
                out.push_str(value);
                rest = after;
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

impl CitationWords {
    /// The number of an edition as the language writes it.
    pub(super) fn ordinal(&self, number: u32) -> String {
        let ends: Vec<&str> = self.ordinals.split(' ').collect();
        let at = match (number % 10, number % 100) {
            (_, 11..=13) => 3,
            (1, _) => 0,
            (2, _) => 1,
            (3, _) => 2,
            _ => 3,
        };
        let end = ends.get(at).or(ends.last()).copied().unwrap_or_default();
        format!("{number}{end}")
    }

    pub(super) fn date(&self, date: &super::date::EntryDate) -> String {
        let year = date.shown.as_str();
        let Some(month) = date.month else {
            return year.into();
        };
        let at = usize::from(month).saturating_sub(1);
        let month = self.months.split(' ').nth(at).unwrap_or_default();
        match date.day {
            Some(day) => filled(
                &self.day,
                &[("day", &day.to_string()), ("month", month), ("year", year)],
            ),
            None => filled(&self.month, &[("month", month), ("year", year)]),
        }
    }

    /// Pages with the word before them.
    pub(super) fn of_pages(&self, pages: &str) -> String {
        let range = pages.replace("--", "–").replace('-', "–");
        let several = range.contains(['–', ',', '+', ';', '&']);
        let word = if several { &self.pages } else { &self.page };
        if range.starts_with(|c: char| c.is_ascii_digit()) {
            format!("{word} {range}")
        } else {
            // A word such as `S12`, or one that says itself what it is.
            pages.into()
        }
    }
}
