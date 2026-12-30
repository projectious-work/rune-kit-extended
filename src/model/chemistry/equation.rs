//! `Equation`: formulas and reactions as mhchem writes them.

use super::letters::{Level, Run, command, minus, partner, runs, sign};
use super::sketch::{Measure, Sketch};
use super::structure::Order;
use super::{ChemistryError, MAX_DEPTH, characters, typeset};

/// The kind of an arrow between the sides of a reaction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArrowKind {
    /// `->`: the reaction goes to the right.
    #[default]
    Forward,
    /// `<-`: it goes to the left.
    Back,
    /// `<->`: two drawings of the same molecule.
    Resonance,
    /// `<-->`: it goes both ways, as two arrows.
    Both,
    /// `<=>`: a balance.
    Balance,
    /// `<=>>`: a balance that lies on the right.
    MostlyForward,
    /// `<<=>`: a balance that lies on the left.
    MostlyBack,
}

/// A part of a formula, from left to right.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Part {
    /// Letters, raised or lowered.
    Text(Run),
    /// The mass number and the atomic number in front of an element.
    Before {
        above: Vec<Run>,
        below: Vec<Run>,
    },
    /// A bond between two letters.
    Bond(Order, bool),
    /// A quotient as an amount.
    Share([String; 2]),
    /// The plus sign between two substances.
    Plus,
    /// Room: between an amount and its substance, or between substances.
    Thin,
    Wide,
    Arrow {
        kind: ArrowKind,
        above: Vec<Part>,
        below: Vec<Part>,
    },
}

/// A formula or a reaction.
///
/// ```
/// use rune_kit_extended::model::chemistry::Equation;
///
/// let burning = Equation::parse("CH4 + 2 O2 -> CO2 + 2 H2O")?;
/// assert_eq!(burning.text(), "CH₄ + 2 O₂ → CO₂ + 2 H₂O");
/// # Ok::<(), rune_kit_extended::model::chemistry::ChemistryError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Equation {
    pub(super) parts: Vec<Part>,
}

impl Equation {
    /// Reads a formula in the notation of the LaTeX package mhchem, without `\ce{}` or with it.
    ///
    /// # Errors
    ///
    /// Any [`ChemistryError`], with the place of the fault in the text.
    pub fn parse(source: &str) -> Result<Equation, ChemistryError> {
        let letters = characters(source)?;
        let start = letters.iter().position(|c| !c.is_whitespace()).unwrap_or(0);
        let mut end = letters.len();
        while end > start && letters[end - 1].is_whitespace() {
            end -= 1;
        }
        let head: Vec<char> = r"\ce{".chars().collect();
        let mut from = start;
        if letters[start..].starts_with(&head) && partner(&letters, start + 3)? == end - 1 {
            from = start + head.len();
            end -= 1;
        }
        let parts = Reader::read(&letters, from, end, 0)?;
        if parts.is_empty() {
            return Err(ChemistryError::Empty);
        }
        Ok(Equation { parts })
    }

    /// The formula in one line of plain text, with raised and lowered digits where Unicode has
    /// them.
    pub fn text(&self) -> String {
        typeset::text(&self.parts)
    }

    /// The drawing in one line, with letters of `size` points.
    pub fn sketch(&self, size: f32, measure: Measure<'_>) -> Sketch {
        typeset::draw(&self.parts, size, measure)
    }

    /// The drawing in as many lines as it needs to stay below `width` points: a line ends before
    /// an arrow or a plus sign.
    pub fn sketch_within(&self, width: f32, size: f32, measure: Measure<'_>) -> Sketch {
        typeset::draw_within(&self.parts, width, size, measure)
    }
}

struct Reader<'a> {
    letters: &'a [char],
    next: usize,
    end: usize,
    parts: Vec<Part>,
    /// Whether a substance begins here, so that a number is its amount.
    fresh: bool,
    depth: usize,
}

const ARROWS: [(&str, ArrowKind); 7] = [
    ("<<=>", ArrowKind::MostlyBack),
    ("<=>>", ArrowKind::MostlyForward),
    ("<-->", ArrowKind::Both),
    ("<=>", ArrowKind::Balance),
    ("<->", ArrowKind::Resonance),
    ("->", ArrowKind::Forward),
    ("<-", ArrowKind::Back),
];

