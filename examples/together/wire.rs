//! What goes over the network, one JSON object in each line. Only the canvas brings texts for its changes;
//! for the other components an application writes them itself, as here.

#[path = "wire/blocks.rs"]
mod blocks;

use std::fmt::Display;

use rune_kit_extended::model::base::{Edit, Id, Joint, Received, Sent, Shared, Snapshot, Spot};
use rune_kit_extended::model::canvas::{
    Canvas, CanvasChange, CanvasSpot, read_message, read_snapshot, read_spot, write_message,
    write_snapshot, write_spot,
};
use rune_kit_extended::model::editor::{
    BlockChange, BlockDocument, BlockLimits, JointBlocks, JointText, TextDelta, TextPart,
};
use rune_kit_extended::view::patterns::{Board, BoardCard, BoardColumn, CardMove, Place};
use serde_json::{Map, Value, json};

/// The version of these lines.
pub const VERSION: u64 = 1;
/// The most changes of one message, as the library takes them (`COE-037`).
const CHANGES: usize = 200;
/// The most bytes of a name that stands for something.
const NAME: usize = 200;
/// The most bytes of the Markdown text. Every window and the server need the same.
const TEXT: usize = 1_048_576;

/// What was read, or what is wrong with it.
pub type Read<T> = Result<T, String>;
/// A change of the board.
pub type Moves = Edit<CardMove, BoardCard>;

/// What people work on together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Document,
    Notes,
    Board,
    Canvas,
}

impl Thing {
    pub const ALL: [Thing; 4] = [Thing::Document, Thing::Notes, Thing::Board, Thing::Canvas];

    pub fn name(self) -> &'static str {
        match self {
            Thing::Document => "document",
            Thing::Notes => "notes",
            Thing::Board => "board",
            Thing::Canvas => "canvas",
        }
    }

    pub fn read(value: &Value) -> Read<Thing> {
        let found = Thing::ALL.into_iter().find(|thing| value == thing.name());
        found.ok_or_else(|| wrong("thing"))
    }
}

pub fn wrong(what: impl Display) -> String {
    format!("not a valid {what}")
}

pub fn id(value: &Value) -> Read<Id> {
    let text = value.as_str().filter(|t| !t.is_empty() && t.len() <= NAME);
    text.map(Id::new).ok_or_else(|| wrong("name"))
}

fn maybe(value: &Value) -> Read<Option<Id>> {
    (!value.is_null()).then(|| id(value)).transpose()
}

pub fn number(value: &Value) -> Read<u64> {
    value.as_u64().ok_or_else(|| wrong("number"))
}

fn size(value: &Value) -> Read<usize> {
    usize::try_from(number(value)?).map_err(|_| wrong("number"))
}

pub fn words(value: &Value) -> Read<String> {
    value
        .as_str()
        .map(String::from)
        .ok_or_else(|| wrong("text"))
}

pub fn list(value: &Value) -> Read<&[Value]> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| wrong("list"))
}

/// A list of which each entry is read alike.
fn all<T>(value: &Value, read: impl Fn(&Value) -> Read<T>) -> Read<Vec<T>> {
    list(value)?.iter().map(read).collect()
}

/// Data of several people with a text for it and for its changes.
trait Wire: Joint {
    fn write(&self) -> Value;
    fn read(value: &Value) -> Read<Self>;
    fn write_change(change: &Self::Change) -> Value;
    fn read_change(value: &Value) -> Read<Self::Change>;
}

fn write_changes<T: Wire>(changes: &[T::Change]) -> Value {
    changes.iter().map(T::write_change).collect()
}

fn write_sent<T: Wire>(sent: &Sent<T::Change>) -> Value {
    json!({
        "site": sent.site.as_str(),
        "number": sent.number,
        "base": sent.base,
        "changes": write_changes::<T>(&sent.changes),
    })
}

