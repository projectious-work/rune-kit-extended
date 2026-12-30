//! Numbers and references in a document (`cross-references`): turns the signs of the author into
//! the Markdown that is drawn.
//!
//! Rune's reader says what is a heading, a quote, code or a formula (`RKA-042`), and where each text
//! stands. Only the signs within these texts are read here, and only they are replaced, so the
//! blocks of the document stay the same ones.

use std::collections::HashMap;
use std::ops::Range;

use rune_kit::markdown::{Block, Inline, Rendered, Style, parse_cached_with, parse_with};

use super::state::dialect;
use super::texts::{Text, aligned, shifted, stands_alone, texts};
use crate::model::references::{
    Mention, Numbering, PROOF_END, ReferenceKind, ReferenceRules, References, caption_label,
    caption_lead, head_words, mentions, tail_label, tex_marks, theorem_sign,
};

/// What is drawn instead of the source.
pub(super) struct Drawn {
    pub(super) source: String,
    pub(super) references: References,
    /// The key of the block that each label stands in.
    pub(super) labels: HashMap<String, String>,
}

/// What a text of the document is.
#[derive(Clone, Copy)]
enum Role<'a> {
    /// A heading at the top level.
    Heading(u8),
    /// The first paragraph of a quote.
    First,
    /// Another paragraph, with the words of the picture right before it.
    Paragraph(Option<&'a str>),
    /// A cell or a heading within another block.
    Other,
    Code,
}

/// A text with its place in the document.
struct Unit<'a> {
    role: Role<'a>,
    /// The number of its block at the top level.
    top: usize,
}

/// A quote: its texts, and whether it ends with words.
struct Quote {
    units: Range<usize>,
    in_words: bool,
}

fn ends_in_words(block: &Block) -> bool {
    match block {
        Block::Para(_) => true,
        Block::List { items, .. } => {
            let last = items.last().and_then(|item| item.last());
            last.is_some_and(ends_in_words)
        }
        _ => false,
    }
}

/// The parts of a document in the order in which `texts` gives them.
#[derive(Default)]
struct Walk<'a> {
    units: Vec<Unit<'a>>,
    quotes: Vec<Quote>,
}

impl<'a> Walk<'a> {
    fn unit(&mut self, role: Role<'a>, top: usize) {
        self.units.push(Unit { role, top });
    }

    fn block(&mut self, block: &'a Block, before: Option<&'a Block>, top: usize, outer: bool) {
        match block {
            Block::Heading(level, _) if outer => self.unit(Role::Heading(*level), top),
            Block::Heading(..) => self.unit(Role::Other, top),
            Block::Para(_) => {
                let picture = match before {
                    Some(Block::Image { alt, .. }) => Some(alt.as_str()),
                    _ => None,
                };
                self.unit(Role::Paragraph(picture), top);
            }
            Block::Code(_) => self.unit(Role::Code, top),
            Block::Quote(inner) => {
                let start = self.units.len();
                self.inner(inner, top);
                if let (Some(Block::Para(_)), Some(first)) =
                    (inner.first(), self.units.get_mut(start))
                {
                    first.role = Role::First;
                }
                self.quotes.push(Quote {
                    units: start..self.units.len(),
                    in_words: inner.last().is_some_and(ends_in_words),
                });
            }
            Block::List { items, .. } => items.iter().for_each(|item| self.inner(item, top)),
            Block::Table(table) => {
                let cells = table.head.len() + table.rows.iter().map(Vec::len).sum::<usize>();
                (0..cells).for_each(|_| self.unit(Role::Other, top));
            }
            _ => {}
        }
    }

    fn inner(&mut self, blocks: &'a [Block], top: usize) {
        for (at, block) in blocks.iter().enumerate() {
            let before = at.checked_sub(1).and_then(|at| blocks.get(at));
            self.block(block, before, top, false);
        }
    }
}

/// What the author marked, found while counting. The places are bytes of the source.
enum Mark {
    /// The number before a heading or a caption, in place of `lead`.
    Lead { lead: Range<usize>, words: String },
    /// Bytes to take away.
    Gone(Range<usize>),
    /// The head of a theorem or proof.
    Head {
        kind: ReferenceKind,
        number: String,
        sign: Range<usize>,
        title: Range<usize>,
        end: usize,
    },
    /// The number of a formula, in place of its label.
    Tag(Range<usize>, String),
}

