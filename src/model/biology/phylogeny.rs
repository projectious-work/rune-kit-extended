//! A tree of descent with the lengths of its branches.

use super::{NotationError, name_of, readable};

/// The most nodes of a tree.
const NODES: usize = 20_000;
/// The largest length and support. The sum of all lengths is still an exact enough number, and a view can
/// write it.
const NUMBER: f64 = 1e12;

/// A species, a gene or an ancestor of some of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Taxon {
    name: String,
    length: Option<f64>,
    support: Option<f64>,
    parent: Option<usize>,
    children: Vec<usize>,
    /// The number after the last one below it.
    end: usize,
}

impl Taxon {
    fn new(parent: Option<usize>) -> Taxon {
        Taxon {
            name: String::new(),
            length: None,
            support: None,
            parent,
            children: Vec::new(),
            end: 0,
        }
    }

    /// Its name, which an ancestor often has not.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The length of the branch that leads to it.
    pub fn length(&self) -> Option<f64> {
        self.length
    }

    /// How sure it is that the ones below it belong together, as the source writes it: from 0 to 1 or to
    /// 100.
    pub fn support(&self) -> Option<f64> {
        self.support
    }

    /// The one above it.
    pub fn parent(&self) -> Option<usize> {
        self.parent
    }

    /// Those directly below it.
    pub fn children(&self) -> &[usize] {
        &self.children
    }
}

/// How far a node stands from the root.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Branches {
    /// By the lengths of the branches (a phylogram).
    #[default]
    Lengths,
    /// By the number of splits, with all ends on one line (a cladogram).
    Splits,
}

/// Where the nodes of a tree stand.
#[derive(Clone, Debug, PartialEq)]
pub struct CladePlaces {
    rows: Vec<usize>,
    at: Vec<Option<[f32; 2]>>,
    span: Option<f64>,
}

impl CladePlaces {
    /// What stands at the ends, one in each row: tips and closed ancestors.
    pub fn rows(&self) -> &[usize] {
        &self.rows
    }

    /// The place of a node: the distance from the root from 0 to 1, and its row, which lies between two rows
    /// for an ancestor. `None` for what is hidden below a closed one.
    pub fn at(&self, node: usize) -> Option<[f32; 2]> {
        *self.at.get(node)?
    }

    /// The distance from the root to the farthest shown node, in the unit of the branch lengths; `None`
    /// where the lengths do not show.
    pub fn span(&self) -> Option<f64> {
        self.span
    }
}

/// A tree of descent. Its nodes are numbered from the root on, each before those below it.
///
/// ```
/// use rune_kit_extended::model::biology::Phylogeny;
///
/// let apes = Phylogeny::parse("((human:6.4,chimp:6.4)95:2.2,gorilla:8.6);")?;
/// assert_eq!(apes.tips(0), 3);
/// assert_eq!(apes.taxa()[1].support(), Some(95.0));
/// assert_eq!(apes.to_newick(), "((human:6.4,chimp:6.4)95:2.2,gorilla:8.6);");
/// # Ok::<(), rune_kit_extended::model::biology::NotationError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Phylogeny {
    taxa: Vec<Taxon>,
}

