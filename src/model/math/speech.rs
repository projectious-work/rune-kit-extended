//! What a voice says for a formula.

use ratex_parser::ParseNode;

/// A piece of what is said for a formula.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MathSaid {
    /// Letters and numbers as they are.
    Text(String),
    /// A sign, by its command in TeX or as itself, such as `\alpha`, `\leq` or `+`.
    Sign(String),
    /// A word for how the parts belong together.
    Word(MathWord),
    /// A table begins, with this many rows and columns.
    Table {
        /// How many rows.
        rows: usize,
        /// How many columns.
        columns: usize,
    },
}

/// How the parts of a formula belong together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum MathWord {
    /// Before the upper part of a fraction.
    Fraction,
    /// Between the parts of a fraction.
    Over,
    /// After a fraction whose parts are more than one sign.
    EndFraction,
    /// Before what stands under a square root.
    Root,
    /// Before the number of another root.
    RootWithIndex,
    /// Between the number of a root and what stands under it.
    RootOf,
    /// After a root over more than one sign.
    EndRoot,
    /// To the second power.
    Squared,
    /// To the third power.
    Cubed,
    /// Before another exponent.
    Power,
    /// After an exponent of more than one sign.
    EndPower,
    /// Before an index.
    Index,
    /// After an index of more than one sign.
    EndIndex,
    /// Before the lower limit of a sum or an integral.
    From,
    /// Before the upper limit of a sum or an integral.
    To,
    /// Between the limits and what they are for.
    Of,
    /// A prime, as for a derivative.
    Prime,
    /// The next column of a table.
    Column,
    /// The next row of a table.
    Row,
    /// After a table.
    EndTable,
    /// Before what stands over an arrow or a brace.
    Above,
    /// Before what stands under it.
    Below,
}

/// The most pieces that are said; what follows is left out.
const MOST: usize = 2_000;

struct Speaker {
    out: Vec<MathSaid>,
}

/// What is said for a formula.
pub(super) fn said(nodes: &[ParseNode]) -> Vec<MathSaid> {
    let mut speaker = Speaker { out: Vec::new() };
    speaker.all(nodes);
    speaker.out.truncate(MOST);
    speaker.out
}

/// Whether nothing has to say where the part ends.
fn single(node: &ParseNode) -> bool {
    match node {
        ParseNode::OrdGroup { body, .. } | ParseNode::Styling { body, .. } => match body.as_slice()
        {
            [one] => single(one),
            many => many.iter().all(digit),
        },
        ParseNode::Atom { .. }
        | ParseNode::MathOrd { .. }
        | ParseNode::TextOrd { .. }
        | ParseNode::Text { .. } => true,
        _ => false,
    }
}

fn digit(node: &ParseNode) -> bool {
    let number = |text: &str| {
        text.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
    };
    matches!(node, ParseNode::TextOrd { text, .. } if number(text))
}

/// The one sign that a part consists of.
fn sign(node: &ParseNode) -> Option<&str> {
    match node {
        ParseNode::OrdGroup { body, .. } => match body.as_slice() {
            [one] => sign(one),
            _ => None,
        },
        ParseNode::TextOrd { text, .. }
        | ParseNode::MathOrd { text, .. }
        | ParseNode::Atom { text, .. } => Some(text),
        _ => None,
    }
}

impl Speaker {
    fn word(&mut self, word: MathWord) {
        self.out.push(MathSaid::Word(word));
    }