/// A source and what Rune's reader found in it.
struct Reader<'a> {
    source: &'a str,
    parsed: Vec<Text<'a>>,
    places: Vec<Option<(usize, usize)>>,
    rendered: Rendered,
}

/// Whether a source can hold something for this module.
fn may(source: &str) -> bool {
    ["{#", "[!", "\\label", "\\tag", "@", "ref{"]
        .iter()
        .any(|sign| source.contains(sign))
}

/// Shows words of a document as they are, whatever Markdown makes of their signs. Formulas in them stay
/// formulas.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let parts: Vec<_> = text.split('$').collect();
    let set = parts.len() % 2 == 1;
    for (at, part) in parts.iter().enumerate() {
        let formula = set && at % 2 == 1 && !part.contains(['[', ']', '`', '<', '|', '\n']);
        if at > 0 {
            let sign = |inside: bool| if inside { "$" } else { "&#36;" };
            let before =
                set && at % 2 == 0 && !parts[at - 1].contains(['[', ']', '`', '<', '|', '\n']);
            out.push_str(sign(formula || before));
        }
        if formula {
            out.push_str(part);
            continue;
        }
        for c in part.chars() {
            match c {
                '\n' => out.push(' '),
                '*' | '_' | '`' | '[' | ']' | '<' | '>' | '\\' | '&' | '|' | '~' | '#' | '!' => {
                    out.push_str(&format!("&#{};", u32::from(c)));
                }
                c => out.push(c),
            }
        }
    }
    out
}

impl<'a> Reader<'a> {
    /// The bytes in the source of a part of a text; empty if they are not known.
    fn source_of(&self, unit: usize, range: Range<usize>) -> Vec<Range<usize>> {
        let Some(Some((at, bytes))) = self.places.get(unit).copied() else {
            return Vec::new();
        };
        let end = range.end.min(bytes);
        self.rendered
            .source_ranges(self.source, at, range.start..end)
    }

    /// The bytes of a part without gaps that stands in the source as in the text.
    fn exact(&self, unit: usize, range: Range<usize>, text: &str) -> Option<Range<usize>> {
        let parts = self.source_of(unit, range);
        let place = parts.first()?.start..parts.last()?.end;
        let mut letters = parts
            .iter()
            .filter_map(|part| self.source.get(part.clone()));
        let same = |a: u8, b: u8| a == b || (a.is_ascii_whitespace() && b.is_ascii_whitespace());
        let mut left = text.as_bytes();
        let fits = letters.all(|part| {
            let Some((own, rest)) = left.split_at_checked(part.len()) else {
                return false;
            };
            left = rest;
            own.iter().zip(part.as_bytes()).all(|(a, b)| same(*a, *b))
        });
        // After a backslash the author wants the sign itself.
        let free = !self.source[..place.start].ends_with('\\');
        (fits && left.is_empty() && free).then_some(place)
    }

    /// Where the words of a text begin, before the signs of their styles.
    fn start(&self, unit: usize) -> Option<usize> {
        let first = self.source_of(unit, 0..1).first()?.start;
        let before =
            self.source[..first].trim_end_matches(['*', '_', '~', '`', '[', '<', '$', '\\']);
        Some(before.len())
    }

