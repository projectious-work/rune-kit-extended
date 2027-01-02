//! Reads Markdown as a document of blocks, with Rune's own reader (`RKA-042`).

use std::collections::VecDeque;
use std::ops::Range;

use rune_markdown::{Alignment, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use super::keys::code_of;
use super::lost::{definitions, holds};
use super::masked::Masked;
use crate::model::base::Id;
use crate::model::editor::{
    BlockDocument, BlockKind, BlockTable, CellAlign, DEEPEST, MENTION, RichText, StyledRange,
    TextStyle,
};
use crate::model::references::theorem_sign;
use crate::view::document::{line_breaks, slow_source};

/// A document of blocks that was read from Markdown.
#[derive(Clone, Debug)]
pub struct ReadBlocks {
    /// The document.
    pub document: BlockDocument,
    /// Whether the Markdown held something that blocks cannot say, such as a list within a quote,
    /// raw HTML or a footnote. Its words are kept, but not all of its structure.
    pub simplified: bool,
}

/// Reads Markdown as blocks. A link whose address begins with `mention:` is a mention. With the
/// feature `math` formulas are found where [`DocumentView`](crate::view::document::DocumentView)
/// finds them.
///
/// It has no limit for the length of the text, which a host checks before for one that comes from
/// others. A text that would take too long to read, such as one with hundreds of thousands of signs of
/// Markdown, becomes paragraphs as it is written.
pub fn read_blocks(markdown: &str) -> ReadBlocks {
    let markdown = &*line_breaks(markdown);
    if slow_source(markdown) {
        let lines = markdown.lines().filter(|line| !line.trim().is_empty());
        return ReadBlocks {
            document: BlockDocument::new(lines.map(|line| (BlockKind::Paragraph, 0, line.into()))),
            simplified: true,
        };
    }
    #[cfg(feature = "formulas")]
    if let Some(masked) = Masked::new(markdown)
        && let Some(read) = read(markdown, &masked.text, &masked)
    {
        return read;
    }
    let plain = Masked::default();
    read(markdown, markdown, &plain).unwrap_or_else(|| ReadBlocks {
        document: BlockDocument::new([(BlockKind::Paragraph, 0, markdown.into())]),
        simplified: true,
    })
}

/// Reads `text`, which is `markdown` with hidden formulas; `None` if one of them went lost.
fn read(markdown: &str, text: &str, masked: &Masked) -> Option<ReadBlocks> {
    let options = Options::ENABLE_TABLES
        .union(Options::ENABLE_STRIKETHROUGH)
        .union(Options::ENABLE_TASKLISTS)
        .union(Options::ENABLE_FOOTNOTES);
    let events: Vec<_> = Parser::new_ext(text, options).into_offset_iter().collect();
    let mut reader = Reader {
        lost: definitions(markdown, &events),
        ..Reader::default()
    };
    let mut found = 0;
    for (event, range) in events {
        match &event {
            Event::Start(
                Tag::Paragraph
                | Tag::Heading { .. }
                | Tag::HtmlBlock
                | Tag::CodeBlock(_)
                | Tag::Table(_),
            )
            | Event::Rule => reader.found(range.start),
            Event::Start(_) if holds(&event) => reader.found(range.start),
            Event::End(tag) if holds(&event) && !matches!(tag, TagEnd::List(_)) => {
                reader.found(range.end);
            }
            _ => {}
        }
        if let Event::Text(words) = &event
            && !masked.is_empty()
            && reader.code.is_none()
        {
            if let Some(tex) = masked.block(range.start) {
                found += 1;
                reader.flush(BlockKind::Paragraph);
                reader.push(BlockKind::Formula, RichText::new(tex));
                continue;
            }
            if let Some((words, formulas)) = masked.words(markdown, words, range)? {
                found += formulas.len();
                let from = reader.words.text.len();
                let moved = formulas.into_iter().map(|f| f.start + from..f.end + from);
                reader.words.formulas.extend(moved);
                reader.words.text.push_str(words);
                continue;
            }
        }
        reader.event(event);
    }
    reader.flush(BlockKind::Paragraph);
    reader.found(usize::MAX);
    (found == masked.len()).then(|| ReadBlocks {
        document: BlockDocument::new(reader.blocks),
        simplified: reader.simplified,
    })
}

#[derive(Default)]
struct Reader {
    blocks: Vec<(BlockKind, u8, RichText)>,
    simplified: bool,
    /// The open lists, `true` for one with numbers.
    lists: Vec<bool>,
    /// An item whose words were not met yet.
    item: Option<BlockKind>,
    /// How many blocks there were when each open quote began.
    quotes: Vec<usize>,
    words: Words,
    /// The words around a picture that is being read, and its address.
    around: Option<(Words, String)>,
    table: Option<(Vec<Vec<RichText>>, Vec<CellAlign>)>,
    code: Option<String>,
    /// What looks like the address of a link that is not there, with its place.
    lost: VecDeque<(usize, String)>,
}

/// Words with the styles that are open.
#[derive(Default)]
struct Words {
    text: String,
    styles: Vec<StyledRange>,
    open: Vec<(usize, Option<TextStyle>)>,
    /// The formulas in the text with their signs.
    formulas: Vec<Range<usize>>,
    /// It describes a picture, where no formula is one.
    of_picture: bool,
}

impl Words {
    fn open(&mut self, style: Option<TextStyle>) {
        self.open.push((self.text.len(), style));
    }

    fn close(&mut self) {
        if let Some((from, Some(style))) = self.open.pop() {
            self.style(from..self.text.len(), style);
        }
    }

    fn style(&mut self, range: Range<usize>, style: TextStyle) {
        self.styles.push(StyledRange { range, style });
    }

    /// The words so far. Styles that are open go on behind them.
    fn take(&mut self) -> RichText {
        for (from, style) in &mut self.open {
            if let Some(style) = style {
                self.styles.push(StyledRange {
                    range: *from..self.text.len(),
                    style: style.clone(),
                });
            }
            *from = 0;
        }
        let text = RichText::with_styles(
            std::mem::take(&mut self.text),
            std::mem::take(&mut self.styles),
        );
        let formulas = std::mem::take(&mut self.formulas);
        let text = if self.of_picture {
            text
        } else {
            with_formulas(text, &formulas)
        };
        let ends = [' ', '\t'];
        let from = text.text().len() - text.text().trim_start_matches(ends).len();
        let to = text.text().trim_end_matches(ends).len();
        text.slice(from..to.max(from))
    }
}

#[cfg(feature = "formulas")]
fn with_formulas(text: RichText, formulas: &[Range<usize>]) -> RichText {
    text.with_formulas(formulas)
}

/// Without `math` a dollar sign is one.
#[cfg(not(feature = "formulas"))]
fn with_formulas(text: RichText, _: &[Range<usize>]) -> RichText {
    text
}

impl Reader {
    fn depth(&mut self, of_item: bool) -> u8 {
        let depth = self.lists.len().saturating_sub(usize::from(of_item));
        self.simplified |= depth > usize::from(DEEPEST);
        u8::try_from(depth).unwrap_or(DEEPEST).min(DEEPEST)
    }

    fn push(&mut self, kind: BlockKind, text: RichText) {
        // An item that begins with something else than words is an item without words.
        if !kind.is_item()
            && let Some(item) = self.item.take()
        {
            let depth = self.depth(true);
            self.blocks.push((item, depth, RichText::default()));
        }
        let depth = self.depth(kind.is_item());
        self.simplified |= !self.quotes.is_empty() && kind != BlockKind::Quote;
        self.blocks.push((kind, depth, text));
    }

    /// Ends the words that are being read. They are an item or a quote if they stand in one.
    fn flush(&mut self, kind: BlockKind) {
        if self.table.is_some() {
            return;
        }
        let text = self.words.take();
        if text.is_empty() && kind == BlockKind::Paragraph {
            return;
        }
        let kind = match kind {
            BlockKind::Paragraph => match self.item.take() {
                Some(item) => item,
                None if self.quotes.is_empty() => BlockKind::Paragraph,
                None => BlockKind::Quote,
            },
            other => other,
        };
        self.push(kind, text);
    }

    /// Ends the words, and an item that has none.
    fn end_item(&mut self) {
        self.flush(BlockKind::Paragraph);
        if let Some(item) = self.item.take() {
            self.push(item, RichText::default());
        }
    }

    /// Keeps the words of the definitions before `at` that no link uses.
    fn found(&mut self, at: usize) {
        while let Some((_, words)) = self.lost.pop_front_if(|(place, _)| *place < at) {
            self.flush(BlockKind::Paragraph);
            self.simplified = true;
            self.words.text.push_str(&words);
            self.flush(BlockKind::Paragraph);
        }
    }

    fn event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => match &mut self.code {
                Some(code) => code.push_str(&text),
                None => self.words.text.push_str(&text),
            },
            Event::Code(text) => {
                let from = self.words.text.len();
                self.words.text.push_str(&text);
                let to = self.words.text.len();
                self.words.style(from..to, TextStyle::Code);
            }
            Event::InlineMath(text) | Event::DisplayMath(text) => {
                self.words.text.push_str(&text);
            }
            Event::Html(text) | Event::InlineHtml(text) => {
                self.simplified = true;
                self.words.text.push_str(&text);
            }
            Event::FootnoteReference(name) => {
                self.simplified = true;
                self.words.text.push_str(&format!("[^{name}]"));
            }
            // The head of a theorem ends with its line.
            Event::SoftBreak if !self.quotes.is_empty() && is_head(&self.words.text) => {
                self.words.text.push('\n');
            }
            Event::SoftBreak => self.words.text.push(' '),
            Event::HardBreak => self.words.text.push('\n'),
            Event::Rule => self.push(BlockKind::Divider, RichText::default()),
            Event::TaskListMarker(done) => {
                self.simplified |= self.item == Some(BlockKind::Numbered);
                self.item = Some(BlockKind::Task(done));
            }
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::List(start) => {
                self.end_item();
                // Numbers of a document begin with one.
                self.simplified |= start.is_some_and(|first| first != 1);
                self.lists.push(start.is_some());
            }
            Tag::Item => {
                self.item = Some(match self.lists.last() {
                    Some(true) => BlockKind::Numbered,
                    _ => BlockKind::Bullet,
                });
            }
            Tag::BlockQuote(_) => {
                self.end_item();
                self.simplified |= !self.quotes.is_empty();
                self.quotes.push(self.blocks.len());
            }
            Tag::CodeBlock(kind) => {
                self.flush(BlockKind::Paragraph);
                let info = match &kind {
                    CodeBlockKind::Fenced(info) => info.as_ref(),
                    CodeBlockKind::Indented => "",
                };
                let language = info.split([' ', '\t', ',']).next().unwrap_or_default();
                self.simplified |= language.len() < info.trim().len();
                self.code = Some(String::new());
                self.push(code_of(language.to_owned()), RichText::default());
            }
            Tag::Table(align) => {
                self.flush(BlockKind::Paragraph);
                let align = align.iter().map(|a| match a {
                    Alignment::Center => CellAlign::Center,
                    Alignment::Right => CellAlign::End,
                    Alignment::Left | Alignment::None => CellAlign::Start,
                });
                self.table = Some((Vec::new(), align.collect()));
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some((rows, _)) = &mut self.table {
                    rows.push(Vec::new());
                }
            }
            Tag::Paragraph | Tag::Heading { .. } | Tag::HtmlBlock => {
                self.flush(BlockKind::Paragraph);
            }
            Tag::FootnoteDefinition(name) => {
                self.flush(BlockKind::Paragraph);
                self.simplified = true;
                self.push(BlockKind::Paragraph, RichText::new(format!("[^{name}]:")));
            }
            Tag::TableCell => {}
            Tag::Emphasis => self.words.open(Some(TextStyle::Italic)),
            Tag::Strong => self.words.open(Some(TextStyle::Bold)),
            Tag::Strikethrough => self.words.open(Some(TextStyle::Strikethrough)),
            Tag::Link {
                dest_url, title, ..
            } => {
                self.simplified |= !title.is_empty();
                let style = match dest_url.strip_prefix(MENTION) {
                    Some(id) => TextStyle::Mention(Id::new(id)),
                    None => TextStyle::Link(dest_url.into_owned()),
                };
                self.words.open(Some(style));
            }
            Tag::Image {
                dest_url, title, ..
            } => {
                self.simplified |= !title.is_empty();
                if self.around.is_none() {
                    let around = std::mem::take(&mut self.words);
                    self.around = Some((around, dest_url.into_owned()));
                    self.words.of_picture = true;
                } else {
                    self.words.open(None);
                }
            }
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock => self.end_item(),
            TagEnd::Heading(level) => self.flush(BlockKind::Heading(level as u8)),
            TagEnd::Item => self.end_item(),
            TagEnd::List(_) => {
                self.lists.pop();
            }
            TagEnd::BlockQuote(_) => {
                self.flush(BlockKind::Paragraph);
                if self.quotes.last() == Some(&self.blocks.len()) {
                    self.push(BlockKind::Quote, RichText::default());
                }
                self.quotes.pop();
            }
            TagEnd::CodeBlock => {
                let mut code = self.code.take().unwrap_or_default();
                if code.ends_with('\n') {
                    code.pop();
                }
                if let Some(block) = self.blocks.last_mut() {
                    block.2 = RichText::new(code);
                }
            }
            TagEnd::TableCell => {
                let cell = self.words.take();
                if let Some(row) = self.table.as_mut().and_then(|t| t.0.last_mut()) {
                    row.push(cell);
                }
            }
            TagEnd::Table => {
                if let Some((rows, align)) = self.table.take() {
                    let table = BlockTable::new(rows).aligned(&align);
                    self.push(BlockKind::Table(table), RichText::default());
                }
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link => {
                self.words.close();
            }
            TagEnd::Image => self.picture(),
            TagEnd::TableHead | TagEnd::TableRow | TagEnd::FootnoteDefinition => {}
        }
    }

    /// A picture is a block of its own; the words before and behind it are others. In a table it
    /// is a link.
    fn picture(&mut self) {
        if !self.words.open.is_empty() {
            self.words.close();
            return;
        }
        let Some((around, address)) = self.around.take() else {
            return;
        };
        let description = std::mem::replace(&mut self.words, around).take();
        if self.table.is_some() {
            self.simplified = true;
            let from = self.words.text.len();
            self.words.text.push_str(description.text());
            let to = self.words.text.len();
            self.words.style(from..to, TextStyle::Link(address));
            return;
        }
        self.simplified |= !self.words.open.is_empty();
        self.flush(BlockKind::Paragraph);
        self.push(BlockKind::Image { address }, description);
    }
}

/// Whether the words so far are the head of a theorem.
fn is_head(words: &str) -> bool {
    // The sign first: looking for a line break reads all words again at the end of each line.
    theorem_sign(words).is_some() && !words.contains('\n')
}
