//! A mind map as text, in which each line is a topic and its indent says below which one it is.

use super::{LEVELS, Mind, TOPICS, Topic, limit};
use crate::model::base::ModelError;

/// The columns of a tab at the start of a line.
const TAB: usize = 4;

/// The indent of a line, and its text without the sign of a list.
fn parted(line: &str) -> (usize, &str) {
    let text = line.trim_start();
    let start = &line[..line.len() - text.len()];
    let indent = start.chars().fold(0, |sum, c| match c {
        '\t' => (sum / TAB + 1) * TAB,
        _ => sum + 1,
    });
    let signs = ["- ", "* ", "+ ", "• ", "– "];
    let bare = signs.iter().find_map(|sign| text.strip_prefix(sign));
    (indent, bare.unwrap_or(text).trim())
}

impl Topic {
    /// The topics of an indented text: a line that begins further to the right than the one before it is
    /// below that one. Tabs, spaces and the signs of lists are understood, empty lines do not count.
    ///
    /// # Errors
    ///
    /// More lines, levels or letters than a mind map may have.
    pub fn from_outline(text: &str) -> Result<Vec<Topic>, ModelError> {
        // The topics that are still open, each with its indent. The first one holds all.
        let mut open: Vec<(usize, Topic)> = vec![(0, Topic::default())];
        let close = |open: &mut Vec<(usize, Topic)>| {
            if let Some((_, done)) = open.pop()
                && let Some((_, parent)) = open.last_mut()
            {
                parent.topics.push(done);
            }
        };
        let lines = text.lines().map(parted).filter(|(_, t)| !t.is_empty());
        for (count, (indent, text)) in lines.enumerate() {
            if count >= TOPICS {
                return Err(limit("mind_topics"));
            }
            if text.len() > super::TOPIC_TEXT {
                return Err(limit("mind_text"));
            }
            while open.len() > 1 && open.last().is_some_and(|(at, _)| *at >= indent) {
                close(&mut open);
            }
            if open.len() > LEVELS + 1 {
                return Err(limit("mind_levels"));
            }
            open.push((indent, Topic::new(text)));
        }
        while open.len() > 1 {
            close(&mut open);
        }
        Ok(open.pop().map(|(_, all)| all.topics).unwrap_or_default())
    }

    /// The topic and what follows from it as text, one line for each and a tab for each level. A topic
    /// of several lines becomes one line.
    pub fn outline(&self) -> String {
        fn line(topic: &Topic, level: usize, out: &mut String) {
            out.extend(std::iter::repeat_n('\t', level));
            let words: Vec<&str> = topic.text.split_whitespace().collect();
            out.push_str(&words.join(" "));
            out.push('\n');
            for topic in &topic.topics {
                line(topic, level + 1, out);
            }
        }
        let mut out = String::new();
        line(self, 0, &mut out);
        out
    }
}

impl Mind {
    /// The map of an indented text, as [`Topic::from_outline`] reads it. Where more than one line has no
    /// line above it, they stand around an empty topic in the middle.
    ///
    /// # Errors
    ///
    /// More than the limits allow.
    pub fn from_outline(text: &str) -> Result<Mind, ModelError> {
        let mut all = Topic::from_outline(text)?;
        let root = if all.len() == 1 { all.pop() } else { None };
        let mind = Mind::new(root.unwrap_or_else(|| Topic {
            topics: all,
            ..Topic::default()
        }));
        mind.check()?;
        Ok(mind)
    }
}