    /// Letters and digits that stand together are one text.
    fn text(&mut self, text: &str) {
        match self.out.last_mut() {
            Some(MathSaid::Text(before))
                if before.ends_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ','))
                    && text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',')) =>
            {
                before.push_str(text);
            }
            _ => self.out.push(MathSaid::Text(text.to_owned())),
        }
    }

    fn sign(&mut self, text: &str) {
        let plain = text.chars().all(char::is_alphanumeric) || matches!(text, "." | ",");
        if plain {
            self.text(text);
        } else {
            self.out.push(MathSaid::Sign(text.to_owned()));
        }
    }

    /// A delimiter; a point stands for none.
    fn fence(&mut self, delimiter: &str) {
        if !matches!(delimiter, "." | "") {
            self.sign(delimiter);
        }
    }

    fn all(&mut self, nodes: &[ParseNode]) {
        for node in nodes {
            if self.out.len() >= MOST {
                return;
            }
            self.node(node);
        }
    }

    /// Words as they are written, as in `\text{…}`.
    fn words(&mut self, nodes: &[ParseNode]) {
        let mut text = String::new();
        for node in nodes {
            match node {
                ParseNode::TextOrd { text: t, .. }
                | ParseNode::MathOrd { text: t, .. }
                | ParseNode::Atom { text: t, .. } => text.push_str(t.trim_start_matches('\\')),
                ParseNode::SpacingNode { .. } => text.push(' '),
                ParseNode::OrdGroup { body, .. } if body.iter().all(|n| sign(n).is_some()) => {
                    body.iter().filter_map(sign).for_each(|s| text.push_str(s));
                }
                other => {
                    if !text.trim().is_empty() {
                        self.out.push(MathSaid::Text(text.trim().to_owned()));
                    }
                    text.clear();
                    self.node(other);
                }
            }
        }
        if !text.trim().is_empty() {
            self.out.push(MathSaid::Text(text.trim().to_owned()));
        }
    }

    fn part(&mut self, before: MathWord, part: &ParseNode, after: MathWord) {
        self.word(before);
        self.node(part);
        if !single(part) {
            self.word(after);
        }
    }

    fn scripts(
        &mut self,
        base: Option<&ParseNode>,
        sup: Option<&ParseNode>,
        sub: Option<&ParseNode>,
    ) {
        if let Some(base) = base {
            self.node(base);
        }
        let limits = matches!(
            base,
            Some(ParseNode::Op { .. } | ParseNode::OperatorName { .. })
        );
        if let (true, Some(sub)) = (limits, sub) {
            self.word(MathWord::From);
            self.node(sub);
            if let Some(sup) = sup {
                self.word(MathWord::To);
                self.node(sup);
            }
            self.word(MathWord::Of);
            return;
        }
        if let Some(ParseNode::HorizBrace { is_over, .. }) = base {
            let word = if *is_over {
                MathWord::Above
            } else {
                MathWord::Below
            };
            for part in [sup, sub].into_iter().flatten() {
                self.word(word);
                self.node(part);
            }
            return;
        }
        if let Some(sub) = sub {
            self.part(MathWord::Index, sub, MathWord::EndIndex);
        }
        let Some(sup) = sup else { return };
        let primes = match sup {
            ParseNode::OrdGroup { body, .. } => body.as_slice(),
            one => std::slice::from_ref(one),
        };
        let prime = |node: &&ParseNode| sign(node) == Some("\\prime");
        let count = primes.iter().take_while(prime).count();
        if count > 0 {
            (0..count).for_each(|_| self.word(MathWord::Prime));
            if let rest @ [_, ..] = &primes[count..] {
                self.word(MathWord::Power);
                self.all(rest);
                self.word(MathWord::EndPower);
            }
            return;
        }
        match sign(sup) {
            Some("2") => self.word(MathWord::Squared),
            Some("3") => self.word(MathWord::Cubed),
            _ => self.part(MathWord::Power, sup, MathWord::EndPower),
        }
    }

    fn table(&mut self, body: &[Vec<ParseNode>]) {
        let columns = body.iter().map(Vec::len).max().unwrap_or(0);
        self.out.push(MathSaid::Table {
            rows: body.len(),
            columns,
        });
        for (at, row) in body.iter().enumerate() {
            if at > 0 {
                self.word(MathWord::Row);
            }
            for (at, cell) in row.iter().enumerate() {
                if at > 0 {
                    self.word(MathWord::Column);
                }
                self.node(cell);
            }
        }
        self.word(MathWord::EndTable);
    }

    fn node(&mut self, node: &ParseNode) {
        match node {
            ParseNode::Atom { text, .. }
            | ParseNode::MathOrd { text, .. }
            | ParseNode::TextOrd { text, .. }
            | ParseNode::OpToken { text, .. }
            | ParseNode::AccentToken { text, .. } => self.sign(text),
            ParseNode::Raw { string, .. } => self.sign(string),
            ParseNode::Verb { body, .. } => self.text(body),
            ParseNode::Url { url, .. } => self.text(url),
            ParseNode::SupSub { base, sup, sub, .. } => {
                self.scripts(base.as_deref(), sup.as_deref(), sub.as_deref());
            }
            ParseNode::GenFrac {
                numer,
                denom,
                left_delim,
                right_delim,
                ..
            } => {
                self.fence(left_delim.as_deref().unwrap_or("."));
                self.word(MathWord::Fraction);
                self.node(numer);
                self.word(MathWord::Over);
                self.node(denom);
                if !(single(numer) && single(denom)) {
                    self.word(MathWord::EndFraction);
                }
                self.fence(right_delim.as_deref().unwrap_or("."));
            }
            ParseNode::Sqrt { body, index, .. } => {
                if let Some(index) = index {
                    self.word(MathWord::RootWithIndex);
                    self.node(index);
                    self.part(MathWord::RootOf, body, MathWord::EndRoot);
                } else {
                    self.part(MathWord::Root, body, MathWord::EndRoot);
                }
            }
            ParseNode::Accent { label, base, .. } | ParseNode::AccentUnder { label, base, .. } => {
                self.node(base);
                self.sign(label);
            }
            ParseNode::Op { name, body, .. } => {
                if let Some(name) = name {
                    self.sign(name);
                }
                self.all(body.as_deref().unwrap_or_default());
            }
            ParseNode::OperatorName { body, .. } | ParseNode::Text { body, .. } => self.words(body),
            ParseNode::LeftRight {
                body, left, right, ..
            } => {
                self.fence(left);
                self.all(body);
                self.fence(right);
            }
            ParseNode::DelimSizing { delim, .. } | ParseNode::Middle { delim, .. } => {
                self.fence(delim);
            }
            ParseNode::Array { body, .. } => self.table(body),
            ParseNode::XArrow {
                label, body, below, ..
            } => {
                self.sign(label);
                if !matches!(&**body, ParseNode::OrdGroup { body, .. } if body.is_empty()) {
                    self.word(MathWord::Above);
                    self.node(body);
                }
                if let Some(below) = below {
                    self.word(MathWord::Below);
                    self.node(below);
                }
            }
            ParseNode::Tag { body, tag, .. } => {
                self.all(body);
                self.words(tag);
            }
            _ => self.wrapped(node),
        }
    }

    /// Parts that only change how something looks: what is in them is said. Spaces, lines and the
    /// invisible say nothing.
    fn wrapped(&mut self, node: &ParseNode) {
        match node {
            ParseNode::OrdGroup { body, .. }
            | ParseNode::Color { body, .. }
            | ParseNode::Styling { body, .. }
            | ParseNode::Sizing { body, .. }
            | ParseNode::MClass { body, .. }
            | ParseNode::Href { body, .. }
            | ParseNode::HBox { body, .. }
            | ParseNode::Pmb { body, .. }
            | ParseNode::Html { body, .. } => self.all(body),
            ParseNode::HtmlMathMl { html, .. } => self.all(html),
            ParseNode::MathChoice { text, .. } => self.all(text),
            ParseNode::Font { body, .. }
            | ParseNode::Overline { body, .. }
            | ParseNode::Underline { body, .. }
            | ParseNode::Smash { body, .. }
            | ParseNode::HorizBrace { base: body, .. }
            | ParseNode::Enclose { body, .. }
            | ParseNode::Lap { body, .. }
            | ParseNode::RaiseBox { body, .. }
            | ParseNode::VCenter { body, .. }
            | ParseNode::CdLabel { label: body, .. }
            | ParseNode::CdLabelParent { fragment: body, .. } => self.node(body),
            _ => {}
        }
    }
}