    /// The line of the source from `start` to its end.
    fn line(&self, start: usize) -> &'a str {
        let rest = &self.source[start..];
        rest[..rest.find(['\n', '\r']).unwrap_or(rest.len())].trim_end()
    }

    fn inline(&self, unit: usize) -> Option<&'a Inline> {
        match self.parsed.get(unit)? {
            Text::Line(inline) => Some(inline),
            Text::Code(_) => None,
        }
    }

    /// The label at the end of a text: its bytes in the source, those of the text before it, and it.
    fn label(&self, unit: usize) -> Option<(Range<usize>, &'a str, &'a str)> {
        let text = self.inline(unit)?.text.as_str();
        let (range, label) = tail_label(text)?;
        let sign = text[range.clone()].trim();
        let start =
            range.start + (text[range.clone()].len() - text[range.clone()].trim_start().len());
        let inline = self.inline(unit)?;
        let place = shifted(inline, std::iter::once(start..start + sign.len())).next()?;
        let place = self.exact(unit, place, sign)?;
        Some((place, &text[..range.start], label))
    }

    fn heading(
        &self,
        unit: usize,
        level: u8,
        count: &mut Numbering<'_>,
        out: &mut Vec<Mark>,
    ) -> Option<()> {
        let text = self.inline(unit)?.text.as_str();
        let (title, label) = match self.label(unit) {
            Some((place, title, label)) => {
                out.push(Mark::Gone(place));
                (title, Some(label))
            }
            None => (text, None),
        };
        let number = count.heading(level, label, title);
        if !number.is_empty() {
            let start = self.start(unit)?;
            out.push(Mark::Lead {
                lead: start..start,
                words: format!("{number}\u{2002}"),
            });
        }
        Some(())
    }

    /// The head of a theorem on the first line of a quote.
    fn head(&self, unit: usize, count: &mut Numbering<'_>) -> Option<Mark> {
        let start = self.source_of(unit, 0..1).first()?.start;
        let whole = &self.source[start..];
        let whole = &whole[..whole.find(['\n', '\r']).unwrap_or(whole.len())];
        // The words go on right behind the head, even if the author broke the line there.
        let line = whole.trim_end();
        let line = line.strip_suffix('\\').unwrap_or(line);
        let (kind, after) = theorem_sign(line)?;
        let rest = &line[after..];
        let (title, label) = match tail_label(rest) {
            Some((range, label)) => (&rest[..range.start], Some(label)),
            None => (rest.trim_end(), None),
        };
        let from = start + after;
        Some(Mark::Head {
            kind,
            number: count.count(kind, label, title),
            sign: start..from,
            title: from..from + title.len(),
            end: start + whole.len(),
        })
    }

    fn caption(
        &self,
        unit: usize,
        picture: Option<&str>,
        rules: &ReferenceRules,
        count: &mut Numbering<'_>,
        out: &mut Vec<Mark>,
    ) -> Option<()> {
        let (place, text, label) = self.label(unit)?;
        let kind = caption_label(label)?;
        let word = rules.words.name(kind, false);
        let lead = caption_lead(text, kind, word);
        let said = if text.is_empty() {
            picture.unwrap_or("")
        } else {
            &text[lead..]
        };
        let number = count.count(kind, Some(label), said);
        let mut words = format!(
            "**{}\u{a0}{number}{}** ",
            escaped(word),
            if said.is_empty() { "" } else { ":" }
        );
        if text.is_empty() {
            words.push_str(&escaped(said));
            out.push(Mark::Lead { lead: place, words });
            return Some(());
        }
        let start = self.start(unit)?;
        let taken = named(self.line(start), kind, word);
        if let Some(taken) = taken.filter(|_| lead > 0) {
            let taken = start + taken.start..start + taken.end;
            if taken.start == start {
                out.push(Mark::Lead { lead: taken, words });
            } else {
                // The word stands within a longer style, which stays.
                out.push(Mark::Lead {
                    lead: start..start,
                    words,
                });
                out.push(Mark::Gone(taken));
            }
        } else {
            out.push(Mark::Lead {
                lead: start..start,
                words,
            });
        }
        out.push(Mark::Gone(place));
        Some(())
    }

    /// Whether a text is a formula on a line of its own, with its places in the source.
    fn formula(&self, unit: usize) -> Option<Vec<Range<usize>>> {
        let (_, bytes) = (*self.places.get(unit)?)?;
        let parts = self.source_of(unit, 0..bytes);
        stands_alone(self.source, parts.first()?.start).then_some(parts)
    }

    fn number(&self, unit: usize, count: &mut Numbering<'_>, out: &mut Vec<Mark>) -> Option<()> {
        let Text::Code(code) = self.parsed.get(unit)? else {
            return None;
        };
        if !["\\label", "\\tag"].iter().any(|sign| code.contains(sign)) {
            return None;
        }
        let (mut label, mut tag) = (None, None);
        let mut labels = Vec::new();
        for part in self.formula(unit)? {
            let tex = &self.source[part.clone()];
            let marks = tex_marks(tex);
            for sign in marks.signs {
                if tex[sign.clone()].starts_with("\\label") {
                    labels.push(part.start + sign.start..part.start + sign.end);
                }
            }
            label = label.or(marks.label);
            tag = tag.or(marks.tag);
        }
        if let Some(tag) = tag {
            count.tagged(label.as_deref(), &tag);
            out.extend(labels.into_iter().map(Mark::Gone));
            return Some(());
        }
        let label = label?;
        let number = count.count(ReferenceKind::Formula, Some(&label), "");
        let mut labels = labels.into_iter();
        out.push(Mark::Tag(labels.next()?, number));
        out.extend(labels.map(Mark::Gone));
        Some(())
    }

    /// The references of a line outside code and links, with their places in the source.
    fn mentions(&self, unit: usize) -> Vec<(Mention, Range<usize>, bool)> {
        let Some(inline) = self.inline(unit) else {
            return Vec::new();
        };
        let text = inline.text.as_str();
        if !text.contains(['@', '\\']) {
            return Vec::new();
        }
        let found = mentions(text);
        let mut taken: Vec<(Range<usize>, bool)> = Vec::new();
        for &(from, to, style) in &inline.spans {
            if matches!(style, Style::Code | Style::CodePad | Style::Math) {
                taken.push((from as usize..to as usize, matches!(style, Style::Math)));
            }
        }
        taken.extend(inline.links.iter().map(|(from, to, _)| (*from..*to, false)));
        taken.sort_unstable_by_key(|(range, _)| range.start);
        // Where each part before ends, because parts can lie in each other.
        let ends: Vec<_> = taken
            .iter()
            .scan(0, |end, (range, _)| {
                *end = range.end.max(*end);
                Some(*end)
            })
            .collect();
        let mut places = shifted(inline, found.iter().map(|m| m.range.clone())).collect::<Vec<_>>();
        places.reverse();
        let mut out = Vec::new();
        for mention in found {
            let Some(place) = places.pop() else { break };
            let before = taken.partition_point(|(range, _)| range.start < mention.range.end);
            let inside = before > 0 && ends[before - 1] > mention.range.start;
            let in_formula = inside && taken[before - 1].1;
            if inside && !in_formula {
                continue;
            }
            if let Some(place) = self.exact(unit, place, &text[mention.range.clone()]) {
                out.push((mention, place, in_formula));
            }
        }
        out
    }

    /// The end of the line on which the last words of a text stand.
    fn last_line(&self, unit: usize) -> Option<usize> {
        let (_, bytes) = (*self.places.get(unit)?)?;
        let last = self.source_of(unit, bytes.saturating_sub(1)..bytes);
        let last = last.last()?.start;
        Some(last + self.line(last).len())
    }

    /// The sign at the end of a proof.
    fn end(&self, quote: &Quote) -> Option<(Range<usize>, String)> {
        let mut end = self.last_line(quote.units.end.checked_sub(1)?)?;
        if quote.in_words {
            return Some((end..end, PROOF_END.into()));
        }
        // After a formula or a table it stands on a line of its own.
        loop {
            let rest = &self.source[end..];
            let Some(next) = rest.find('\n').map(|at| end + at + 1) else {
                break;
            };
            if !self.source[next..]
                .trim_start_matches([' ', '\t'])
                .starts_with('>')
            {
                break;
            }
            end = next + self.line(next).len();
        }
        let start = self.source[..end].rfind('\n').map_or(0, |at| at + 1);
        let line = &self.source[start..end];
        let signs = line.len() - line.trim_start_matches([' ', '\t', '>']).len();
        let before = &line[..line[..signs].rfind('>')? + 1];
        Some((
            end..end,
            format!("\n{before}\n{before} {}", PROOF_END.trim_start()),
        ))
    }
}

