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
    /// Before what stands under an operator with a name, such as a limit or a maximum.
    For,
    /// Between that and what the operator is for.
    ForOf,
    /// A prime, as for a derivative.
    Prime,
    /// The next column of a table.
    Column,
    /// The next row of a table.
    Row,
    /// After a table.
    EndTable,
    /// Before a binomial whose parts are more than one sign.
    Binomial,
    /// Between the parts of a binomial.
    Choose,
    /// After a binomial whose parts are more than one sign.
    EndBinomial,
    /// Before what a stroke through the next sign denies, if it has no name of its own.
    Not,
    /// Before the first part of a product of states in quantum physics, `⟨φ|`.
    Bra,
    /// After such a part of more than one sign.
    EndBra,
    /// Before a state in quantum physics, `|ψ⟩`.
    Ket,
    /// After such a state of more than one sign.
    EndKet,
    /// Before what has a line over it.
    LineOver,
    /// Before what has a line under it.
    LineUnder,
    /// After such a part of more than one sign.
    EndLine,
    /// Before what is crossed out.
    CrossedOut,
    /// After such a part of more than one sign.
    EndCrossedOut,
    /// Before what stands over an arrow or a brace.
    Above,
    /// Before what stands under it.
    Below,
}

/// Letters with each accent of text: the accent, then pairs of a letter without and with it.
const ACCENTS: [(&str, char, &str); 8] = [
    ("\\\"", '\u{308}', "aäeëiïoöuüyÿAÄEËIÏOÖUÜ"),
    ("\\'", '\u{301}', "aáeéiíoóuúyýcćnńsśzźAÁEÉIÍOÓUÚYÝCĆNŃSŚZŹ"),
    ("\\`", '\u{300}', "aàeèiìoòuùAÀEÈIÌOÒUÙ"),
    ("\\^", '\u{302}', "aâeêiîoôuûAÂEÊIÎOÔUÛ"),
    ("\\~", '\u{303}', "aãnñoõAÃNÑOÕ"),
    ("\\r", '\u{30a}', "aåuůAÅUŮ"),
    ("\\v", '\u{30c}', "cčsšzžrřeěnňCČSŠZŽRŘEĚNŇ"),
    ("\\c", '\u{327}', "cçsşCÇSŞ"),
];

/// A letter of a text with its accent, or none for something else.
fn accented(node: &ParseNode) -> Option<String> {
    let ParseNode::Accent { label, base, .. } = node else {
        return None;
    };
    let base = sign(base)?;
    let (_, mark, pairs) = ACCENTS.iter().find(|(accent, ..)| accent == label)?;
    let mut letters = pairs.chars();
    while let (Some(plain), Some(whole)) = (letters.next(), letters.next()) {
        if base.chars().eq([plain]) {
            return Some(whole.to_string());
        }
    }
    Some(format!("{base}{mark}"))
}

/// The stroke of `\not`, which goes through the sign after it.
const STROKE: &str = "\u{338}";
/// Signs with the sign that the stroke makes of them.
const DENIED: [(&str, &str); 24] = [
    ("=", "\\neq"),
    ("<", "\\nless"),
    ("\\lt", "\\nless"),
    (">", "\\ngtr"),
    ("\\gt", "\\ngtr"),
    ("\\in", "\\notin"),
    ("\\leq", "\\nleq"),
    ("\\le", "\\nleq"),
    ("\\geq", "\\ngeq"),
    ("\\ge", "\\ngeq"),
    ("\\exists", "\\nexists"),
    ("\\mid", "\\nmid"),
    ("\\parallel", "\\nparallel"),
    ("\\subseteq", "\\nsubseteq"),
    ("\\supseteq", "\\nsupseteq"),
    ("\\sim", "\\nsim"),
    ("\\cong", "\\ncong"),
    ("\\prec", "\\nprec"),
    ("\\succ", "\\nsucc"),
    ("\\vdash", "\\nvdash"),
    ("\\vDash", "\\nvDash"),
    ("\\rightarrow", "\\nrightarrow"),
    ("\\leftarrow", "\\nleftarrow"),
    ("\\Rightarrow", "\\nRightarrow"),
];

/// The most pieces that are said; what follows is left out.
const MOST: usize = 2_000;

struct Speaker {
    out: Vec<MathSaid>,
    /// A stroke goes through what comes next.
    denied: bool,
}