/// Reads a text letter by letter and knows where it is.
struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    fn wrong(&self) -> NotationError {
        let before = &self.text[..self.at];
        let line = before.rfind('\n').map_or(0, |at| at + 1);
        NotationError::Syntax {
            line: before.matches('\n').count() + 1,
            column: before[line..].chars().count() + 1,
        }
    }

    /// The next letter that is neither white space nor inside a comment `[…]`.
    fn peek(&mut self) -> Result<Option<char>, NotationError> {
        loop {
            let rest = &self.text[self.at..];
            match rest.chars().next() {
                Some('[') => match rest.find(']') {
                    Some(end) => self.at += end + 1,
                    None => return Err(self.wrong()),
                },
                Some(c) if c.is_whitespace() => self.at += c.len_utf8(),
                next => return Ok(next),
            }
        }
    }

    /// A name, in quotes or up to a sign of the format.
    fn name(&mut self) -> Result<String, NotationError> {
        if self.peek()? != Some('\'') {
            let word = self.word();
            // An underscore stands for a space outside of quotes.
            return Ok(name_of(&word.replace('_', " ")));
        }
        let from = self.at + 1;
        let mut end = from;
        loop {
            let Some(next) = self.text[end..].find('\'') else {
                return Err(self.wrong());
            };
            end += next + 1;
            // Two of them stand for one inside the name.
            if !self.text[end..].starts_with('\'') {
                self.at = end;
                return Ok(name_of(&self.text[from..end - 1].replace("''", "'")));
            }
            end += 1;
        }
    }

    fn word(&mut self) -> &'a str {
        let rest = &self.text[self.at..];
        let ends = |c: char| c.is_whitespace() || "(),:;[]'".contains(c);
        let word = &rest[..rest.find(ends).unwrap_or(rest.len())];
        self.at += word.len();
        word
    }

    /// The name or support and the length behind a node.
    fn describe(&mut self, taxon: &mut Taxon) -> Result<(), NotationError> {
        let quoted = self.peek()? == Some('\'');
        let name = self.name()?;
        let number = name.parse::<f64>().ok().filter(|n| n.abs() <= NUMBER);
        match number {
            // The number behind an ancestor says how sure it is.
            Some(number) if !quoted && !taxon.children.is_empty() => taxon.support = Some(number),
            _ => taxon.name = name,
        }
        if self.peek()? == Some(':') {
            self.at += 1;
            self.peek()?;
            let begin = self.at;
            let length = self.word().parse::<f64>().ok().filter(|l| l.is_finite());
            match length {
                None => {
                    self.at = begin;
                    return Err(self.wrong());
                }
                Some(length) if length.abs() > NUMBER => {
                    return Err(NotationError::LimitExceeded {
                        limit: "branch_length",
                    });
                }
                _ => {}
            }
            taxon.length = length;
        }
        Ok(())
    }
}

impl Phylogeny {
    /// Reads a tree in the format Newick, such as `((A:1,B:2)90:0.5,C:3);`. Comments in square brackets are
    /// left out.
    pub fn parse(text: &str) -> Result<Phylogeny, NotationError> {
        readable(text)?;
        let mut read = Reader { text, at: 0 };
        if read.peek()?.is_none() {
            return Err(NotationError::Empty);
        }
        let mut taxa = vec![Taxon::new(None)];
        let mut now = 0;
        let add = |taxa: &mut Vec<Taxon>, parent: usize| {
            if taxa.len() == NODES {
                return Err(NotationError::LimitExceeded { limit: "taxa" });
            }
            let new = taxa.len();
            taxa[parent].children.push(new);
            taxa.push(Taxon::new(Some(parent)));
            Ok(new)
        };
        loop {
            // At the start of a node.
            while read.peek()? == Some('(') {
                read.at += 1;
                now = add(&mut taxa, now)?;
            }
            // At the end of one, and of those that close with it.
            loop {
                read.describe(&mut taxa[now])?;
                match (read.peek()?, taxa[now].parent) {
                    (Some(','), Some(parent)) => {
                        read.at += 1;
                        now = add(&mut taxa, parent)?;
                        break;
                    }
                    (Some(')'), Some(parent)) => {
                        read.at += 1;
                        now = parent;
                    }
                    (Some(';') | None, None) => {
                        read.at += usize::from(read.at < text.len());
                        if read.peek()?.is_some() {
                            return Err(read.wrong());
                        }
                        return Ok(Phylogeny::numbered(taxa));
                    }
                    _ => return Err(read.wrong()),
                }
            }
        }
    }

    fn numbered(mut taxa: Vec<Taxon>) -> Phylogeny {
        for at in (0..taxa.len()).rev() {
            let last = taxa[at].children.last().copied();
            taxa[at].end = last.map_or(at + 1, |last| taxa[last].end);
        }
        Phylogeny { taxa }
    }

    /// The nodes, from the root on, each before those below it.
    pub fn taxa(&self) -> &[Taxon] {
        &self.taxa
    }

    /// How many tips there are at and below a node.
    pub fn tips(&self, node: usize) -> usize {
        self.below(node)
            .filter(|at| self.taxa[*at].children.is_empty())
            .count()
    }

    /// The numbers of a node and of all below it.
    pub fn below(&self, node: usize) -> std::ops::Range<usize> {
        self.taxa.get(node).map_or(0..0, |t| node..t.end)
    }

    /// Whether any branch has a length.
    pub fn has_lengths(&self) -> bool {
        self.taxa.iter().skip(1).any(|t| t.length.is_some())
    }

