//! The lists that open behind `/` and `@` while the caret stays in the text.

use rune::Icon;

use super::super::icons;
use super::field::Field;
use super::state::BlockEditorState;
use crate::model::base::{Id, Loadable};
use crate::model::editor::{BlockKind, BlockTable};
use crate::view::messages::{EditorMessages, fill};

/// The highest level of heading that the menus offer.
const LEVELS: u8 = 3;
/// Columns and rows of a new table.
const TABLE: (usize, usize) = (3, 2);
/// How many names the list shows.
const NAMES: usize = 50;
/// How many letters may stand behind the sign.
const QUERY: usize = 40;

/// Someone or something that a document can name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionChoice {
    /// The identity that the document keeps.
    pub id: Id,
    /// The name, which stands in the text behind an `@`.
    pub name: String,
    /// What tells it apart from others of the same name; may be empty.
    pub detail: String,
}

impl MentionChoice {
    /// A choice without a detail.
    pub fn new(id: Id, name: impl Into<String>) -> MentionChoice {
        MentionChoice {
            id,
            name: name.into(),
            detail: String::new(),
        }
    }
}

/// An open list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Choice {
    pub(super) mentions: bool,
    pub(super) field: Field,
    /// Where the sign stands in the text.
    pub(super) start: usize,
    /// The entry that Enter takes.
    pub(super) active: usize,
    /// Where the caret is on the screen.
    pub(super) spot: Option<[f32; 4]>,
}

/// What an entry of the list does.
#[derive(Clone, Debug)]
pub(super) enum Entry {
    Kind(BlockKind),
    /// Asks the host for names.
    Mention,
    Name(MentionChoice),
}

/// A kind of block that the menus offer, with its name and its sign.
pub(super) struct Offer {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) icon: &'static Icon,
    pub(super) kind: BlockKind,
}

/// The name of a kind of block.
pub(super) fn name_of(kind: &BlockKind, m: &EditorMessages) -> String {
    match kind {
        BlockKind::Heading(level) => fill(&m.heading, &[("level", &level.to_string())]),
        BlockKind::Bullet => m.bullet_list.clone(),
        BlockKind::Numbered => m.numbered_list.clone(),
        BlockKind::Task(_) => m.task_list.clone(),
        BlockKind::Quote => m.quote.clone(),
        BlockKind::Code { .. } => m.code_block.clone(),
        BlockKind::Formula => m.formula.clone(),
        BlockKind::Divider => m.rule.clone(),
        BlockKind::Image { .. } => m.image.clone(),
        BlockKind::Table(_) => m.table.clone(),
        _ => m.paragraph.clone(),
    }
}

/// An empty table with names for its columns.
pub(super) fn new_table(m: &EditorMessages) -> BlockTable {
    let mut table = BlockTable::empty(TABLE.0, TABLE.1);
    for column in 0..TABLE.0 {
        let name = fill(&m.column, &[("number", &(column + 1).to_string())]);
        table.set_cell(0, column, &name.as_str().into());
    }
    table
}

/// The kinds whose blocks hold running text.
pub(super) fn text_kinds(m: &EditorMessages) -> Vec<Offer> {
    let offer = |id: &str, icon, kind: BlockKind| Offer {
        id: id.to_owned(),
        name: name_of(&kind, m),
        icon,
        kind,
    };
    let mut out = vec![offer("text", &icons::TEXT, BlockKind::Paragraph)];
    for level in 1..=LEVELS {
        let id = format!("heading-{level}");
        out.push(offer(&id, &icons::HEADING, BlockKind::Heading(level)));
    }
    let code = BlockKind::Code {
        language: String::new(),
    };
    out.extend([
        offer("bullets", &icons::BULLETS, BlockKind::Bullet),
        offer("numbers", &icons::NUMBERS, BlockKind::Numbered),
        offer("tasks", &icons::TASKS, BlockKind::Task(false)),
        offer("quote", &icons::QUOTE, BlockKind::Quote),
        offer("code", &icons::BLOCK, code),
    ]);
    out
}

/// All kinds that can be made; pictures only if the host gives some.
fn all_kinds(m: &EditorMessages, images: bool) -> Vec<Offer> {
    let mut out = text_kinds(m);
    let mut more = |id: &str, icon, kind: BlockKind| {
        out.push(Offer {
            id: id.to_owned(),
            name: name_of(&kind, m),
            icon,
            kind,
        });
    };
    more("table", &icons::TABLE, BlockKind::Table(new_table(m)));
    if images {
        let address = String::new();
        more("image", &icons::IMAGE, BlockKind::Image { address });
    }
    #[cfg(feature = "formulas")]
    more("formula", &icons::FORMULA, BlockKind::Formula);
    more("rule", &icons::RULE, BlockKind::Divider);
    out
}

/// An entry as the list shows it.
pub(super) struct Shown {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) detail: String,
    pub(super) icon: Option<&'static Icon>,
    pub(super) entry: Entry,
}

impl BlockEditorState {
    /// What stands between the sign and the caret; `None` if the caret left the word.
    pub(super) fn query(&self) -> Option<String> {
        let choice = self.choice?;
        let edit = self.fields.get(&choice.field)?;
        let (from, to) = edit.range();
        let query = edit.text.get(choice.start + 1..to)?;
        let sign = if choice.mentions { '@' } else { '/' };
        let ends = |c: char| c == '\n' || (!choice.mentions && c == ' ');
        let there = edit.text.get(choice.start..)?.starts_with(sign);
        (from == to && there && !query.contains(ends) && query.chars().count() <= QUERY)
            .then(|| query.to_owned())
    }

    /// The entries of the open list.
    pub(super) fn entries(&self, m: &EditorMessages, images: bool, mentions: bool) -> Vec<Shown> {
        let (Some(choice), Some(query)) = (self.choice, self.query()) else {
            return Vec::new();
        };
        if choice.mentions {
            let Loadable::Ready(names) = &self.names else {
                return Vec::new();
            };
            let shown = names.iter().take(NAMES).map(|name| Shown {
                id: name.id.key_part().into_owned(),
                name: name.name.clone(),
                detail: name.detail.clone(),
                icon: None,
                entry: Entry::Name(name.clone()),
            });
            return shown.collect();
        }
        let wanted = query.to_lowercase();
        let mut all: Vec<Shown> = all_kinds(m, images)
            .into_iter()
            .map(|offer| Shown {
                id: offer.id,
                name: offer.name,
                detail: String::new(),
                icon: Some(offer.icon),
                entry: Entry::Kind(offer.kind),
            })
            .collect();
        if mentions {
            all.push(Shown {
                id: "mention".into(),
                name: m.mention.clone(),
                detail: String::new(),
                icon: Some(&icons::MENTION),
                entry: Entry::Mention,
            });
        }
        all.retain(|shown| shown.name.to_lowercase().contains(&wanted));
        all
    }
}
