//! A whole message, as the user reads it.

use std::borrow::Cow;
use std::fmt;

use super::address::MailAddress;
use crate::model::base::Id;
use crate::model::form::Attachment;
use crate::model::time::Instant;

/// The text of a message. HTML is none of both: the host turns it into Markdown, or shows its plain
/// part.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MailBody {
    /// Text without any signs. Lines that start with `>` are quotes, and web addresses are links.
    Plain(String),
    /// Markdown. HTML in it is shown as it is written.
    Markdown(String),
}

impl fmt::Debug for MailBody {
    /// Without the text, which may be confidential.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, text) = match self {
            MailBody::Plain(text) => ("Plain", text),
            MailBody::Markdown(text) => ("Markdown", text),
        };
        write!(f, "{kind}({} bytes)", text.len())
    }
}

/// A message with all that the user sees of it.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct MailLetter {
    /// The identity of its [`MailSummary`](super::MailSummary).
    pub mail: Id,
    /// Who wrote it.
    pub from: MailAddress,
    /// Who gets it.
    pub to: Vec<MailAddress>,
    /// Who gets a copy.
    pub cc: Vec<MailAddress>,
    /// Who gets a copy without the others knowing; only the sender knows them.
    pub bcc: Vec<MailAddress>,
    /// What it is about; may be empty.
    pub subject: String,
    /// When it arrived.
    pub at: Instant,
    /// Its text.
    pub body: MailBody,
    /// Its files.
    pub attachments: Vec<Attachment>,
    /// Whether pictures from outside show at once, because the user trusts the sender.
    pub pictures: bool,
}

impl MailLetter {
    /// A message without recipients and files, whose pictures from outside are blocked.
    pub fn new(
        mail: impl Into<String>,
        from: MailAddress,
        subject: impl Into<String>,
        at: Instant,
        body: MailBody,
    ) -> MailLetter {
        MailLetter {
            mail: Id::new(mail),
            from,
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            subject: subject.into(),
            at,
            body,
            attachments: Vec::new(),
            pictures: false,
        }
    }

    /// Who gets it.
    #[must_use]
    pub fn to(mut self, to: impl IntoIterator<Item = MailAddress>) -> MailLetter {
        self.to = to.into_iter().collect();
        self
    }

    /// Who gets a copy.
    #[must_use]
    pub fn cc(mut self, cc: impl IntoIterator<Item = MailAddress>) -> MailLetter {
        self.cc = cc.into_iter().collect();
        self
    }

    /// Who gets a copy without the others knowing.
    #[must_use]
    pub fn bcc(mut self, bcc: impl IntoIterator<Item = MailAddress>) -> MailLetter {
        self.bcc = bcc.into_iter().collect();
        self
    }

    /// Its files.
    #[must_use]
    pub fn attachments(mut self, files: impl IntoIterator<Item = Attachment>) -> MailLetter {
        self.attachments = files.into_iter().collect();
        self
    }

    /// Whether pictures from outside show at once.
    #[must_use]
    pub fn pictures(mut self, allowed: bool) -> MailLetter {
        self.pictures = allowed;
        self
    }
}

impl fmt::Debug for MailLetter {
    /// Without people and texts, which may be confidential.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all = self.to.len() + self.cc.len() + self.bcc.len();
        let (mail, body, files) = (&self.mail, &self.body, self.attachments.len());
        write!(
            f,
            "MailLetter({mail:?}, {all} recipients, {body:?}, {files} files)"
        )
    }
}

/// The deepest quote that looks like one. Those within it stand on the same level.
const QUOTES: usize = 6;

/// Plain text as Markdown that looks the same: every sign stands for itself, each line stays a line,
/// and quotes and web addresses are what they are.
pub(crate) fn plain_as_markdown(text: &str) -> String {
    // A carriage return alone ends a line too.
    let text = if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(text)
    };
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    let mut before = None;
    for line in text.lines() {
        let (depth, rest) = quoted(line);
        let blank = rest.trim().is_empty();
        match before {
            // A quote ends, or a deeper one starts, only after an empty line.
            Some((last, _)) if last != depth => out.push_str("\n\n"),
            Some((_, false)) if !blank => out.push_str("\\\n"),
            Some(_) => out.push('\n'),
            None => {}
        }
        before = Some((depth, blank));
        out.extend(std::iter::repeat_n("> ", depth));
        write_line(&mut out, rest.trim_end());
    }
    out
}