impl Reader<'_> {
    fn read(
        letters: &[char],
        from: usize,
        end: usize,
        depth: usize,
    ) -> Result<Vec<Part>, ChemistryError> {
        if depth > MAX_DEPTH {
            return Err(ChemistryError::TooLarge { limit: "levels" });
        }
        let mut reader = Reader {
            letters,
            next: from,
            end,
            parts: Vec::new(),
            fresh: true,
            depth,
        };
        while reader.next < end {
            reader.step()?;
        }
        // Room at the end would only move what follows.
        while matches!(reader.parts.last(), Some(Part::Thin | Part::Wide)) {
            reader.parts.pop();
        }
        Ok(reader.parts)
    }

    fn at(&self, ahead: usize) -> Option<char> {
        let at = self.next + ahead;
        (at < self.end).then(|| self.letters[at])
    }

    fn begins(&self, text: &str) -> bool {
        text.chars().enumerate().all(|(i, c)| self.at(i) == Some(c))
    }

    fn blank(&self, ahead: usize) -> bool {
        self.at(ahead).is_none_or(char::is_whitespace)
    }

    fn push(&mut self, text: &str, level: Level) {
        if text.is_empty() {
            return;
        }
        if let Some(Part::Text(last)) = self.parts.last_mut() {
            if last.level == level && !last.italic {
                last.text.push_str(text);
                return;
            }
        }
        self.parts.push(Part::Text(Run::new(text, level)));
    }

    /// Whether the last part is something that a number, a charge or a bond can belong to.
    fn follows(&self) -> bool {
        matches!(self.parts.last(), Some(Part::Text(_))) && !self.fresh
    }

    fn step(&mut self) -> Result<(), ChemistryError> {
        let Some(c) = self.at(0) else {
            return Ok(());
        };
        if c.is_whitespace() {
            self.space();
            return Ok(());
        }
        if self.arrow()? {
            return Ok(());
        }
        if self.fresh && self.amount() {
            return Ok(());
        }
        match c {
            '^' | '_' => self.script(c)?,
            '0'..='9' => {
                let number = self.digits();
                let level = if self.follows() {
                    Level::Below
                } else {
                    Level::Line
                };
                self.push(&number, level);
                self.fresh = false;
            }
            '+' | '-' => self.sign(c),
            '=' | '#' => {
                self.next += 1;
                let order = if c == '=' {
                    Order::Double
                } else {
                    Order::Triple
                };
                self.parts.push(Part::Bond(order, false));
            }
            '*' | '.' => {
                self.next += 1;
                // The water in a crystal is counted anew.
                self.parts
                    .push(Part::Text(Run::new("\u{2009}·\u{2009}", Level::Line)));
                self.fresh = true;
            }
            '(' if self.state() => {}
            '{' => {
                let end = partner(self.letters, self.next)?;
                self.braces(end)?;
            }
            '$' => self.math()?,
            '\\' => self.named()?,
            '}' => return Err(ChemistryError::Bracket { index: self.next }),
            c => {
                self.next += 1;
                self.push(&c.to_string(), Level::Line);
                self.fresh = false;
            }
        }
        Ok(())
    }

    /// Blanks end a substance; a sign that stands alone between them has a meaning of its own.
    fn space(&mut self) {
        while self.at(0).is_some_and(char::is_whitespace) {
            self.next += 1;
        }
        let Some(c) = self.at(0) else {
            return;
        };
        let alone = self.blank(1);
        let sign = match c {
            'v' if alone => "↓",
            '^' if alone => "↑",
            '+' if alone => {
                self.next += 1;
                self.parts.push(Part::Plus);
                self.fresh = true;
                return;
            }
            '.' | '*' if alone => {
                self.next += 1;
                self.parts
                    .push(Part::Text(Run::new("\u{2009}·\u{2009}", Level::Line)));
                self.fresh = true;
                while self.at(0).is_some_and(char::is_whitespace) {
                    self.next += 1;
                }
                return;
            }
            _ => {
                let open = matches!(
                    self.parts.last(),
                    None | Some(Part::Plus | Part::Arrow { .. } | Part::Thin)
                );
                if !open {
                    self.parts.push(Part::Wide);
                }
                self.fresh = true;
                return;
            }
        };
        self.next += 1;
        self.parts.push(Part::Thin);
        self.push(sign, Level::Line);
        self.fresh = false;
    }

    fn digits(&mut self) -> String {
        let mut out = String::new();
        while let Some(c) = self.at(0) {
            let point = matches!(c, '.' | ',') && self.at(1).is_some_and(|d| d.is_ascii_digit());
            if !c.is_ascii_digit() && !(point && !out.is_empty() && !out.contains(['.', ','])) {
                break;
            }
            out.push(c);
            self.next += 1;
        }
        out
    }

    /// An amount in front of a substance: `2`, `0.5`, `1/2` or `(1/2)`.
    fn amount(&mut self) -> bool {
        let start = self.next;
        let bracket = self.at(0) == Some('(');
        if bracket {
            self.next += 1;
        }
        let whole = self.digits();
        if whole.is_empty() {
            self.next = start;
            return false;
        }
        let mut below = String::new();
        if self.at(0) == Some('/') {
            self.next += 1;
            below = self.digits();
        }
        let closed = !bracket || self.at(0) == Some(')');
        if !closed || (below.is_empty() && (bracket || self.next > start + whole.len())) {
            self.next = start;
            return false;
        }
        if bracket {
            self.next += 1;
        }
        if below.is_empty() {
            self.parts.push(Part::Text(Run::new(whole, Level::Line)));
        } else {
            self.parts.push(Part::Share([whole, below]));
        }
        while self.at(0).is_some_and(char::is_whitespace) {
            self.next += 1;
        }
        self.parts.push(Part::Thin);
        self.fresh = self.at(0) == Some('^') && !self.blank(1);
        true
    }

    /// The text behind `^` or `_`: a group, or a number with its sign.
    fn script(&mut self, c: char) -> Result<(), ChemistryError> {
        let level = if c == '^' { Level::Above } else { Level::Below };
        // In front of an element it says the mass and the number of protons.
        if !self.follows() {
            let mut before = [Vec::new(), Vec::new()];
            while let Some(c @ ('^' | '_')) = self.at(0) {
                before[usize::from(c == '_')] = self.group()?;
            }
            let [above, below] = before;
            self.parts.push(Part::Before { above, below });
            self.fresh = false;
            return Ok(());
        }
        for mut run in self.group()? {
            run.level = level;
            if run.italic {
                self.parts.push(Part::Text(run));
            } else {
                self.push(&run.text, level);
            }
        }
        Ok(())
    }

    fn group(&mut self) -> Result<Vec<Run>, ChemistryError> {
        self.next += 1;
        let index = self.next;
        let radical = |text: &str| minus(text).replace('.', "•").replace('*', "∗");
        match self.at(0) {
            Some('{') => {
                let end = partner(self.letters, self.next)?;
                let mut inside = runs(self.letters, self.next + 1, end)?;
                self.next = end + 1;
                for run in &mut inside {
                    run.text = radical(&run.text);
                }
                Ok(inside)
            }
            Some('$') => {
                let end = self.closing()?;
                let inside = runs(self.letters, self.next, end + 1)?;
                self.next = end + 1;
                Ok(inside)
            }
            Some('\\') => {
                let (name, end) = command(self.letters, self.next + 1);
                let sign = sign(&name).ok_or(ChemistryError::Unsupported { index })?;
                self.next = end;
                Ok(vec![Run::new(sign, Level::Line)])
            }
            Some(_) => {
                let mut text = self.digits();
                // A sign belongs to the charge unless a letter follows, as in \eta^5-C5H5.
                while let Some(c @ ('+' | '-' | '.' | '*')) = self.at(0) {
                    if self.at(1).is_some_and(char::is_alphanumeric) && !text.is_empty() {
                        break;
                    }
                    text.push(c);
                    self.next += 1;
                }
                if text.is_empty() {
                    let c = self.at(0).filter(|c| c.is_alphabetic());
                    text.push(c.ok_or(ChemistryError::Character { index })?);
                    self.next += 1;
                }
                Ok(vec![Run::new(radical(&text), Level::Line)])
            }
            None => Err(ChemistryError::Character { index: index - 1 }),
        }
    }

    /// `+` and `-` behind a substance: a charge at its end, a bond in front of another letter.
    fn sign(&mut self, c: char) {
        let next = self.at(1);
        let letter = next.is_some_and(|n| n.is_alphabetic() || matches!(n, '[' | '(' | '{' | '\\'));
        self.next += 1;
        if !self.follows() {
            self.push(&minus(&c.to_string()), Level::Line);
            return;
        }
        // `next` is now the first character behind the sign.
        if c == '+' || !letter || self.state_length().is_some() {
            self.push(&minus(&c.to_string()), Level::Above);
            return;
        }
        // Behind small letters, as in cis-, it is a hyphen.
        let word = match self.parts.last() {
            Some(Part::Text(run)) => run
                .text
                .chars()
                .rev()
                .take_while(|c| c.is_alphabetic())
                .last()
                .is_some_and(char::is_lowercase),
            _ => false,
        };
        if word || matches!(self.parts.last(), Some(Part::Text(r)) if r.level == Level::Above) {
            self.push("-", Level::Line);
        } else {
            self.parts.push(Part::Bond(Order::Single, false));
        }
    }

    /// How many small letters stand in brackets here, as in `(aq)`.
    fn state_length(&self) -> Option<usize> {
        if self.at(0) != Some('(') {
            return None;
        }
        let mut to = 1;
        while self.at(to).is_some_and(|c| c.is_ascii_lowercase()) {
            to += 1;
        }
        ((2..=5).contains(&to) && self.at(to) == Some(')')).then_some(to)
    }

    /// The state of a substance, close behind it.
    fn state(&mut self) -> bool {
        let Some(to) = self.state_length() else {
            return false;
        };
        let text: String = self.letters[self.next..=self.next + to].iter().collect();
        if self.follows() {
            self.parts.push(Part::Thin);
        }
        self.next += to + 1;
        self.parts.push(Part::Text(Run::new(text, Level::Line)));
        self.fresh = false;
        true
    }

    fn braces(&mut self, end: usize) -> Result<(), ChemistryError> {
        for run in runs(self.letters, self.next + 1, end)? {
            self.parts.push(Part::Text(run));
        }
        self.next = end + 1;
        self.fresh = false;
        Ok(())
    }

    /// The place of the second `$`.
    fn closing(&self) -> Result<usize, ChemistryError> {
        let index = self.next;
        let rest = self.letters[index + 1..self.end]
            .iter()
            .position(|c| *c == '$');
        rest.map(|at| index + 1 + at)
            .ok_or(ChemistryError::Bracket { index })
    }

    fn math(&mut self) -> Result<(), ChemistryError> {
        let end = self.closing()?;
        let inside = runs(self.letters, self.next, end + 1)?;
        let fresh = self.fresh;
        self.parts.extend(inside.into_iter().map(Part::Text));
        self.next = end + 1;
        if fresh && self.blank(0) {
            // A letter in front of a substance is its amount.
            while self.at(0).is_some_and(char::is_whitespace) {
                self.next += 1;
            }
            self.parts.push(Part::Thin);
            return Ok(());
        }
        self.fresh = false;
        Ok(())
    }

    fn named(&mut self) -> Result<(), ChemistryError> {
        let index = self.next;
        let (name, end) = command(self.letters, index + 1);
        self.next = end;
        match &*name {
            "bond" if self.at(0) == Some('{') => {
                let close = partner(self.letters, end)?;
                let kind: String = self.letters[end + 1..close].iter().collect();
                let (order, weak) = match kind.trim() {
                    "-" | "1" => (Order::Single, false),
                    "=" | "2" => (Order::Double, false),
                    "#" | "3" => (Order::Triple, false),
                    "..." | "...." | "~" => (Order::Single, true),
                    _ => return Err(ChemistryError::Unsupported { index }),
                };
                self.next = close + 1;
                self.parts.push(Part::Bond(order, weak));
            }
            "text" | "mathrm" | "textrm" if self.at(0) == Some('{') => {
                let close = partner(self.letters, end)?;
                self.braces(close)?;
            }
            "ce" if self.at(0) == Some('{') => {
                let close = partner(self.letters, end)?;
                let inside = Reader::read(self.letters, end + 1, close, self.depth + 1)?;
                self.parts.extend(inside);
                self.next = close + 1;
                self.fresh = false;
            }
            _ => {
                let sign = sign(&name).ok_or(ChemistryError::Unsupported { index })?;
                self.push(sign, Level::Line);
                self.fresh = false;
            }
        }
        Ok(())
    }

    fn arrow(&mut self) -> Result<bool, ChemistryError> {
        let found = ARROWS.iter().find(|(text, _)| self.begins(text));
        let Some(&(text, kind)) = found else {
            return Ok(false);
        };
        self.next += text.len();
        let mut labels = [Vec::new(), Vec::new()];
        for label in &mut labels {
            if self.at(0) == Some('[') {
                let close = partner(self.letters, self.next)?;
                if close >= self.end {
                    return Err(ChemistryError::Bracket { index: self.next });
                }
                *label = Reader::read(self.letters, self.next + 1, close, self.depth + 1)?;
                self.next = close + 1;
            }
        }
        while matches!(self.parts.last(), Some(Part::Wide)) {
            self.parts.pop();
        }
        let [above, below] = labels;
        self.parts.push(Part::Arrow { kind, above, below });
        self.fresh = true;
        Ok(true)
    }
}
