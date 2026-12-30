//! `MathMessages`: what a voice says for formulas, and why a text is none.

use std::collections::HashMap;
use std::sync::LazyLock;

use rune_kit::{Kit, KitExt};

use super::fill;
use crate::model::math::{Formula, MathError, MathErrorKind, MathSaid, MathWord};

mod signs;

use signs::SIGNS;

/// Every text that formulas supply, in English by default. The `Kit` carries it, as it does
/// [`Messages`](super::Messages).
#[derive(Clone, Debug, PartialEq)]
pub struct MathMessages {
    /// The names of the signs.
    pub signs: SignNames,
    /// The name of a formula, for a file of it.
    pub formula: String,
    /// Before the upper part of a fraction.
    pub fraction: String,
    /// Between the parts of a fraction.
    pub over: String,
    /// After a fraction.
    pub end_fraction: String,
    /// Before what stands under a square root.
    pub root: String,
    /// Before the number of another root.
    pub root_with_index: String,
    /// Between the number of a root and what stands under it.
    pub root_of: String,
    /// After a root.
    pub end_root: String,
    /// To the second power.
    pub squared: String,
    /// To the third power.
    pub cubed: String,
    /// Before another exponent.
    pub power: String,
    /// After an exponent.
    pub end_power: String,
    /// Before an index.
    pub index: String,
    /// After an index.
    pub end_index: String,
    /// Before the lower limit of a sum or an integral.
    pub from: String,
    /// Before the upper limit.
    pub to: String,
    /// After the limits.
    pub of: String,
    /// Before what stands under an operator with a name, such as a limit.
    pub under: String,
    /// Between that and what the operator is for.
    pub under_of: String,
    /// A prime, as for a derivative.
    pub prime: String,
    /// The start of a table with `{rows}` and `{columns}`.
    pub table: String,
    /// The next column.
    pub column: String,
    /// The next row.
    pub row: String,
    /// After a table.
    pub end_table: String,
    /// Before a binomial whose parts are more than one sign.
    pub binomial: String,
    /// Between the parts of a binomial.
    pub choose: String,
    /// After a binomial.
    pub end_binomial: String,
    /// Before what a stroke denies.
    pub not: String,
    /// Before the first part of a product of states in quantum physics, `⟨φ|`.
    pub bra: String,
    /// After such a part of more than one sign.
    pub end_bra: String,
    /// Before a state in quantum physics, `|ψ⟩`.
    pub ket: String,
    /// After such a state of more than one sign.
    pub end_ket: String,
    /// Before what has a line over it.
    pub line_over: String,
    /// Before what has a line under it.
    pub line_under: String,
    /// After what has a line over or under it.
    pub end_line: String,
    /// Before what is crossed out.
    pub crossed_out: String,
    /// After what is crossed out.
    pub end_crossed_out: String,
    /// Before what stands over an arrow or a brace.
    pub above: String,
    /// Before what stands under it.
    pub below: String,
    /// There is nothing in the formula.
    pub empty: String,
    /// The formula is longer or larger than one may be, or its parts lie too deep in each other.
    pub too_much: String,
    /// The formula wants to define a command.
    pub definition: String,
    /// The command `{command}` is not known.
    pub unknown_command: String,
    /// A brace or an environment has no partner.
    pub missing_brace: String,
    /// A command stands without what it applies to.
    pub missing_argument: String,
    /// Two exponents or two indices at one place.
    pub double_script: String,
    /// Another mistake.
    pub syntax: String,
}

/// The language of the names of signs. The names themselves come with the library.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SignNames {
    /// English names.
    #[default]
    English,
    /// German names.
    German,
}

/// Where the names of a sign stand in the table.
static PLACES: LazyLock<HashMap<&'static str, usize>> = LazyLock::new(|| {
    let rows = SIGNS.iter().enumerate();
    rows.flat_map(|(at, (signs, ..))| signs.split(' ').map(move |sign| (sign, at)))
        .collect()
});

impl SignNames {
    /// The name of a sign, which its command such as `\alpha` or the sign itself stands for.
    pub fn name(self, sign: &str) -> Option<&'static str> {
        let (_, english, german) = SIGNS.get(*PLACES.get(sign)?)?;
        Some(match self {
            SignNames::English => english,
            SignNames::German => german,
        })
    }
}

