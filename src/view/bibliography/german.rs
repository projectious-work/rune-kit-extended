//! The German words of labels and lists.

use crate::model::bibliography::CitationWords;

impl CitationWords {
    /// The words in German.
    pub fn german() -> CitationWords {
        CitationWords {
            and: "und".into(),
            others: "u. a.".into(),
            page: "S.".into(),
            pages: "S.".into(),
            inside: "In:".into(),
            editor: "(Hrsg.)".into(),
            editors: "(Hrsg.)".into(),
            edited_by: "Hrsg. von".into(),
            edition: "{number} Aufl.".into(),
            ordinals: ". . . .".into(),
            volume: "Bd. {number}".into(),
            doctoral: "Dissertation".into(),
            master: "Masterarbeit".into(),
            report: "Techn. Ber.".into(),
            visited: "besucht am {date}".into(),
            no_date: "o. J.".into(),
            quote_open: "„".into(),
            quote_close: "“".into(),
            months: "Jan. Feb. März Apr. Mai Juni Juli Aug. Sep. Okt. Nov. Dez.".into(),
            day: "{day}. {month} {year}".into(),
            month: "{month} {year}".into(),
        }
    }
}