    /// The distance of each node from the root. A length below zero, which some methods give, counts as
    /// none.
    pub fn distances(&self) -> Vec<f64> {
        let mut far = vec![0.0; self.taxa.len()];
        for (at, taxon) in self.taxa.iter().enumerate().skip(1) {
            let above = taxon.parent.map_or(0.0, |parent| far[parent]);
            far[at] = above + taxon.length.unwrap_or(0.0).max(0.0);
        }
        far
    }

    /// The same tree with the smaller branch of each split first, so that it looks like a stair.
    pub fn ladderized(&self) -> Phylogeny {
        let mut taxa: Vec<Taxon> = Vec::with_capacity(self.taxa.len());
        let mut open = vec![(0, None)];
        while let Some((old, parent)) = open.pop() {
            let new = taxa.len();
            if let Some(parent) = parent {
                let above: &mut Taxon = &mut taxa[parent];
                above.children.push(new);
            }
            let source = &self.taxa[old];
            taxa.push(Taxon {
                name: source.name.clone(),
                length: source.length,
                support: source.support,
                ..Taxon::new(parent)
            });
            let mut children = source.children.clone();
            children.sort_by_key(|c| self.taxa[*c].end - c);
            // The last one on the stack comes first.
            open.extend(children.into_iter().rev().map(|c| (c, Some(new))));
        }
        Phylogeny::numbered(taxa)
    }

    /// The places of the nodes. `folded` says for each node whether what is below it is hidden; nodes behind
    /// its end are open.
    pub fn places(&self, branches: Branches, folded: &[bool]) -> CladePlaces {
        let count = self.taxa.len();
        let shut = |at: usize| folded.get(at).copied().unwrap_or(false);
        let mut shown = vec![true; count];
        let mut rows = Vec::new();
        for (at, taxon) in self.taxa.iter().enumerate() {
            shown[at] = taxon.parent.is_none_or(|p| shown[p] && !shut(p));
            if shown[at] && (taxon.children.is_empty() || shut(at)) {
                rows.push(at);
            }
        }
        let mut row = vec![0.0f32; count];
        for (n, at) in rows.iter().enumerate() {
            row[*at] = n as f32;
        }
        // The most splits from a node to an end.
        let mut splits = vec![0u32; count];
        for at in (0..count).rev() {
            let children = &self.taxa[at].children;
            if let (Some(first), Some(last)) = (children.first(), children.last())
                && shown[at]
                && !shut(at)
            {
                row[at] = f32::midpoint(row[*first], row[*last]);
                splits[at] = children.iter().map(|c| splits[*c] + 1).max().unwrap_or(0);
            }
        }
        let far = self.distances();
        let shown_far = (0..count).filter(|at| shown[*at]).map(|at| far[at]);
        let span = shown_far.fold(0.0, f64::max);
        let lengths = branches == Branches::Lengths && span > 0.0;
        let most = f64::from(splits[0].max(1));
        let across = |at: usize| {
            if lengths {
                far[at] / span
            } else {
                1.0 - f64::from(splits[at]) / most
            }
        };
        CladePlaces {
            at: (0..count)
                .map(|at| shown[at].then(|| [across(at) as f32, row[at]]))
                .collect(),
            rows,
            span: lengths.then_some(span),
        }
    }

    /// The tree as a text in the format Newick.
    pub fn to_newick(&self) -> String {
        let mut text = String::new();
        // Nodes to open, and those to close after all below them.
        let mut open = vec![(0, false)];
        while let Some((at, close)) = open.pop() {
            let taxon = &self.taxa[at];
            let first = taxon
                .parent
                .is_none_or(|p| self.taxa[p].children.first() == Some(&at));
            if !close {
                if !first {
                    text.push(',');
                }
                if !taxon.children.is_empty() {
                    text.push('(');
                    open.push((at, true));
                    open.extend(taxon.children.iter().rev().map(|c| (*c, false)));
                    continue;
                }
            } else {
                text.push(')');
            }
            text.push_str(&written(&taxon.name));
            if let Some(support) = taxon.support {
                text.push_str(&support.to_string());
            }
            if let Some(length) = taxon.length {
                text.push(':');
                text.push_str(&length.to_string());
            }
        }
        text.push(';');
        text
    }
}

/// A name as the format wants it. One that reads like a number would be taken for a support.
fn written(name: &str) -> String {
    let bare = |c: char| c.is_alphanumeric() || "-.+/|".contains(c);
    if name.chars().all(bare) && name.parse::<f64>().is_err() {
        name.to_owned()
    } else {
        format!("'{}'", name.replace('\'', "''"))
    }
}
