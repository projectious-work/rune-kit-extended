//! The texts for a document of blocks. What a later release of the library adds becomes `null`, which the
//! server refuses.

use std::ops::Range;
use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::editor::{
    BlockChange, BlockId, BlockKind, BlockLimits, BlockTable, CellAlign, DEEPEST, DocumentBlock,
    JointBlocks, RichDelta, RichText, StyleChange, StyledRange, TextStyle,
};
use serde_json::{Value, json};

use super::{Read, Wire, all, list, read_delta, size, words, write_delta, wrong};

/// As text, because a block has a number that not every reader of JSON keeps exactly.
fn name(block: BlockId) -> Value {
    json!(block.0.to_string())
}

fn block_id(value: &Value) -> Read<BlockId> {
    let number = value.as_str().and_then(|text| text.parse().ok());
    number.map(BlockId).ok_or_else(|| wrong("block"))
}

fn after_id(value: &Value) -> Read<Option<BlockId>> {
    (!value.is_null()).then(|| block_id(value)).transpose()
}

fn depth(value: &Value) -> Read<u8> {
    let depth = u8::try_from(size(value)?).ok();
    let depth = depth.filter(|depth| *depth <= DEEPEST);
    depth.ok_or_else(|| wrong("level"))
}

fn range(value: &Value) -> Read<Range<usize>> {
    let (from, to) = (size(&value[0])?, size(&value[1])?);
    (from <= to)
        .then_some(from..to)
        .ok_or_else(|| wrong("range"))
}

fn write_style(style: &TextStyle) -> Value {
    match style {
        TextStyle::Bold => json!("bold"),
        TextStyle::Italic => json!("italic"),
        TextStyle::Strikethrough => json!("strikethrough"),
        TextStyle::Code => json!("code"),
        TextStyle::Link(address) => json!({ "link": address }),
        TextStyle::Mention(who) => json!({ "mention": who.as_str() }),
        _ => Value::Null,
    }
}

fn read_style(value: &Value) -> Read<TextStyle> {
    Ok(match value.as_str() {
        Some("bold") => TextStyle::Bold,
        Some("italic") => TextStyle::Italic,
        Some("strikethrough") => TextStyle::Strikethrough,
        Some("code") => TextStyle::Code,
        Some(_) => return Err(wrong("style")),
        None if value["link"].is_string() => TextStyle::Link(words(&value["link"])?),
        None => TextStyle::Mention(Id::new(words(&value["mention"])?)),
    })
}

/// Words without styles are a text, and with them a list: the words, then each style with its range.
fn write_text(text: &RichText) -> Value {
    if text.styles().is_empty() {
        return json!(text.text());
    }
    let style = |s: &StyledRange| json!([s.range.start, s.range.end, write_style(&s.style)]);
    let styles = text.styles().iter().map(style);
    std::iter::once(json!(text.text())).chain(styles).collect()
}

fn read_text(value: &Value) -> Read<RichText> {
    if value.is_string() {
        return Ok(RichText::new(words(value)?));
    }
    let [text, styles @ ..] = list(value)? else {
        return Err(wrong("text"));
    };
    let style = |value: &Value| {
        Ok(StyledRange {
            range: range(value)?,
            style: read_style(&value[2])?,
        })
    };
    let styles = styles.iter().map(style).collect::<Read<_>>()?;
    Ok(RichText::with_styles(words(text)?, styles))
}

fn write_align(align: CellAlign) -> Value {
    json!(match align {
        CellAlign::Start => "start",
        CellAlign::Center => "center",
        CellAlign::End => "end",
    })
}

fn read_align(value: &Value) -> Read<CellAlign> {
    Ok(match value.as_str() {
        Some("start") => CellAlign::Start,
        Some("center") => CellAlign::Center,
        Some("end") => CellAlign::End,
        _ => return Err(wrong("side")),
    })
}

fn write_table(table: &BlockTable) -> Value {
    let cell = |row, column| table.cell(row, column).map(write_text);
    let row = |row| {
        (0..table.columns())
            .map(|c| cell(row, c))
            .collect::<Value>()
    };
    let align = (0..table.columns()).map(|column| write_align(table.align(column)));
    json!({
        "table": (0..table.rows()).map(row).collect::<Value>(),
        "align": align.collect::<Value>(),
    })
}