/// The bytes of `Table: ` at the start of a caption as it is written, with the signs of its style if
/// they hold nothing else.
fn named(line: &str, kind: ReferenceKind, word: &str) -> Option<Range<usize>> {
    let inner = line.trim_start_matches(['*', '_']);
    let signs = &line[..line.len() - inner.len()];
    let (name, after) = inner.split_once(':')?;
    let bare = name.strip_suffix(signs).unwrap_or(name);
    let (closed, after) = if bare.len() < name.len() {
        (true, after)
    } else {
        let rest = after.strip_prefix(signs);
        (rest.is_some(), rest.unwrap_or(after))
    };
    let lead = caption_lead(&format!("{bare}:{after}"), kind, word);
    let end = line.len() - after.len() + lead.checked_sub(bare.len() + 1)?;
    Some(if closed { 0..end } else { signs.len()..end })
}

/// The signs in a title that would open a style which the title does not close.
fn loose(title: &str) -> Vec<(usize, char)> {
    const SIGNS: [char; 4] = ['*', '_', '`', '~'];
    if !title.contains(SIGNS) {
        return Vec::new();
    }
    // A letter in front, so that it is no list.
    let blocks = parse_with(&format!("a {title}"), dialect().autolink(false));
    let shows = |block: &Block| matches!(block, Block::Para(inline) if inline.text.contains(SIGNS));
    if !blocks.iter().any(shows) {
        return Vec::new();
    }
    let (mut formula, mut free) = (false, true);
    let mut out = Vec::new();
    for (at, c) in title.char_indices() {
        match c {
            '\\' => free = !free,
            '$' if free => formula = !formula,
            c if SIGNS.contains(&c) && free && !formula => out.push((at, c)),
            _ => {}
        }
        free |= c != '\\';
    }
    out
}