fn read_sent<T: Wire>(value: &Value) -> Read<Sent<T::Change>> {
    if list(&value["changes"])?.len() > CHANGES {
        return Err("too many changes in one message".into());
    }
    Ok(Sent {
        site: id(&value["site"])?,
        number: number(&value["number"])?,
        base: number(&value["base"])?,
        changes: all(&value["changes"], T::read_change)?,
    })
}

fn write_start<T: Wire>(start: &Snapshot<T>) -> Value {
    let numbers = start.numbers.iter();
    let numbers = numbers.map(|(site, number)| (site.to_string(), json!(number)));
    json!({
        "data": start.data.write(),
        "version": start.version,
        "recent": start.recent.iter().map(|step| write_changes::<T>(step)).collect::<Vec<_>>(),
        "numbers": numbers.collect::<Map<_, _>>(),
    })
}

fn read_start<T: Wire>(value: &Value) -> Read<Snapshot<T>> {
    let numbers = value["numbers"].as_object();
    let numbers = numbers.ok_or_else(|| wrong("list of windows"))?.iter();
    let numbers = numbers.map(|(site, value)| Ok((Id::new(site.as_str()), number(value)?)));
    Ok(Snapshot {
        data: T::read(&value["data"])?,
        version: number(&value["version"])?,
        recent: all(&value["recent"], |step| all(step, T::read_change))?,
        numbers: numbers.collect::<Read<_>>()?,
    })
}

/// A change of a text: a number for what stays, a negative one for what goes, and words that come.
fn write_delta(delta: &TextDelta) -> Value {
    let part = |part: &TextPart| match part {
        TextPart::Keep(count) => json!(count),
        TextPart::Cut(count) => json!(-i64::try_from(*count).unwrap_or(i64::MAX)),
        TextPart::Put(words) => json!(words),
    };
    delta.parts().iter().map(part).collect()
}

fn read_delta(value: &Value) -> Read<TextDelta> {
    let part = |value: &Value| {
        if let Some(words) = value.as_str() {
            return Ok(TextPart::Put(words.into()));
        }
        let count = value.as_i64().ok_or_else(|| wrong("part of a text"))?;
        let size = usize::try_from(count.unsigned_abs()).map_err(|_| wrong("number"))?;
        Ok(if count < 0 {
            TextPart::Cut(size)
        } else {
            TextPart::Keep(size)
        })
    };
    Ok(TextDelta::new(all(value, part)?))
}

impl Wire for JointText {
    fn write(&self) -> Value {
        json!(self.text())
    }

    fn read(value: &Value) -> Read<JointText> {
        Ok(JointText::new(words(value)?, TEXT))
    }

    fn write_change(change: &TextDelta) -> Value {
        write_delta(change)
    }

    fn read_change(value: &Value) -> Read<TextDelta> {
        read_delta(value)
    }
}

fn write_card(card: &BoardCard) -> Value {
    json!({
        "id": card.id.as_str(),
        "column": card.column.as_str(),
        "title": card.title,
        "assignee": card.assignee,
        "labels": card.labels,
        "due": card.due,
        "lane": card.lane.as_ref().map(Id::as_str),
    })
}

fn read_card(value: &Value) -> Read<BoardCard> {
    let some = |value: &Value| (!value.is_null()).then(|| words(value)).transpose();
    Ok(BoardCard {
        id: id(&value["id"])?,
        column: id(&value["column"])?,
        title: words(&value["title"])?,
        assignee: some(&value["assignee"])?,
        labels: all(&value["labels"], words)?,
        due: some(&value["due"])?,
        lane: maybe(&value["lane"])?,
    })
}

fn write_place(place: &Place) -> Value {
    json!({
        "column": place.column.as_str(),
        "lane": place.lane.as_ref().map(Id::as_str),
        "before": place.before.as_ref().map(Id::as_str),
    })
}

fn read_place(value: &Value) -> Read<Place> {
    Ok(Place {
        column: id(&value["column"])?,
        lane: maybe(&value["lane"])?,
        before: maybe(&value["before"])?,
    })
}

