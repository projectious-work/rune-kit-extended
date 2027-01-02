//! Patterns for `\pdfmatch`: extended regular expressions after POSIX, matched in linear time.

/// A pattern may not become longer than this when its repetitions are written out.
const MOST_STEPS: usize = 20_000;
const MOST_REPEATS: usize = 255;
const DEEPEST: usize = 100;

#[derive(Clone, Debug)]
enum Part {
    Set(Box<[bool; 256]>),
    Start,
    End,
    /// The edge of a word, or no edge.
    Edge(bool),
    Group(usize, Box<Part>),
    Row(Vec<Part>),
    Either(Vec<Part>),
    Repeat(Box<Part>, usize, Option<usize>),
}

#[derive(Debug)]
enum Step {
    Set(Box<[bool; 256]>),
    Start,
    End,
    Edge(bool),
    Keep(usize),
    /// Goes on at both places; the first one counts more.
    Fork(usize, usize),
    Jump(usize),
    Found,
}

/// Where the whole match and each group begin and end.
pub(crate) type Places = Vec<Option<(usize, usize)>>;

#[derive(Debug)]
pub(crate) struct Regex {
    steps: Vec<Step>,
    groups: usize,
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
    any_case: bool,
    groups: usize,
    depth: usize,
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn class(name: &[u8]) -> Option<fn(u8) -> bool> {
    Some(match name {
        b"alpha" => |b| b.is_ascii_alphabetic(),
        b"digit" => |b| b.is_ascii_digit(),
        b"alnum" => |b| b.is_ascii_alphanumeric(),
        b"upper" => |b| b.is_ascii_uppercase(),
        b"lower" => |b| b.is_ascii_lowercase(),
        b"space" => |b| b.is_ascii_whitespace() || b == 11,
        b"blank" => |b| b == b' ' || b == b'\t',
        b"punct" => |b| b.is_ascii_punctuation(),
        b"print" => |b| b.is_ascii_graphic() || b == b' ',
        b"graph" => |b| b.is_ascii_graphic(),
        b"cntrl" => |b| b.is_ascii_control(),
        b"xdigit" => |b| b.is_ascii_hexdigit(),
        _ => return None,
    })
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    fn eat(&mut self, b: u8) -> bool {
        let found = self.peek() == Some(b);
        self.at += usize::from(found);
        found
    }

    fn set(&self, holds: impl Fn(u8) -> bool, not: bool) -> Part {
        let mut set = Box::new([false; 256]);
        for (b, slot) in (0..=255u8).zip(set.iter_mut()) {
            let found = holds(b)
                || self.any_case
                    && (holds(b.to_ascii_lowercase()) || holds(b.to_ascii_uppercase()));
            *slot = found != not;
        }
        Part::Set(set)
    }

    fn either(&mut self) -> Option<Part> {
        self.depth += 1;
        if self.depth > DEEPEST {
            return None;
        }
        let mut ways = vec![self.row()?];
        while self.eat(b'|') {
            ways.push(self.row()?);
        }
        self.depth -= 1;
        Some(if ways.len() == 1 {
            ways.remove(0)
        } else {
            Part::Either(ways)
        })
    }

    fn row(&mut self) -> Option<Part> {
        let mut row = Vec::new();
        while let Some(b) = self.peek() {
            if b == b'|' || b == b')' && self.depth > 1 {
                break;
            }
            let mut part = self.single()?;
            loop {
                let (least, most) = match self.peek() {
                    Some(b'*') => (0, None),
                    Some(b'+') => (1, None),
                    Some(b'?') => (0, Some(1)),
                    Some(b'{') => {
                        self.at += 1;
                        let bounds = self.bounds()?;
                        part = Part::Repeat(Box::new(part), bounds.0, bounds.1);
                        continue;
                    }
                    _ => break,
                };
                self.at += 1;
                part = Part::Repeat(Box::new(part), least, most);
            }
            row.push(part);
        }
        Some(Part::Row(row))
    }

    fn number(&mut self) -> Option<Option<usize>> {
        let from = self.at;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.at += 1;
        }
        if from == self.at {
            return Some(None);
        }
        let digits = std::str::from_utf8(&self.text[from..self.at]).ok()?;
        let n = digits.parse().ok().filter(|n| *n <= MOST_REPEATS)?;
        Some(Some(n))
    }

    /// What stands between the braces of a repetition.
    fn bounds(&mut self) -> Option<(usize, Option<usize>)> {
        let least = self.number()?;
        let bounds = if self.eat(b',') {
            (least.unwrap_or(0), self.number()?)
        } else {
            (least?, least)
        };
        let fits = bounds.1.is_none_or(|most| bounds.0 <= most);
        (self.eat(b'}') && fits).then_some(bounds)
    }