fn write_kind(kind: &BlockKind) -> Value {
    match kind {
        BlockKind::Paragraph => json!("paragraph"),
        BlockKind::Heading(level) => json!({ "heading": level }),
        BlockKind::Bullet => json!("bullet"),
        BlockKind::Numbered => json!("numbered"),
        BlockKind::Task(done) => json!({ "task": done }),
        BlockKind::Quote => json!("quote"),
        BlockKind::Code { language } => json!({ "code": language }),
        BlockKind::Formula => json!("formula"),
        BlockKind::Divider => json!("divider"),
        BlockKind::Image { address } => json!({ "image": address }),
        BlockKind::Table(table) => write_table(table),
        _ => Value::Null,
    }
}

fn read_kind(value: &Value) -> Read<BlockKind> {
    if let Some(name) = value.as_str() {
        return Ok(match name {
            "paragraph" => BlockKind::Paragraph,
            "bullet" => BlockKind::Bullet,
            "numbered" => BlockKind::Numbered,
            "quote" => BlockKind::Quote,
            "formula" => BlockKind::Formula,
            "divider" => BlockKind::Divider,
            _ => return Err(wrong("kind of block")),
        });
    }
    if let Some(level) = value["heading"].as_u64() {
        let level = u8::try_from(level).ok().filter(|l| (1..=6).contains(l));
        return level
            .map(BlockKind::Heading)
            .ok_or_else(|| wrong("heading"));
    }
    if let Some(done) = value["task"].as_bool() {
        return Ok(BlockKind::Task(done));
    }
    if value["code"].is_string() {
        let language = words(&value["code"])?;
        return Ok(BlockKind::Code { language });
    }
    if value["image"].is_string() {
        let address = words(&value["image"])?;
        return Ok(BlockKind::Image { address });
    }
    // One long row would make all others as long.
    let rows = list(&value["table"])?;
    let longest = rows.iter().filter_map(Value::as_array).map(Vec::len).max();
    let cells = rows.len().saturating_mul(longest.unwrap_or(0).max(1));
    if cells > BlockLimits::default().table_cells {
        return Err(wrong("size of a table"));
    }
    let rows = all(&value["table"], |row| all(row, read_text))?;
    let align = all(&value["align"], read_align)?;
    Ok(BlockKind::Table(BlockTable::new(rows).aligned(&align)))
}

fn write_block(block: &DocumentBlock) -> Value {
    json!({
        "id": name(block.id),
        "kind": write_kind(&block.kind),
        "depth": block.depth,
        "text": write_text(&block.text),
    })
}

fn read_block(value: &Value) -> Read<Arc<DocumentBlock>> {
    Ok(Arc::new(DocumentBlock {
        id: block_id(&value["id"])?,
        kind: read_kind(&value["kind"])?,
        depth: depth(&value["depth"])?,
        text: read_text(&value["text"])?,
    }))
}

fn write_rich(change: &RichDelta) -> Value {
    let style = |s: &StyleChange| json!([s.range.start, s.range.end, write_style(&s.style), s.on]);
    json!({
        "words": write_delta(&change.words),
        "styles": change.styles.iter().map(style).collect::<Value>(),
    })
}

fn read_rich(value: &Value) -> Read<RichDelta> {
    let style = |value: &Value| {
        Ok(StyleChange {
            range: range(value)?,
            style: read_style(&value[2])?,
            on: value[3] == true,
        })
    };
    Ok(RichDelta {
        words: read_delta(&value["words"])?,
        styles: all(&value["styles"], style)?,
    })
}