/// How deep a line is quoted, and what it says.
fn quoted(line: &str) -> (usize, &str) {
    let (mut depth, mut rest) = (0, line);
    while let Some(inner) = rest.strip_prefix('>') {
        depth += 1;
        rest = inner.strip_prefix(' ').unwrap_or(inner);
    }
    (depth.min(QUOTES), rest)
}

fn write_line(out: &mut String, line: &str) {
    let words = line.trim_start();
    // Markdown would drop the room at the start, or take the line for code.
    let room = line[..line.len() - words.len()].chars();
    out.extend(room.flat_map(|c| std::iter::repeat_n('\u{a0}', if c == '\t' { 4 } else { 1 })));
    let mut rest = words;
    while !rest.is_empty() {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        write_word(out, word);
        let next = after.trim_start().len();
        out.push_str(&after[..after.len() - next]);
        rest = &after[after.len() - next..];
    }
}

fn write_word(out: &mut String, word: &str) {
    if let Some((before, link, after)) = web_address(word) {
        write_signs(out, before);
        out.push('<');
        out.push_str(link);
        out.push('>');
        write_signs(out, after);
    } else {
        write_signs(out, word);
    }
}

/// A web address in a word, without the signs around it.
fn web_address(word: &str) -> Option<(&str, &str, &str)> {
    let start = ["https://", "http://"].iter().find_map(|s| word.find(s))?;
    let (before, link) = word.split_at(start);
    let end = link.find(['<', '>', '"', '\\', '`']).unwrap_or(link.len());
    let link =
        link[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', ')', ']', '*', '_']);
    // Only the scheme is no address.
    (link.len() > "https://".len()).then(|| (before, link, &word[before.len() + link.len()..]))
}

/// Words as Markdown that says the same.
pub(crate) fn write_signs(out: &mut String, words: &str) {
    for c in words.chars() {
        if let Some(code) = bracket(c) {
            out.push_str(code);
            continue;
        }
        if c.is_ascii_punctuation() {
            out.push('\\');
        }
        out.push(c);
    }
}

/// A bracket as a code. Behind a backslash it would start or end a formula of TeX.
pub(crate) fn bracket(c: char) -> Option<&'static str> {
    match c {
        '(' => Some("&#40;"),
        ')' => Some("&#41;"),
        '[' => Some("&#91;"),
        ']' => Some("&#93;"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::mailbox::{MailColleague, MailLabel, MailList, MailSummary};
    use crate::model::time::Zone;

    #[test]
    fn mbx064_plain_text_stays_as_it_is_written() {
        let cases = [
            ("a\nb", "a\\\nb"),
            ("a\n\nb", "a\n\nb"),
            ("# *no* title", "\\# \\*no\\* title"),
            ("    code", "\u{a0}\u{a0}\u{a0}\u{a0}code"),
            ("> one\n> two\nthree", "> one\\\n> two\n\nthree"),
            (">> deep\n> less", "> > deep\n\n> less"),
            (
                "See https://a.example/x_y?b=1).",
                "See <https://a.example/x_y?b=1>&#41;\\.",
            ),
            ("https:// alone", "https\\:\\/\\/ alone"),
            ("<img src=x>", "\\<img src\\=x\\>"),
            ("(a) [1]", "&#40;a&#41; &#91;1&#93;"),
            ("a\r    b\r\nc", "a\\\n\u{a0}\u{a0}\u{a0}\u{a0}b\\\nc"),
            ("", ""),
        ];
        for (plain, markdown) in cases {
            assert_eq!(plain_as_markdown(plain), markdown, "{plain}");
        }
        assert_eq!(quoted(&">".repeat(500)).0, QUOTES);
    }

    #[test]
    fn mbx090_the_text_stays_out_of_logs() {
        let body = MailBody::Plain("secret".into());
        assert_eq!(format!("{body:?}"), "Plain(6 bytes)");
        let at = Instant::from_millis(0).unwrap();
        let secret = || MailAddress::new("secret@b.example").named("secret");
        let mut list = MailList::new(Zone::utc());
        let mail = MailSummary::new("1", secret(), "secret", at)
            .preview("secret")
            .label(MailLabel::new("secret"));
        list.put([mail]);
        let letter = MailLetter::new("1", secret(), "secret", at, body)
            .to([secret()])
            .attachments([Attachment::new("a", "secret")]);
        let who = MailColleague::reading("secret");
        for said in [
            format!("{list:?}"),
            format!("{letter:?}"),
            format!("{who:?}"),
        ] {
            assert!(!said.contains("secret"), "{said}");
        }
    }
}