    fn single(&mut self) -> Option<Part> {
        let b = self.peek()?;
        self.at += 1;
        Some(match b {
            b'(' => {
                self.groups += 1;
                let n = self.groups;
                let part = self.either()?;
                if !self.eat(b')') {
                    return None;
                }
                Part::Group(n, Box::new(part))
            }
            b'[' => self.brackets()?,
            b'.' => self.set(|b| b != 0, false),
            b'^' => Part::Start,
            b'$' => Part::End,
            b'*' | b'+' | b'?' | b'{' => return None,
            b'\\' => {
                let b = self.peek()?;
                self.at += 1;
                match b {
                    b'w' => self.set(is_word, false),
                    b'W' => self.set(is_word, true),
                    b's' => self.set(|b| b.is_ascii_whitespace(), false),
                    b'S' => self.set(|b| b.is_ascii_whitespace(), true),
                    b'b' => Part::Edge(true),
                    b'B' => Part::Edge(false),
                    // A reference to an earlier group cannot be matched in linear time.
                    b'1'..=b'9' => return None,
                    b => self.set(|x| x == b, false),
                }
            }
            b => self.set(|x| x == b, false),
        })
    }

    fn brackets(&mut self) -> Option<Part> {
        let not = self.eat(b'^');
        let mut set = [false; 256];
        let mut first = true;
        loop {
            let b = self.peek()?;
            self.at += 1;
            if b == b']' && !first {
                break;
            }
            first = false;
            if b == b'[' && matches!(self.peek(), Some(b':' | b'.' | b'=')) {
                let kind = self.peek()?;
                let from = self.at + 1;
                let rest = self.text.get(from..)?;
                let length = rest.windows(2).position(|w| w == [kind, b']'])?;
                self.at = from + length + 2;
                let name = &rest[..length];
                if kind == b':' {
                    let holds = class(name)?;
                    for (b, slot) in (0..=255u8).zip(set.iter_mut()) {
                        *slot |= holds(b);
                    }
                } else {
                    let [b] = name else { return None };
                    set[usize::from(*b)] = true;
                }
                continue;
            }
            let mut last = b;
            let rest = self.text.get(self.at..)?;
            if let [b'-', to, ..] = rest {
                if *to != b']' {
                    last = *to;
                    self.at += 2;
                    if last < b {
                        return None;
                    }
                }
            }
            set[usize::from(b)..=usize::from(last)].fill(true);
        }
        Some(self.set(|b| set[usize::from(b)], not))
    }
}

impl Regex {
    /// Nothing if it is no valid pattern.
    pub fn new(pattern: &[u8], any_case: bool) -> Option<Regex> {
        let mut reader = Reader {
            text: pattern,
            at: 0,
            any_case,
            groups: 0,
            depth: 0,
        };
        let part = reader.either()?;
        if reader.at < pattern.len() {
            return None;
        }
        let mut regex = Regex {
            steps: Vec::new(),
            groups: reader.groups + 1,
        };
        regex.add(&Part::Group(0, Box::new(part)))?;
        regex.steps.push(Step::Found);
        Some(regex)
    }

    fn add(&mut self, part: &Part) -> Option<()> {
        if self.steps.len() > MOST_STEPS {
            return None;
        }
        match part {
            Part::Set(set) => self.steps.push(Step::Set(set.clone())),
            Part::Start => self.steps.push(Step::Start),
            Part::End => self.steps.push(Step::End),
            Part::Edge(is) => self.steps.push(Step::Edge(*is)),
            Part::Group(n, part) => {
                self.steps.push(Step::Keep(2 * n));
                self.add(part)?;
                self.steps.push(Step::Keep(2 * n + 1));
            }
            Part::Row(parts) => {
                for part in parts {
                    self.add(part)?;
                }
            }
            Part::Either(ways) => {
                let mut ends = Vec::new();
                for (i, way) in ways.iter().enumerate() {
                    let fork = self.steps.len();
                    if i + 1 < ways.len() {
                        self.steps.push(Step::Fork(fork + 1, 0));
                    }
                    self.add(way)?;
                    if i + 1 < ways.len() {
                        ends.push(self.steps.len());
                        self.steps.push(Step::Jump(0));
                        self.steps[fork] = Step::Fork(fork + 1, self.steps.len());
                    }
                }
                let end = self.steps.len();
                for jump in ends {
                    self.steps[jump] = Step::Jump(end);
                }
            }
            Part::Repeat(part, least, most) => {
                for _ in 0..*least {
                    self.add(part)?;
                }
                if let Some(most) = most {
                    let mut forks = Vec::new();
                    for _ in *least..*most {
                        forks.push(self.steps.len());
                        self.steps.push(Step::Jump(0));
                        self.add(part)?;
                    }
                    let end = self.steps.len();
                    for fork in forks {
                        self.steps[fork] = Step::Fork(fork + 1, end);
                    }
                } else {
                    let fork = self.steps.len();
                    self.steps.push(Step::Jump(0));
                    self.add(part)?;
                    self.steps.push(Step::Jump(fork));
                    self.steps[fork] = Step::Fork(fork + 1, self.steps.len());
                }
            }
        }
        Some(())
    }

