//! Hides the formulas of a Markdown source before it is read as blocks, so that no sign in them
//! counts as one of Markdown (`block-editor`).

use std::ops::Range;

/// A source with letters and spaces instead of its formulas, byte for byte as long as before.
#[derive(Default)]
pub(super) struct Masked {
    pub(super) text: String,
    /// The formulas within lines, each in the parts that its lines hold.
    lines: Vec<Range<usize>>,
    /// Those on lines of their own: where the sign before them stands, and their TeX.
    blocks: Vec<(usize, String)>,
}

/// Words as they stand in the source, and the formulas in them.
pub(super) type Words<'a> = (&'a str, Vec<Range<usize>>);

impl Masked {
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(super) fn len(&self) -> usize {
        self.lines.len() + self.blocks.len()
    }

    /// The formula on lines of its own whose sign stands here.
    pub(super) fn block(&self, at: usize) -> Option<&str> {
        let found = self.blocks.binary_search_by_key(&at, |(at, _)| *at);
        found.ok().map(|i| self.blocks[i].1.as_str())
    }

    /// The words of a range that holds a formula, as they stand in the source; `Some(None)` if it
    /// holds none, and `None` if they cannot be found.
    pub(super) fn words<'a>(
        &self,
        source: &'a str,
        read: &str,
        range: Range<usize>,
    ) -> Option<Option<Words<'a>>> {
        let first = self.lines.partition_point(|f| f.end <= range.start);
        let formulas = self.lines[first..].iter();
        let formulas = formulas.take_while(|f| f.start < range.end);
        if formulas.clone().next().is_none() {
            return Some(None);
        }
        // A backslash before the first word is not part of what was read.
        let from = range.end.checked_sub(read.len())?;
        if from < range.start || self.text.get(from..range.end)? != read {
            return None;
        }
        let places = formulas.map(|f| {
            let whole = from <= f.start && f.end <= range.end;
            whole.then(|| f.start - from..f.end - from)
        });
        let places = places.collect::<Option<Vec<_>>>()?;
        Some(Some((&source[from..range.end], places)))
    }
}

#[cfg(feature = "formulas")]
impl Masked {
    /// Hides the formulas of a source, if it has some.
    pub(super) fn new(source: &str) -> Option<Masked> {
        let places = crate::view::document::places(source);
        let mut bytes = source.as_bytes().to_vec();
        let mut out = Masked::default();
        for place in places {
            let (first, last) = (place.parts.first()?, place.parts.last()?);
            if !place.display {
                if place.parts.len() > 1 {
                    return None;
                }
                // Dollar signs stay, since what stands beside a sign for emphasis counts.
                bytes[first.clone()].fill(b'a');
                (bytes[first.start], bytes[first.end - 1]) = (b'$', b'$');
                out.lines.push(first.clone());
                continue;
            }
            let ends = [' ', '\t', '\n', '\r', '>'];
            let before = source[..first.start].trim_end_matches(ends);
            let sign = ["$$", "\\[", "$"].iter().find(|s| before.ends_with(**s));
            // In a fence no sign counts anyway.
            let Some(sign) = sign else {
                continue;
            };
            let opener = before.len() - sign.len();
            let behind = source[last.end..].trim_start_matches(ends);
            let closer = source.len() - behind.len();
            bytes[opener..before.len()].fill(b'a');
            bytes.get_mut(closer..closer + sign.len())?.fill(b' ');
            for part in &place.parts {
                for byte in &mut bytes[part.clone()] {
                    if !matches!(byte, b'\n' | b'\r') {
                        *byte = b' ';
                    }
                }
            }
            let lines: Vec<_> = place.parts.iter().map(|p| &source[p.clone()]).collect();
            out.blocks.push((opener, tex(&lines)));
        }
        out.text = String::from_utf8(bytes).ok()?;
        (!out.is_empty()).then_some(out)
    }
}

/// The lines of a formula as one text without the breaks at its ends.
#[cfg(feature = "formulas")]
fn tex(lines: &[&str]) -> String {
    let lines = lines.iter().map(|line| line.trim_end_matches(['\n', '\r']));
    let text = lines.collect::<Vec<_>>().join("\n");
    text.trim_matches('\n').replace('\r', "")
}