/// The reference as Markdown.
fn linked(mention: &Mention, references: &References, rules: &ReferenceRules) -> Option<String> {
    let parts = references.say(mention, &rules.words)?;
    let parts = parts.into_iter().map(|part| match part.label {
        Some(label) => format!("[{}](#{label})", escaped(&part.text)),
        None => escaped(&part.text),
    });
    Some(parts.collect())
}

/// The reference within a formula, as TeX.
fn in_tex(mention: &Mention, references: &References, rules: &ReferenceRules) -> Option<String> {
    let text = references.words(mention, rules)?;
    let plain = |c: char| c.is_alphanumeric() || " \u{a0}().,-".contains(c);
    text.chars()
        .all(plain)
        .then(|| format!("\\text{{{}}}", text.replace('\u{a0}', "~")))
}

/// The head of a theorem as Markdown: what stands for its sign, and what follows its title.
fn head(kind: ReferenceKind, number: &str, title: &str, rules: &ReferenceRules) -> [String; 2] {
    let sign = if kind == ReferenceKind::Proof {
        "*"
    } else {
        "**"
    };
    let (before, after) = head_words(kind, number, title, rules);
    [
        format!("{sign}{}", escaped(&before)),
        format!("{after}{sign}"),
    ]
}

/// Replaces parts of the source. Of two that overlap the first counts.
fn apply(source: &str, mut edits: Vec<(Range<usize>, String)>) -> String {
    edits.sort_by_key(|(range, _)| (range.start, range.end));
    let mut out = String::with_capacity(source.len() + edits.len() * 16);
    let mut from = 0;
    for (range, words) in edits {
        if range.start < from {
            continue;
        }
        out.push_str(&source[from..range.start]);
        out.push_str(&words);
        from = range.end;
    }
    out.push_str(&source[from..]);
    out
}