    /// The first place that matches, there the longest one.
    pub fn find(&self, text: &[u8]) -> Option<Places> {
        let mut found: Option<Vec<Option<usize>>> = None;
        let mut now: Vec<(usize, Vec<Option<usize>>)> = Vec::new();
        let mut seen = vec![usize::MAX; self.steps.len()];
        for at in 0..=text.len() {
            // All ways that wait for the sign at this place, the most important one first.
            let mut waiting = Vec::new();
            if found.is_none() {
                now.push((0, vec![None; 2 * self.groups]));
            }
            for (step, kept) in now.drain(..) {
                self.follow(text, at, step, kept, &mut seen, &mut waiting, &mut found);
            }
            let first = found.as_ref().and_then(|f| f[0]);
            let sign = text.get(at).copied();
            for (step, kept) in waiting {
                // A way that began later than a match is of no use.
                if first.is_some_and(|f| kept[0].is_some_and(|k| k > f)) {
                    continue;
                }
                if let (Some(Step::Set(set)), Some(sign)) = (self.steps.get(step), sign) {
                    if set[usize::from(sign)] {
                        now.push((step + 1, kept));
                    }
                }
            }
            if now.is_empty() && found.is_some() {
                break;
            }
        }
        let kept = found?;
        Some(
            kept.chunks(2)
                .map(|pair| Some((pair[0]?, pair[1]?)))
                .collect(),
        )
    }

    #[expect(clippy::too_many_arguments, reason = "the state of one search")]
    fn follow(
        &self,
        text: &[u8],
        at: usize,
        step: usize,
        kept: Vec<Option<usize>>,
        seen: &mut [usize],
        waiting: &mut Vec<(usize, Vec<Option<usize>>)>,
        found: &mut Option<Vec<Option<usize>>>,
    ) {
        let mut open = vec![(step, kept)];
        while let Some((step, mut kept)) = open.pop() {
            if seen[step] == at {
                continue;
            }
            seen[step] = at;
            let goes_on = match &self.steps[step] {
                Step::Set(_) => {
                    waiting.push((step, kept));
                    continue;
                }
                Step::Found => {
                    let start = |k: &[Option<usize>]| (k[0], std::cmp::Reverse(k[1]));
                    if found.as_ref().is_none_or(|f| start(&kept) < start(f)) {
                        *found = Some(kept);
                    }
                    continue;
                }
                Step::Fork(first, second) => {
                    open.push((*second, kept.clone()));
                    open.push((*first, kept));
                    continue;
                }
                Step::Jump(to) => {
                    open.push((*to, kept));
                    continue;
                }
                Step::Keep(slot) => {
                    kept[*slot] = Some(at);
                    true
                }
                Step::Start => at == 0,
                Step::End => at == text.len(),
                Step::Edge(is) => {
                    let before = at > 0 && is_word(text[at - 1]);
                    let after = text.get(at).copied().is_some_and(is_word);
                    (before != after) == *is
                }
            };
            if goes_on {
                open.push((step + 1, kept));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Regex;

    fn find(pattern: &str, text: &str) -> Option<String> {
        let places = Regex::new(pattern.as_bytes(), false)?.find(text.as_bytes());
        Some(places.map_or_else(String::new, |p| {
            p.iter()
                .map(|p| p.map_or("-".to_string(), |(a, b)| format!("{a}:{}", &text[a..b])))
                .collect::<Vec<_>>()
                .join(" ")
        }))
    }

    #[test]
    fn patterns_match_as_in_pdftex() {
        for (pattern, text, wanted) in [
            (
                "^([0-9]+([.,][0-9]+)?|[.,][0-9]+)",
                "12.5pt",
                "0:12.5 0:12.5 2:.5",
            ),
            ("a|ab|abc", "xxabcd", "2:abc"),
            ("x", "abc", ""),
            ("[[:alpha:]]+([[:digit:]]*)", "..ab12", "2:ab12 4:12"),
            ("a{2,3}", "aaaa", "0:aaa"),
            ("a**", "aa", "0:aa"),
            ("a|", "b", "0:"),
            ("[]a]+", "x]a", "1:]a"),
            ("[^]a]+", "x]a", "0:x"),
            ("a{,2}", "aaa", "0:aa"),
            ("\\.", "a.b", "1:."),
            ("\\w+\\b", "..ab", "2:ab"),
            ("^-*[0-9]+ *$", "-12 ", "0:-12 "),
        ] {
            assert_eq!(find(pattern, text).as_deref(), Some(wanted), "{pattern}");
        }
        for wrong in [
            "(", "*a", "[a-", "a{x}", "a{3,2}", "[[:no:]]", "(a)\\1", "\\",
        ] {
            assert_eq!(find(wrong, "a"), None, "{wrong}");
        }
    }

    #[test]
    fn hostile_patterns_end_soon() {
        let text = "a".repeat(2_000);
        assert_eq!(find("(a*)*b", &text).as_deref(), Some(""));
        assert_eq!(find("((((a{255}){255}){255}){255}){255}", &text), None);
        assert_eq!(find(&"(".repeat(100_000), &text), None);
    }
}
