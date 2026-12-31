//! `markdown-editor`: what a button does to a text, as the reader of the preview sees it.
#![cfg(feature = "editors")]

use rune_kit::markdown::{Block, parse};
use rune_kit_extended::model::editor::{MarkdownFormat as F, apply_format};

/// A small source of numbers that gives the same ones each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap_or(0)
    }
}

/// The words and links of a document, and how many pictures it has. In bold words a picture is only
/// its description, so its description counts as words.
fn seen(text: &str) -> (String, Vec<(String, String)>, usize) {
    let mut words = String::new();
    let mut links = Vec::new();
    let mut pictures = 0;
    for block in parse(text) {
        match block {
            Block::Para(line) => {
                words.push_str(&line.text);
                for (from, to, address) in &line.links {
                    links.push((line.text[*from..*to].to_owned(), address.clone()));
                }
            }
            Block::Image { alt, .. } => {
                words.push_str(&alt);
                pictures += 1;
            }
            other => panic!("{other:?}"),
        }
    }
    words.retain(|c| !c.is_whitespace() && !matches!(c, '\u{2066}'..='\u{2069}'));
    (words, links, pictures)
}

#[test]
fn mde010_a_format_keeps_words_links_and_pictures() {
    let parts = [
        "a",
        "bc",
        " ",
        " ",
        " é ",
        ". ",
        "**d e**",
        "*f*",
        "~~i~~",
        " `j` ",
        "[k l](m)",
        " [n **o** p](<q r>) ",
        "[s](t \"u v\")",
        "![w x](y)",
        " https://z.a/b_c ",
        "<https://d.e>",
        "[",
        "](",
        ")",
        "[f `g`](h)",
        "[![i](j) k](l)",
        "*",
        "_",
    ];
    let mut dice = Dice(0xacce55);
    let mut changed = 0;
    for _ in 0..40_000 {
        let text: String = (0..dice.roll(9))
            .map(|_| parts[dice.roll(parts.len())])
            .collect();
        // A line begins with a word, so that it stays a paragraph.
        let text = format!("x {text}");
        let (a, b) = (dice.roll(text.len() + 1), dice.roll(text.len() + 1));
        let select = a.min(b)..a.max(b);
        if !text.is_char_boundary(a)
            || !text.is_char_boundary(b)
            || text[select.clone()].trim().is_empty()
        {
            continue;
        }
        let before = seen(&text);
        for with in [F::Bold, F::Italic, F::Strikethrough] {
            if let Some(change) = apply_format(&text, select.clone(), with) {
                changed += 1;
                let after = change.apply(&text);
                let now = seen(&after);
                assert!(
                    now.0 == before.0 && now.1 == before.1 && now.2 >= before.2,
                    "{text:?} {select:?} {with:?} {after:?} {before:?} {now:?}"
                );
            }
        }
    }
    assert!(changed > 40_000, "{changed}");
}

/// The limit is far above what any machine needs; `--nocapture` shows the times.
#[test]
#[allow(clippy::disallowed_methods, reason = "it measures")]
fn mde050_a_line_of_links_stops_nothing() {
    for part in [
        "[a](b) ", "[a](", "[a](b \"", "[[a](b)", "![a](b", "www.a ", "<h:", "[a][", "[a](<b",
        "`[a](` ",
    ] {
        let text = part.repeat(200_000 / part.len());
        let start = std::time::Instant::now();
        for select in [0..text.len(), 3..4, text.len() / 2..text.len()] {
            let _ = apply_format(&text, select, F::Bold);
        }
        println!("{part:?}: {:?}", start.elapsed());
        assert!(start.elapsed().as_secs() < 20, "{part:?}");
    }
}