/// A board without lanes.
impl Wire for Board {
    fn write(&self) -> Value {
        let column = |c: &BoardColumn| json!([c.id.as_str(), c.title, c.limit]);
        json!({
            "columns": self.columns().iter().map(column).collect::<Vec<_>>(),
            "cards": self.cards().iter().map(write_card).collect::<Vec<_>>(),
        })
    }

    fn read(value: &Value) -> Read<Board> {
        let column = |value: &Value| {
            let limit = &value[2];
            let limit = (!limit.is_null()).then(|| {
                let limit = number(limit)?;
                u32::try_from(limit).map_err(|_| wrong("limit"))
            });
            Ok(BoardColumn {
                id: id(&value[0])?,
                title: words(&value[1])?,
                limit: limit.transpose()?,
            })
        };
        let columns = all(&value["columns"], column)?;
        let cards = all(&value["cards"], read_card)?;
        Board::new(columns, cards).map_err(|error| error.to_string())
    }

    fn write_change(change: &Moves) -> Value {
        match change {
            Edit::Change(CardMove { card, from, to }) => json!({
                "move": card.as_str(), "from": write_place(from), "to": write_place(to),
            }),
            Edit::Put { record, before } => json!({
                "put": write_card(record), "before": before.as_ref().map(Id::as_str),
            }),
            Edit::Take(card) => json!({ "take": card.as_str() }),
        }
    }

    fn read_change(value: &Value) -> Read<Moves> {
        if !value["move"].is_null() {
            return Ok(Edit::Change(CardMove {
                card: id(&value["move"])?,
                from: read_place(&value["from"])?,
                to: read_place(&value["to"])?,
            }));
        }
        if !value["put"].is_null() {
            return Ok(Edit::Put {
                record: read_card(&value["put"])?,
                before: maybe(&value["before"])?,
            });
        }
        Ok(Edit::Take(id(&value["take"])?))
    }
}

/// The texts of the canvas are JSON already.
fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_default()
}

/// Changes of one of the things on their way.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Document(Sent<BlockChange>),
    Notes(Sent<TextDelta>),
    Board(Sent<Moves>),
    Canvas(Sent<CanvasChange>),
}

impl Message {
    pub fn thing(&self) -> Thing {
        match self {
            Message::Document(_) => Thing::Document,
            Message::Notes(_) => Thing::Notes,
            Message::Board(_) => Thing::Board,
            Message::Canvas(_) => Thing::Canvas,
        }
    }

    /// The window that says it has sent it.
    pub fn site(&self) -> &Id {
        match self {
            Message::Document(sent) => &sent.site,
            Message::Notes(sent) => &sent.site,
            Message::Board(sent) => &sent.site,
            Message::Canvas(sent) => &sent.site,
        }
    }

    /// The line for it.
    pub fn line(&self) -> String {
        let message = match self {
            Message::Document(sent) => write_sent::<JointBlocks>(sent),
            Message::Notes(sent) => write_sent::<JointText>(sent),
            Message::Board(sent) => write_sent::<Board>(sent),
            Message::Canvas(sent) => parsed(&write_message(sent)),
        };
        json!({ "type": "change", "of": self.thing().name(), "message": message }).to_string()
    }

    pub fn read(line: &Value) -> Read<Message> {
        let value = &line["message"];
        Ok(match Thing::read(&line["of"])? {
            Thing::Document => Message::Document(read_sent::<JointBlocks>(value)?),
            Thing::Notes => Message::Notes(read_sent::<JointText>(value)?),
            Thing::Board => Message::Board(read_sent::<Board>(value)?),
            Thing::Canvas => {
                let sent = read_message(&value.to_string());
                Message::Canvas(sent.map_err(|error| error.to_string())?)
            }
        })
    }
}

/// Where someone is.
#[derive(Clone, Debug, PartialEq)]
pub enum At {
    /// In the document, the notes or the board.
    Spot(Thing, Option<Spot>),
    Canvas(CanvasSpot),
}

impl At {
    pub fn thing(&self) -> Thing {
        match self {
            At::Spot(thing, _) => *thing,
            At::Canvas(_) => Thing::Canvas,
        }
    }

