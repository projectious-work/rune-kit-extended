//! What helps to write formulas and molecules in their three notations (`notation-source`).

use super::elements::NAMES;
use super::{ChemistryError, Equation, Scheme, Structure};
use crate::model::base::aid::{Aid, Entry, Say, hints, word_from};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

const ARROWS: [Entry; 6] = [
    ("->", "a reaction", "-> "),
    (
        "->[…][…]",
        "a reaction, with words above and below the arrow",
        "->[‸][] ",
    ),
    ("<=>", "a balance of both directions", "<=> "),
    ("<=>>", "a balance that lies on the right", "<=>> "),
    ("<<=>", "a balance that lies on the left", "<<=> "),
    ("<->", "two ways to draw the same substance", "<-> "),
];
const STATES: [Entry; 4] = [
    ("(aq)", "dissolved in water", "(aq)"),
    ("(s)", "solid", "(s)"),
    ("(l)", "liquid", "(l)"),
    ("(g)", "a gas", "(g)"),
];
const SIGNS: [Entry; 3] = [
    ("^2+", "a charge", "^{‸}"),
    (
        "_4",
        "how many atoms, where a number alone would not do",
        "_{‸}",
    ),
    ("*", "water within a crystal", " * "),
];
const KNOWN: [Entry; 6] = [
    ("H2O", "water", "H2O"),
    ("CO2", "carbon dioxide", "CO2"),
    ("H2SO4", "sulfuric acid", "H2SO4"),
    ("NH3", "ammonia", "NH3"),
    ("NaCl", "table salt", "NaCl"),
    ("SO4^2-", "sulfate", "SO4^2-"),
];
const SMILES: [Entry; 12] = [
    ("C", "carbon; its hydrogen is not written", "C"),
    ("N", "nitrogen", "N"),
    ("O", "oxygen", "O"),
    ("S", "sulfur", "S"),
    ("Cl", "chlorine", "Cl"),
    ("=", "a double bond", "="),
    ("#", "a triple bond", "#"),
    ("(…)", "a branch", "(‸)"),
    ("c1ccccc1", "a benzene ring", "c1ccccc1"),
    ("C1CCCCC1", "a ring: equal digits close it", "C1CCCCC1"),
    ("[Na+]", "an atom with a charge", "[‸]"),
    (
        "[C@H]",
        "a carbon atom whose neighbors lie in space",
        "[C@H]",
    ),
];
const CHEMFIG: [Entry; 10] = [
    ("-", "a single bond", "-"),
    ("=", "a double bond", "="),
    ("~", "a triple bond", "~"),
    ("-[1]", "a bond at an angle, in steps of 45 degrees", "-[‸]"),
    ("-[:30]", "a bond at an angle in degrees", "-[:‸]"),
    ("(-[2]H)", "a branch", "(-[‸])"),
    ("*6(-=-=-=)", "a ring with 6 corners", "*6(-=-=-=)"),
    (">", "a bond toward the reader", ">"),
    (">:", "a bond away from the reader", ">:"),
    ("H", "an atom", "H"),
];

/// Offers the elements whose symbols begin with the typed letters, each with its number.
fn elements(aid: &mut Aid<'_>) {
    let letters = aid.word(|c| c.is_ascii_alphabetic());
    let word = &aid.before[letters.clone()];
    // The symbol that is being typed begins with the last capital letter.
    let Some(from) = word.rfind(|c: char| c.is_ascii_uppercase()) else {
        return;
    };
    let typed = letters.start + from..letters.end;
    let word = &word[from..];
    for (at, name) in NAMES.split_ascii_whitespace().take(118).enumerate() {
        if name.starts_with(word) && name != word {
            aid.add_said(&typed, name, (at + 1).to_string(), name);
        }
    }
}