impl MathMessages {
    /// The same texts in German.
    pub fn german() -> MathMessages {
        MathMessages {
            signs: SignNames::German,
            formula: "Formel".into(),
            fraction: "Bruch".into(),
            over: "durch".into(),
            end_fraction: "Ende Bruch".into(),
            root: "Wurzel aus".into(),
            root_with_index: "Wurzel mit Exponent".into(),
            root_of: "aus".into(),
            end_root: "Ende Wurzel".into(),
            squared: "Quadrat".into(),
            cubed: "hoch drei".into(),
            power: "hoch".into(),
            end_power: "Ende Exponent".into(),
            index: "Index".into(),
            end_index: "Ende Index".into(),
            from: "von".into(),
            to: "bis".into(),
            of: "über".into(),
            under: "für".into(),
            under_of: "von".into(),
            prime: "Strich".into(),
            table: "Tabelle, Zeilen: {rows}, Spalten: {columns}:".into(),
            column: ",".into(),
            row: "; nächste Zeile:".into(),
            end_table: "Ende Tabelle".into(),
            binomial: "Binomial".into(),
            choose: "über".into(),
            end_binomial: "Ende Binomial".into(),
            not: "nicht".into(),
            bra: "Bra".into(),
            end_bra: "Ende Bra".into(),
            ket: "Ket".into(),
            end_ket: "Ende Ket".into(),
            line_over: "Strich über".into(),
            line_under: "Strich unter".into(),
            end_line: "Ende Strich".into(),
            crossed_out: "durchgestrichen".into(),
            end_crossed_out: "Ende durchgestrichen".into(),
            above: "darüber".into(),
            below: "darunter".into(),
            empty: "Hier steht noch keine Formel.".into(),
            too_much: "Die Formel ist zu groß.".into(),
            definition: "{command} geht hier nicht: Eine Formel kann keine Befehle festlegen."
                .into(),
            unknown_command: "Den Befehl {command} gibt es nicht.".into(),
            missing_brace: "Zu einer Klammer fehlt die andere.".into(),
            missing_argument: "Hier fehlt, worauf sich der Befehl bezieht.".into(),
            double_script: "Hier stehen zwei Exponenten oder zwei Indizes. Klammern Sie mit { }."
                .into(),
            syntax: "Diese Formel lässt sich nicht lesen.".into(),
        }
    }

    /// What a voice says for a formula.
    pub fn say(&self, formula: &Formula) -> String {
        let mut out = String::new();
        for said in formula.said() {
            let table;
            let piece = match said {
                MathSaid::Text(text) => text.as_str(),
                MathSaid::Sign(sign) => self.sign(sign),
                MathSaid::Word(word) => self.word(*word),
                MathSaid::Table { rows, columns } => {
                    let (rows, columns) = (rows.to_string(), columns.to_string());
                    table = fill(&self.table, &[("rows", &rows), ("columns", &columns)]);
                    &table
                }
            };
            if !out.is_empty() && !piece.starts_with([',', ';']) {
                out.push(' ');
            }
            out.push_str(piece);
        }
        out
    }