fn write_change(change: &BlockChange) -> Value {
    let after = |after: &Option<BlockId>| after.map(name);
    let (what, more) = match change {
        BlockChange::Insert { block, after: at } => (
            "insert",
            json!({ "new": write_block(block), "after": after(at) }),
        ),
        BlockChange::Remove { after: at, .. } => ("remove", json!({ "after": after(at) })),
        BlockChange::Split {
            at,
            new,
            kind,
            depth,
            ..
        } => (
            "split",
            json!({ "at": at, "new": name(*new), "kind": write_kind(kind), "depth": depth }),
        ),
        BlockChange::Join { into, at, size, .. } => (
            "join",
            json!({ "into": name(*into), "at": at, "size": size }),
        ),
        BlockChange::Move { after: at, .. } => ("move", json!({ "after": after(at) })),
        BlockChange::Kind { kind, .. } => ("kind", json!({ "kind": write_kind(kind) })),
        BlockChange::Depth { depth, .. } => ("depth", json!({ "depth": depth })),
        BlockChange::Put(block) => ("put", json!({ "new": write_block(block) })),
        BlockChange::Write { cell, change, .. } => (
            "write",
            json!({ "cell": cell.map(|(row, column)| [row, column]), "change": write_rich(change) }),
        ),
        BlockChange::Lines {
            columns,
            at,
            gone,
            new,
            align,
            ..
        } => {
            let line = |line: &Vec<RichText>| line.iter().map(write_text).collect::<Value>();
            let align = align.iter().map(|align| write_align(*align));
            let new = new.iter().map(line).collect::<Value>();
            let align = align.collect::<Value>();
            (
                "lines",
                json!({ "columns": columns, "at": at, "gone": gone, "new": new, "align": align }),
            )
        }
        BlockChange::Align { column, align, .. } => (
            "align",
            json!({ "column": column, "align": write_align(*align) }),
        ),
        _ => return Value::Null,
    };
    json!({ "do": what, "block": name(change.block()), "with": more })
}

fn read_change(value: &Value) -> Read<BlockChange> {
    let block = block_id(&value["block"])?;
    let with = &value["with"];
    let after = || after_id(&with["after"]);
    Ok(match value["do"].as_str().unwrap_or_default() {
        "insert" => BlockChange::Insert {
            block: read_block(&with["new"])?,
            after: after()?,
        },
        "remove" => BlockChange::Remove {
            block,
            after: after()?,
        },
        "split" => BlockChange::Split {
            block,
            at: size(&with["at"])?,
            new: block_id(&with["new"])?,
            kind: read_kind(&with["kind"])?,
            depth: depth(&with["depth"])?,
        },
        "join" => BlockChange::Join {
            block,
            into: block_id(&with["into"])?,
            at: size(&with["at"])?,
            size: size(&with["size"])?,
        },
        "move" => BlockChange::Move {
            block,
            after: after()?,
        },
        "kind" => BlockChange::Kind {
            block,
            kind: read_kind(&with["kind"])?,
        },
        "depth" => BlockChange::Depth {
            block,
            depth: depth(&with["depth"])?,
        },
        "put" => BlockChange::Put(read_block(&with["new"])?),
        "write" => {
            let cell = &with["cell"];
            let place =
                (!cell.is_null()).then(|| Ok::<_, String>((size(&cell[0])?, size(&cell[1])?)));
            BlockChange::Write {
                block,
                cell: place.transpose()?,
                change: read_rich(&with["change"])?,
            }
        }
        "lines" => BlockChange::Lines {
            block,
            columns: with["columns"] == true,
            at: size(&with["at"])?,
            gone: size(&with["gone"])?,
            new: all(&with["new"], |line| all(line, read_text))?,
            align: all(&with["align"], read_align)?,
        },
        "align" => BlockChange::Align {
            block,
            column: size(&with["column"])?,
            align: read_align(&with["align"])?,
        },
        _ => return Err(wrong("change of a block")),
    })
}

impl Wire for JointBlocks {
    /// The blocks as everyone has them. `JointBlocks::document` is made for a reader and can differ.
    fn write(&self) -> Value {
        self.blocks()
            .iter()
            .map(|block| write_block(block))
            .collect()
    }

    fn read(value: &Value) -> Read<JointBlocks> {
        let blocks = all(value, read_block)?;
        JointBlocks::from_blocks(blocks, BlockLimits::default()).map_err(|_| wrong("document"))
    }

    fn write_change(change: &BlockChange) -> Value {
        write_change(change)
    }

    fn read_change(value: &Value) -> Read<BlockChange> {
        read_change(value)
    }
}