impl Equation {
    /// What can stand at the byte `caret` of a formula in the notation of mhchem, which may have
    /// mistakes. `say` gives the details in the language of the user, such as
    /// [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let here = aid.here();
        let line = aid.line();
        elements(&mut aid);
        let last = line.trim_end();
        let begins = last.is_empty() || last.ends_with(['+', '>', '{']) || last.ends_with("->");
        if line.ends_with(' ') && !begins || last.ends_with(']') {
            aid.all(&here, &[("+", "one more substance", "+ ")]);
            aid.all_apart(&here, &ARROWS);
            aid.add(&here, "^", "a gas leaves", "^ ");
            aid.add(&here, "v", "a solid falls out", "v ");
        } else if begins {
            aid.all_apart(&here, &KNOWN);
        } else {
            aid.all(&here, &STATES);
            aid.all(&here, &SIGNS);
            aid.all_apart(&here, &ARROWS);
        }
        aid.done()
    }

    /// How a formula in the notation of mhchem is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 8] = [
            ("H2SO4", "numbers stand below by themselves"),
            ("SO4^2-", "a charge"),
            ("2 H2 + O2 -> 2 H2O", "amounts, a plus sign and an arrow"),
            ("<=>", "a balance of both directions"),
            ("->[H2SO4][80 °C]", "words above and below the arrow"),
            ("^{227}_{90}Th+", "mass and number of protons"),
            ("NaCl(aq)", "dissolved in water; also (s), (l), (g)"),
            ("CuSO4 * 5 H2O", "water within a crystal"),
        ];
        hints(&LINES, say)
    }
}

impl Structure {
    /// What can stand at the byte `caret` of a molecule as SMILES, which may have mistakes; as
    /// [`Equation::suggest`] says it for formulas.
    pub fn suggest_smiles(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        smiles(&mut aid);
        aid.done()
    }

    /// How a molecule is written as SMILES, for the help beside it.
    pub fn hints_smiles(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 8] = [
            ("CCO", "atoms in a chain; their hydrogen is not written"),
            ("C=O, C#N", "a double bond and a triple bond"),
            ("CC(C)O", "a branch in brackets"),
            ("C1CCCCC1", "a ring: equal digits close it"),
            ("c1ccccc1", "a benzene ring, in small letters"),
            (
                "[Na+].[Cl-]",
                "atoms with charges; a dot parts two substances",
            ),
            ("[C@@H]", "a carbon atom whose neighbors lie in space"),
            ("F/C=C/F", "on which side of a double bond atoms lie"),
        ];
        hints(&LINES, say)
    }

    /// What can stand at the byte `caret` of a molecule in the notation of chemfig, which may have
    /// mistakes; as [`Equation::suggest`] says it for formulas.
    pub fn suggest_chemfig(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let here = aid.here();
        elements(&mut aid);
        if let Some((_, own)) = aid
            .before
            .rsplit_once('[')
            .filter(|(_, o)| !o.contains(']'))
        {
            if own.is_empty() {
                const ANGLES: [Entry; 4] = [
                    ("0", "to the right", "0"),
                    ("2", "upward", "2"),
                    ("4", "to the left", "4"),
                    ("6", "downward", "6"),
                ];
                aid.all(&here, &ANGLES);
            }
            return aid.done();
        }
        aid.all(&here, &CHEMFIG);
        aid.done()
    }

    /// How a molecule is written in the notation of chemfig, for the help beside it.
    pub fn hints_chemfig(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 7] = [
            ("H-O-H", "atoms with bonds between them"),
            ("-, =, ~", "a single, a double and a triple bond"),
            (
                "-[2]H",
                "an angle in steps of 45 degrees: 0 right, 2 up, 4 left, 6 down",
            ),
            ("-[:30]", "a bond at an angle in degrees"),
            ("C(-[2]H)(-[6]H)", "branches in brackets"),
            ("*6(-=-=-=)", "a ring with 6 corners and its bonds"),
            (">, >:", "bonds toward the reader and away from the reader"),
        ];
        hints(&LINES, say)
    }
}