    /// The name of a sign, or its command without the backslash where it has none.
    pub fn sign<'a>(&self, sign: &'a str) -> &'a str {
        let own = || sign.trim_start_matches(['\\', '@']);
        // The reader writes an own form of some commands with an `@`.
        let plain = || self.signs.name(&sign.replacen('@', "", 1));
        let name = self.signs.name(sign).or_else(plain);
        name.unwrap_or_else(own)
    }

    fn word(&self, word: MathWord) -> &str {
        match word {
            MathWord::Fraction => &self.fraction,
            MathWord::Over => &self.over,
            MathWord::EndFraction => &self.end_fraction,
            MathWord::Root => &self.root,
            MathWord::RootWithIndex => &self.root_with_index,
            MathWord::RootOf => &self.root_of,
            MathWord::EndRoot => &self.end_root,
            MathWord::Squared => &self.squared,
            MathWord::Cubed => &self.cubed,
            MathWord::Power => &self.power,
            MathWord::EndPower => &self.end_power,
            MathWord::Index => &self.index,
            MathWord::EndIndex => &self.end_index,
            MathWord::From => &self.from,
            MathWord::To => &self.to,
            MathWord::Of => &self.of,
            MathWord::For => &self.under,
            MathWord::ForOf => &self.under_of,
            MathWord::Prime => &self.prime,
            MathWord::Column => &self.column,
            MathWord::Row => &self.row,
            MathWord::EndTable => &self.end_table,
            MathWord::Binomial => &self.binomial,
            MathWord::Choose => &self.choose,
            MathWord::EndBinomial => &self.end_binomial,
            MathWord::Not => &self.not,
            MathWord::Bra => &self.bra,
            MathWord::EndBra => &self.end_bra,
            MathWord::Ket => &self.ket,
            MathWord::EndKet => &self.end_ket,
            MathWord::LineOver => &self.line_over,
            MathWord::LineUnder => &self.line_under,
            MathWord::EndLine => &self.end_line,
            MathWord::CrossedOut => &self.crossed_out,
            MathWord::EndCrossedOut => &self.end_crossed_out,
            MathWord::Above => &self.above,
            MathWord::Below => &self.below,
        }
    }

    /// Why a text is no formula, for the user who writes it.
    pub fn fault(&self, error: &MathError) -> String {
        let text = match error.kind() {
            MathErrorKind::Empty => &self.empty,
            MathErrorKind::TooLong | MathErrorKind::TooDeep | MathErrorKind::TooLarge => {
                &self.too_much
            }
            MathErrorKind::Definition => &self.definition,
            MathErrorKind::UnknownCommand if error.command().is_some() => &self.unknown_command,
            MathErrorKind::MissingBrace => &self.missing_brace,
            MathErrorKind::MissingArgument => &self.missing_argument,
            MathErrorKind::DoubleScript => &self.double_script,
            MathErrorKind::UnknownCommand | MathErrorKind::Syntax => &self.syntax,
        };
        fill(text, &[("command", error.command().unwrap_or_default())])
    }
}

impl Default for MathMessages {
    fn default() -> MathMessages {
        MathMessages {
            signs: SignNames::English,
            formula: "Formula".into(),
            fraction: "fraction".into(),
            over: "over".into(),
            end_fraction: "end fraction".into(),
            root: "square root of".into(),
            root_with_index: "root with index".into(),
            root_of: "of".into(),
            end_root: "end root".into(),
            squared: "squared".into(),
            cubed: "cubed".into(),
            power: "to the power of".into(),
            end_power: "end power".into(),
            index: "sub".into(),
            end_index: "end sub".into(),
            from: "from".into(),
            to: "to".into(),
            of: "of".into(),
            under: "for".into(),
            under_of: "of".into(),
            prime: "prime".into(),
            table: "table, rows: {rows}, columns: {columns}:".into(),
            column: ",".into(),
            row: "; next row:".into(),
            end_table: "end table".into(),
            binomial: "binomial".into(),
            choose: "choose".into(),
            end_binomial: "end binomial".into(),
            not: "not".into(),
            bra: "bra".into(),
            end_bra: "end bra".into(),
            ket: "ket".into(),
            end_ket: "end ket".into(),
            line_over: "line over".into(),
            line_under: "line under".into(),
            end_line: "end line".into(),
            crossed_out: "crossed out".into(),
            end_crossed_out: "end crossed out".into(),
            above: "above it".into(),
            below: "below it".into(),
            empty: "There is no formula yet.".into(),
            too_much: "The formula is too large.".into(),
            definition: "{command} does not work here: a formula cannot define commands.".into(),
            unknown_command: "There is no command {command}.".into(),
            missing_brace: "A brace has no partner.".into(),
            missing_argument: "What the command applies to is missing here.".into(),
            double_script: "There are two exponents or two indices here. Group them with { }."
                .into(),
            syntax: "This formula cannot be read.".into(),
        }
    }
}

impl KitExt for MathMessages {
    fn derive(_: &Kit) -> MathMessages {
        MathMessages::default()
    }
}