/// What is said for a formula.
pub(super) fn said(nodes: &[ParseNode]) -> Vec<MathSaid> {
    let mut speaker = Speaker {
        out: Vec::new(),
        denied: false,
    };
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
        ParseNode::Smash { body, .. } | ParseNode::Font { body, .. } => single(body),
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

/// A sign that may begin, part or end the states of quantum physics.
#[derive(Clone, Copy, PartialEq)]
enum Fence {
    Open,
    Bar,
    Close,
}

fn fence(sign: &str) -> Option<Fence> {
    match sign {
        "\\langle" | "\u{27e8}" => Some(Fence::Open),
        "|" | "\\vert" | "\\lvert" | "\\rvert" => Some(Fence::Bar),
        "\\rangle" | "\u{27e9}" => Some(Fence::Close),
        _ => None,
    }
}

fn fence_of(node: &ParseNode) -> Option<Fence> {
    match node {
        ParseNode::Middle { delim, .. } | ParseNode::DelimSizing { delim, .. } => fence(delim),
        // `|0\rangle^{\otimes n}` raises the bracket.
        ParseNode::SupSub {
            base: Some(base), ..
        } => fence(sign(base)?),
        _ => fence(sign(node)?),
    }
}

/// The place of the next such sign, which has to be `wanted` and to have something before it.
fn until(nodes: &[ParseNode], wanted: Fence) -> Option<usize> {
    let (at, found) = (nodes.iter().enumerate()).find_map(|(at, n)| Some((at, fence_of(n)?)))?;
    (found == wanted && at > 0).then_some(at)
}

impl Speaker {
    fn push(&mut self, said: MathSaid) {
        if std::mem::take(&mut self.denied) {
            self.out.push(MathSaid::Word(MathWord::Not));
        }
        self.out.push(said);
    }

    fn word(&mut self, word: MathWord) {
        self.push(MathSaid::Word(word));
    }

    /// Letters and digits that stand together are one text.
    fn text(&mut self, text: &str) {
        match self.out.last_mut() {
            Some(MathSaid::Text(before))
                if !self.denied
                    && before.ends_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ','))
                    && text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',')) =>
            {
                before.push_str(text);
            }
            _ => self.push(MathSaid::Text(text.to_owned())),
        }
    }

    fn sign(&mut self, text: &str) {
        if text == STROKE {
            self.denied = true;
            return;
        }
        let whole = DENIED.iter().find(|(sign, _)| self.denied && *sign == text);
        if let Some((_, whole)) = whole {
            self.denied = false;
            return self.sign(whole);
        }
        let plain = text.chars().all(char::is_alphanumeric) || matches!(text, "." | ",");
        if plain {
            self.text(text);
        } else {
            self.push(MathSaid::Sign(text.to_owned()));
        }
    }

    /// A delimiter; a point stands for none.
    fn fence(&mut self, delimiter: &str) {
        if !matches!(delimiter, "." | "") {
            self.sign(delimiter);
        }
    }

    fn all(&mut self, mut nodes: &[ParseNode]) {
        // The bar after a bra belongs to it, and may begin a ket as well.
        let mut after_bra = false;
        while let [first, rest @ ..] = nodes {
            if self.out.len() >= MOST {
                return;
            }
            nodes = rest;
            let bra = std::mem::take(&mut after_bra);
            match fence_of(first) {
                Some(Fence::Open) if let Some(end) = until(rest, Fence::Bar) => {
                    self.state(MathWord::Bra, &rest[..end], MathWord::EndBra);
                    // A bar with an index only ends the bra.
                    after_bra = !self.raised(&rest[end]);
                    nodes = &rest[end + usize::from(!after_bra)..];
                }
                // `\braket{0|1}` has both parts in one group.
                Some(Fence::Open)
                    if let [ParseNode::OrdGroup { body, .. }, close, ..] = rest
                        && fence_of(close) == Some(Fence::Close)
                        && self.states("\\langle", body, "\\rangle") =>
                {
                    self.raised(close);
                    nodes = &rest[2..];
                }
                Some(Fence::Bar) if let Some(end) = until(rest, Fence::Close) => {
                    self.state(MathWord::Ket, &rest[..end], MathWord::EndKet);
                    self.raised(&rest[end]);
                    nodes = &rest[end + 1..];
                }
                Some(Fence::Bar) if bra => {}
                _ => self.node(first),
            }
        }
    }

    /// Says what stands above and below a sign, without the sign. `false` if that is nothing.
    fn raised(&mut self, node: &ParseNode) -> bool {
        let ParseNode::SupSub { sup, sub, .. } = node else {
            return false;
        };
        self.scripts(None, sup.as_deref(), sub.as_deref());
        true
    }

    /// A state of quantum physics.
    fn state(&mut self, before: MathWord, nodes: &[ParseNode], after: MathWord) {
        self.word(before);
        self.all(nodes);
        let short = match nodes {
            [one] => single(one),
            many => many.iter().all(digit),
        };
        if !short {
            self.word(after);
        }
    }

    /// Parts between brackets that grow with them. `false` if they are no states.
    fn states(&mut self, left: &str, body: &[ParseNode], right: &str) -> bool {
        let bars: Vec<usize> = (body.iter().enumerate())
            .filter(|(_, node)| fence_of(node) == Some(Fence::Bar))
            .map(|(at, _)| at)
            .collect();
        match (fence(left), bars.as_slice(), fence(right)) {
            (Some(Fence::Bar), [], Some(Fence::Close)) => {
                self.state(MathWord::Ket, body, MathWord::EndKet);
            }
            (Some(Fence::Open), [], Some(Fence::Bar)) => {
                self.state(MathWord::Bra, body, MathWord::EndBra);
            }
            (Some(Fence::Open), &[first, .., last], Some(Fence::Close)) => {
                self.state(MathWord::Bra, &body[..first], MathWord::EndBra);
                self.all(&body[first + 1..last]);
                self.state(MathWord::Ket, &body[last + 1..], MathWord::EndKet);
            }
            (Some(Fence::Open), &[bar], Some(Fence::Close)) => {
                self.state(MathWord::Bra, &body[..bar], MathWord::EndBra);
                self.state(MathWord::Ket, &body[bar + 1..], MathWord::EndKet);
            }
            _ => return false,
        }
        true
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
                ParseNode::Accent { .. } if accented(node).is_some() => {
                    text.extend(accented(node));
                }
                other => {
                    if !text.trim().is_empty() {
                        self.push(MathSaid::Text(text.trim().to_owned()));
                    }
                    text.clear();
                    self.node(other);
                }
            }
        }
        if !text.trim().is_empty() {
            self.push(MathSaid::Text(text.trim().to_owned()));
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
        // Something with signs over or under it, and an operator with a name.
        if let Some(ParseNode::Op { name: None, .. } | ParseNode::HorizBrace { .. }) = base {
            for (word, part) in [(MathWord::Above, sup), (MathWord::Below, sub)] {
                if let Some(part) = part {
                    self.word(word);
                    self.node(part);
                }
            }
            return;
        }
        // The base of a logarithm is an index, what stands under a limit is not.
        let under = matches!(
            base,
            Some(
                ParseNode::Op { symbol: true, .. }
                    | ParseNode::Op { limits: true, .. }
                    | ParseNode::OperatorName { .. }
            )
        );
        if let (true, Some(sub), None) = (under, sub, sup) {
            self.word(MathWord::For);
            self.node(sub);
            self.word(MathWord::ForOf);
            return;
        }
        if let (true, Some(sub)) = (under, sub) {
            self.word(MathWord::From);
            self.node(sub);
            if let Some(sup) = sup {
                self.word(MathWord::To);
                self.node(sup);
            }
            self.word(MathWord::Of);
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

    /// Two parts above each other without a line, which between parentheses are a binomial.
    fn stack(&mut self, [upper, lower]: [&ParseNode; 2], fences: [&str; 2]) {
        if fences != ["(", ")"] {
            self.fence(fences[0]);
            self.node(upper);
            self.word(MathWord::Below);
            self.node(lower);
            self.fence(fences[1]);
            return;
        }
        let short = single(upper) && single(lower);
        if !short {
            self.word(MathWord::Binomial);
        }
        self.node(upper);
        self.word(MathWord::Choose);
        self.node(lower);
        if !short {
            self.word(MathWord::EndBinomial);
        }
    }

    fn table(&mut self, body: &[Vec<ParseNode>]) {
        let columns = body.iter().map(Vec::len).max().unwrap_or(0);
        self.push(MathSaid::Table {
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
                has_bar_line: false,
                left_delim,
                right_delim,
                ..
            } => {
                let fences = [left_delim, right_delim].map(|d| d.as_deref().unwrap_or("."));
                self.stack([numer, denom], fences);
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
                if !self.states(left, body, right) {
                    self.fence(left);
                    self.all(body);
                    self.fence(right);
                }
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
            // The second form is one sign where the first one draws it from several.
            ParseNode::HtmlMathMl { mathml, .. } => self.all(mathml),
            ParseNode::MathChoice { text, .. } => self.all(text),
            ParseNode::Overline { body, .. } => {
                self.part(MathWord::LineOver, body, MathWord::EndLine);
            }
            ParseNode::Underline { body, .. } => {
                self.part(MathWord::LineUnder, body, MathWord::EndLine);
            }
            ParseNode::Enclose { label, body, .. }
                if label.contains("cancel") || label == "\\sout" =>
            {
                self.part(MathWord::CrossedOut, body, MathWord::EndCrossedOut);
            }
            ParseNode::Font { body, .. }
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