fn smiles(aid: &mut Aid<'_>) {
    let here = aid.here();
    if let Some((_, own)) = aid
        .before
        .rsplit_once('[')
        .filter(|(_, o)| !o.contains(']'))
    {
        if own.is_empty() {
            for name in ["Na+", "Cl-", "NH4+", "O-", "C@H", "C@@H", "nH"] {
                aid.add_said(&here, name, String::new(), &format!("{name}]"));
            }
        } else {
            elements(aid);
            aid.add(&here, "]", "ends what is open", "]");
        }
        return;
    }
    let typed = aid.word(|c| c == 'C' || c == 'B');
    if typed.len() == 1 && aid.before.ends_with('B') {
        aid.add(&typed, "Br", "bromine", "Br");
    }
    aid.all(&here, &SMILES);
}

impl Scheme {
    /// What can stand at the byte `caret` of a text for [`Scheme::parse`], which may have mistakes; as
    /// [`Equation::suggest`] says it for formulas.
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        const LINES: [Entry; 4] = [
            (
                "CCO \"Name\"",
                "a substance as SMILES, with its name",
                "‸ \"\"\n",
            ),
            (r"\ce{H2O}", "a substance as a formula", "\\ce{‸}\n"),
            ("->", "an arrow", "->\n"),
            (
                "->[…][…]",
                "a reaction, with words above and below the arrow",
                "->[‸][]\n",
            ),
        ];
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let line = aid.line();
        let start = line.trim_start();
        let here = aid.here();
        if start.is_empty() {
            aid.all(&here, &LINES);
        } else if start.starts_with(r"\ce{") || start.starts_with(['-', '<']) {
            elements(&mut aid);
            if start.starts_with('\\') && !start.contains('}') {
                aid.all(&here, &KNOWN);
            } else if !start.contains('[') {
                aid.all(&here, &[("[…]", "words above the arrow", "[‸]")]);
            }
        } else if start.contains(char::is_whitespace) {
            if !start.contains('"') {
                aid.add(&here, "\"Name\"", "a name below the substance", "\"‸\"");
            }
        } else {
            smiles(&mut aid);
        }
        aid.done()
    }

    /// How a text for [`Scheme::parse`] is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 5] = [
            (
                "CC(=O)O \"Acetic acid\"",
                "a substance as SMILES, with its name; one in each line",
            ),
            (r"\ce{2 H2O}", "a substance as a formula"),
            ("->", "an arrow; also <=> and <->"),
            ("->[H2SO4][80 °C]", "words above and below the arrow"),
            ("# Text", "a remark that is not drawn"),
        ];
        hints(&LINES, say)
    }
}

impl ChemistryError {
    /// The error in words, with the bytes of `text` that it is about. `say` gives the words in the
    /// language of the user.
    pub fn mistake(&self, text: &str, say: Say<'_>) -> SourceMistake {
        let words = match self {
            ChemistryError::Empty => "There is nothing to draw yet.",
            ChemistryError::TooLarge { .. } => "This is too much to draw.",
            ChemistryError::Character { .. } => "This sign cannot stand here.",
            ChemistryError::Bracket { .. } => "To this bracket the other one is missing.",
            ChemistryError::Element { .. } => "There is no element with this symbol.",
            ChemistryError::OpenRing { .. } => {
                "This ring is opened and never closed. Its digit has to stand there twice."
            }
            ChemistryError::Unsupported { .. } => "This is not known here.",
            ChemistryError::Aromatic => {
                "The double bonds of a ring in small letters do not come out even."
            }
        };
        match self.index() {
            Some(index) => {
                let at = text
                    .char_indices()
                    .nth(index)
                    .map_or(text.len(), |(at, _)| at);
                let mut range = word_from(text, at);
                // A single wrong sign or symbol, not all the letters behind it.
                let long = match self {
                    ChemistryError::Unsupported { .. } => range.len(),
                    ChemistryError::Element { .. } => 2,
                    _ => 1,
                };
                range.end = range.end.min(text.ceil_char_boundary(at + long));
                SourceMistake::new(range, say(words))
            }
            None => SourceMistake::anywhere(say(words)),
        }
    }
}