    /// The line for it. The server adds `who` it is.
    pub fn line(&self, who: Option<&Id>) -> String {
        let spot = match self {
            At::Spot(_, spot) => spot.as_ref().map(|spot| {
                json!({
                    "item": spot.item.as_str(),
                    "part": spot.part.as_ref().map(Id::as_str),
                    "text": spot.text,
                    "writing": spot.writing,
                })
            }),
            At::Canvas(spot) => Some(parsed(&write_spot(spot))),
        };
        let who = who.map(Id::as_str);
        json!({ "type": "at", "of": self.thing().name(), "spot": spot, "who": who }).to_string()
    }

    pub fn read(line: &Value) -> Read<At> {
        let value = &line["spot"];
        let thing = Thing::read(&line["of"])?;
        if thing == Thing::Canvas {
            let spot = read_spot(&value.to_string()).map_err(|error| error.to_string())?;
            return Ok(At::Canvas(spot));
        }
        if value.is_null() {
            return Ok(At::Spot(thing, None));
        }
        let text = &value["text"];
        let ends = (!text.is_null()).then(|| Ok::<_, String>([size(&text[0])?, size(&text[1])?]));
        let spot = Spot {
            item: id(&value["item"])?,
            part: maybe(&value["part"])?,
            text: ends.transpose()?,
            writing: value["writing"] == true,
        };
        Ok(At::Spot(thing, Some(spot)))
    }
}

/// All the things as one of those who work on them has them: the server, or a window that begins.
#[derive(Clone, Debug)]
pub struct Room {
    pub document: Shared<JointBlocks>,
    pub notes: Shared<JointText>,
    pub board: Shared<Board>,
    pub canvas: Shared<Canvas>,
}

/// What became of a message, without its changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// It goes to everyone.
    Passes,
    /// It was there before.
    Known,
    /// It does not belong to what is here.
    Gap,
}

fn taken<C>(received: &Received<C>) -> Taken {
    match received {
        // Who sent one too late has to hear of it.
        Received::Others(_) | Received::Own | Received::Late => Taken::Passes,
        Received::Known => Taken::Known,
        // Whatever else the library says, sending everything again is safe.
        _ => Taken::Gap,
    }
}

impl Room {
    /// The things with which everyone begins.
    pub fn new(site: &Id, document: BlockDocument, notes: &str, board: Board) -> Room {
        let document = JointBlocks::new(document, BlockLimits::default());
        Room {
            document: Shared::new(site.clone(), document),
            notes: Shared::new(site.clone(), JointText::new(notes, TEXT)),
            board: Shared::new(site.clone(), board),
            canvas: Shared::new(site.clone(), Canvas::new()),
        }
    }

    /// Everything, for someone who joins.
    pub fn write(&self) -> Value {
        json!({
            "document": write_start(&self.document.snapshot()),
            "notes": write_start(&self.notes.snapshot()),
            "board": write_start(&self.board.snapshot()),
            "canvas": parsed(&write_snapshot(&self.canvas.snapshot())),
        })
    }

    /// Joins as the window `site`.
    pub fn read(site: &Id, value: &Value) -> Read<Room> {
        let canvas = read_snapshot(&value["canvas"].to_string());
        let canvas = canvas.map_err(|error| error.to_string())?;
        Ok(Room {
            document: Shared::join(site.clone(), read_start(&value["document"])?),
            notes: Shared::join(site.clone(), read_start(&value["notes"])?),
            board: Shared::join(site.clone(), read_start(&value["board"])?),
            canvas: Shared::join(site.clone(), canvas),
        })
    }

    pub fn receive(&mut self, message: Message) -> Taken {
        match message {
            Message::Document(sent) => taken(&self.document.receive(sent)),
            Message::Notes(sent) => taken(&self.notes.receive(sent)),
            Message::Board(sent) => taken(&self.board.receive(sent)),
            Message::Canvas(sent) => taken(&self.canvas.receive(sent)),
        }
    }
}