/// The document with its numbers and references; `None` if it has none.
pub(super) fn resolve(source: &str, rules: &ReferenceRules) -> Option<Drawn> {
    if !may(source) && !rules.headings {
        return None;
    }
    let blocks = parse_cached_with(source, dialect());
    let mut walk = Walk::default();
    for (top, block) in blocks.iter().enumerate() {
        let before = top.checked_sub(1).and_then(|at| blocks.get(at));
        walk.block(block, before, top, true);
    }
    let mut parsed = Vec::new();
    texts(&blocks, &mut parsed);
    let rendered = Rendered::new_with(source, dialect());
    let reader = Reader {
        source,
        places: aligned(&parsed, &rendered),
        parsed,
        rendered,
    };
    let levels = walk.units.iter().filter_map(|unit| match unit.role {
        Role::Heading(level) => Some(level),
        _ => None,
    });
    let mut count = Numbering::new(rules, levels.collect::<Vec<_>>());
    let mut marks = Vec::new();
    let mut proofs = Vec::new();
    let mut tops = Vec::new();
    for (at, unit) in walk.units.iter().enumerate() {
        match unit.role {
            Role::Heading(level) => reader.heading(at, level, &mut count, &mut marks),
            Role::First => reader.head(at, &mut count).map(|head| {
                if matches!(
                    head,
                    Mark::Head {
                        kind: ReferenceKind::Proof,
                        ..
                    }
                ) {
                    proofs.push(at);
                }
                marks.push(head);
            }),
            Role::Paragraph(picture) => reader.caption(at, picture, rules, &mut count, &mut marks),
            Role::Code => reader.number(at, &mut count, &mut marks),
            Role::Other => None,
        };
        tops.resize(count.targets(), unit.top);
    }
    let mut references = count.finish();
    let labels = references.targets().iter().zip(tops);
    // Rune gives the top-level blocks these keys.
    let labels = labels.map(|(target, top)| (target.label.clone(), format!("b{top}")));
    let labels: HashMap<_, _> = labels.collect();
    let mut edits = Vec::new();
    for mark in marks {
        match mark {
            Mark::Lead { lead, words } => edits.push((lead, words)),
            Mark::Gone(place) => edits.push((place, String::new())),
            Mark::Tag(place, number) => edits.push((place, format!("\\tag{{{number}}}"))),
            Mark::Head {
                kind,
                number,
                sign,
                title,
                end,
            } => {
                let [before, after] = head(kind, &number, &source[title.clone()], rules);
                edits.push((sign, before));
                for (at, c) in loose(&source[title.clone()]) {
                    let at = title.start + at;
                    edits.push((at..at + 1, format!("&#{};", u32::from(c))));
                }
                edits.push((title.end..end, after));
            }
        }
    }
    let ended = walk
        .quotes
        .iter()
        .filter(|q| proofs.binary_search(&q.units.start).is_ok());
    edits.extend(ended.filter_map(|quote| reader.end(quote)));
    refer(&reader, rules, &mut references, &mut edits);
    if edits.is_empty() && references.faults().is_empty() {
        return None;
    }
    Some(Drawn {
        source: apply(source, edits),
        references,
        labels,
    })
}

/// Finds the references and writes them out.
fn refer(
    reader: &Reader<'_>,
    rules: &ReferenceRules,
    references: &mut References,
    edits: &mut Vec<(Range<usize>, String)>,
) {
    for unit in 0..reader.parsed.len() {
        for (mention, place, in_formula) in reader.mentions(unit) {
            let written = &reader.source[place.clone()];
            let command = written.starts_with('\\');
            let words = if in_formula {
                command
                    .then(|| in_tex(&mention, references, rules))
                    .flatten()
            } else {
                linked(&mention, references, rules)
            };
            // `!` before a link would make it a picture.
            let before = &reader.source[..place.start];
            let calls = before.ends_with('!') && !before.ends_with("\\!") && !in_formula;
            match words {
                Some(words) if calls => {
                    edits.push((place.start - 1..place.end, format!("&#33;{words}")));
                }
                Some(words) => edits.push((place, words)),
                None => references.miss(&mention.labels, command),
            }
        }
        let Some(Text::Code(code)) = reader.parsed.get(unit) else {
            continue;
        };
        if !code.contains("ref{") {
            continue;
        }
        for part in reader.formula(unit).unwrap_or_default() {
            for mention in mentions(&reader.source[part.clone()]) {
                let place = part.start + mention.range.start..part.start + mention.range.end;
                if !reader.source[place.clone()].starts_with('\\') {
                    continue;
                }
                match in_tex(&mention, references, rules) {
                    Some(words) => edits.push((place, words)),
                    None => references.miss(&mention.labels, true),
                }
            }
        }
    }
}
