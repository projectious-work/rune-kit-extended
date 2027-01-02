//! A window of one person: a document, notes in Markdown, a board and a canvas, which everyone at the
//! server changes together.

use std::net::SocketAddr;
use std::sync::mpsc::Sender;
use std::time::Duration;

use rune::{Cx, El, Tx, col, row, text};
use rune_kit_extended::model::base::{Edit, Id, People, Person, Presence, Received, Shared};
use rune_kit_extended::model::canvas::Canvas;
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit, SegmentedControl, Switch};
use rune_kit_extended::view::canvas::{CanvasEvent, CanvasState, CanvasView};
use rune_kit_extended::view::editor::{
    BlockEditor, BlockEditorEvent, BlockEditorState, MarkdownEditor, MarkdownEditorEvent,
    MarkdownEditorState,
};
use rune_kit_extended::view::patterns::{
    Board, BoardCard, BoardEvent, BoardState, ConnectionState, ConnectionStatus, KanbanBoard,
    PeopleBar, PeopleEvent,
};
use rune_kit_extended::view::tokens::Design;
use serde_json::{Value, json};

use super::lines;
use super::link::{Link, News, Wake};
use super::wire::{At, Message, Read, Room, Thing, VERSION, id, list, number, words, wrong};

/// The least time between two lines about where the user is, in seconds.
const TELL: f64 = 0.08;
/// The names of the things on their tabs.
const TABS: [&str; 4] = ["Document", "Notes", "Board", "Canvas"];

/// The place that the server gave this window.
struct Seat {
    window: Id,
    key: String,
    run: String,
    /// How many messages of the order it has taken.
    read: u64,
}

/// The state of a window.
pub struct Desk {
    name: String,
    kit: Kit,
    link: Link,
    /// Where lines go while the connection is there.
    send: Option<Sender<String>>,
    seat: Option<Seat>,
    /// Whether the server has said welcome on this connection.
    online: bool,
    /// Whether the user took the window off the network.
    off: bool,
    pub shown: Thing,
    pub document: BlockEditorState,
    pub notes: MarkdownEditorState,
    pub cards: Shared<Board>,
    board: BoardState,
    pub canvas: CanvasState,
    people: People,
    /// Whether the list of the people is open.
    open: bool,
    /// How many cards this window has made.
    made: u32,
    /// What the others know of where the user is, and since when.
    told: Option<At>,
    told_at: f64,
    /// Something that the user has to know.
    said: Option<String>,
}

impl Desk {
    /// A window for someone with this name, which looks for its server.
    pub fn new(name: impl Into<String>, server: SocketAddr, dark: bool, wake: Wake) -> Desk {
        Desk {
            name: name.into(),
            kit: Design::look(Kit::neutral(dark)),
            link: Link::open(server, wake),
            send: None,
            seat: None,
            online: false,
            off: false,
            shown: Thing::Document,
            document: BlockEditorState::new("document"),
            notes: MarkdownEditorState::new("notes"),
            cards: Shared::new(Id::new("nobody"), Board::default()),
            board: BoardState::new("board"),
            canvas: CanvasState::new(Canvas::new()),
            people: People::default(),
            open: false,
            made: 0,
            told: None,
            told_at: f64::NEG_INFINITY,
            said: None,
        }
    }

    #[allow(dead_code, reason = "the tests ask")]
    pub fn is_online(&self) -> bool {
        self.online
    }

    /// Whether everyone has all changes of the user.
    pub fn is_settled(&self) -> bool {
        self.document.shared().is_none_or(Shared::is_settled)
            && self.notes.shared().is_none_or(Shared::is_settled)
            && self.cards.is_settled()
            && self.canvas.is_settled()
    }

    /// The people who are there now.
    #[allow(dead_code, reason = "the tests ask")]
    pub fn people(&self) -> &People {
        &self.people
    }

    #[allow(dead_code, reason = "the tests ask")]
    pub fn said(&self) -> Option<&str> {
        self.said.as_deref()
    }

    #[allow(dead_code, reason = "the tests do it")]
    pub fn link(&self) -> &Link {
        &self.link
    }

    /// Takes the window off the network, or back.
    pub fn set_off(&mut self, off: bool) {
        self.off = off;
        self.link.set_off(off);
    }

    /// Takes what came, and sends what is new. `now` is a time in seconds that only grows. Gives whether
    /// something is different, and when it has to be called again at the latest.
    pub fn turn(&mut self, now: f64) -> (bool, Option<f64>) {
        let mut changed = false;
        while let Some(news) = self.link.next() {
            changed = true;
            match news {
                News::Open(send) => {
                    self.send = Some(send);
                    self.hello();
                }
                News::Line(line) => {
                    if let Err(reason) = self.take(&line, now) {
                        self.start_over(format!("The server sent something wrong: {reason}"));
                    }
                }
                News::Closed => {
                    self.send = None;
                    self.online = false;
                    // Nobody knows where the others are.
                    self.set_people(Vec::new());
                }
            }
        }
        if self.online {
            self.publish();
        }
        let pointers = self
            .canvas
            .rest(now)
            .filter(|_| self.shown == Thing::Canvas);
        let wait = [self.tell(now), pointers].into_iter().flatten();
        (changed, wait.reduce(f64::min))
    }

    fn line(&self, line: String) {
        // Without a connection, what is lost is sent once more when it is there again.
        if let Some(send) = &self.send {
            let _ = send.send(line);
        }
    }

    fn hello(&self) {
        let again = self.seat.as_ref().map(|seat| {
            json!({
                "window": seat.window.as_str(),
                "key": seat.key,
                "run": seat.run,
                "read": seat.read,
            })
        });
        let name = &self.name;
        let line = json!({ "type": "hello", "version": VERSION, "name": name, "again": again });
        self.line(line.to_string());
    }

    fn take(&mut self, line: &str, now: f64) -> Read<()> {
        let line: Value = serde_json::from_str(line).map_err(|_| wrong("line"))?;
        match line["type"].as_str().unwrap_or_default() {
            "welcome" => self.begin(&line)?,
            "again" => {
                self.online = true;
                self.told = None;
                // What was on its way may have been lost. What was not counts once.
                let again = [
                    self.document
                        .shared()
                        .and_then(Shared::again)
                        .map(Message::Document),
                    self.notes
                        .shared()
                        .and_then(Shared::again)
                        .map(Message::Notes),
                    self.cards.again().map(Message::Board),
                    self.canvas.again().map(Message::Canvas),
                ];
                for message in again.into_iter().flatten() {
                    self.line(message.line());
                }
            }
            "change" => {
                self.receive(Message::read(&line)?)?;
                if let Some(seat) = &mut self.seat {
                    seat.read += 1;
                }
                // The next changes may go now.
                self.publish();
            }
            "at" => self.place(&id(&line["who"])?, At::read(&line)?, now),
            "people" => {
                let person = |value: &Value| Ok((id(&value[0])?, words(&value[1])?));
                let people = list(&line["people"])?.iter().map(person);
                self.set_people(people.collect::<Read<_>>()?);
            }
            "refused" => {
                // The server and this window do not agree, so the window begins anew.
                self.seat = None;
                let reason = words(&line["reason"])?;
                self.said = Some(format!("The server refused something: {reason}."));
            }
            _ => return Err(wrong("line")),
        }
        Ok(())
    }

    /// Takes everything as the server has it.
    fn begin(&mut self, line: &Value) -> Read<()> {
        let run = words(&line["run"])?;
        let before = self.seat.take().map(|seat| seat.run);
        if before.is_some_and(|before| before != run) {
            self.said = Some("The server began anew. What was here before is gone.".into());
        } else if !self.is_settled() && self.said.is_none() {
            let lost = "You were away for too long. Your last changes did not reach the server and are gone.";
            self.said = Some(lost.into());
        }
        let window = id(&line["window"])?;
        let room = Room::read(&window, &line["room"])?;
        self.seat = Some(Seat {
            window: window.clone(),
            key: words(&line["key"])?,
            run,
            read: number(&line["read"])?,
        });
        let long = |error: rune_kit_extended::model::base::ModelError| error.to_string();
        self.document.share(room.document).map_err(long)?;
        self.notes.share(room.notes).map_err(long)?;
        self.canvas.join(window, room.canvas.snapshot());
        self.cards = room.board;
        self.board.set_board(self.cards.data().clone());
        self.online = true;
        self.told = None;
        Ok(())
    }

    fn receive(&mut self, message: Message) -> Read<()> {
        let gap = match message {
            Message::Document(sent) => {
                matches!(self.document.receive(sent), None | Some(Received::Gap))
            }
            Message::Notes(sent) => matches!(self.notes.receive(sent), None | Some(Received::Gap)),
            Message::Board(sent) => {
                let received = self.cards.receive(sent);
                // The editors and the canvas say it themselves.
                if self.cards.lost() {
                    self.said =
                        Some("A change of yours no longer fits the board and is gone.".into());
                }
                if matches!(received, Received::Others(_)) {
                    self.board.set_board(self.cards.data().clone());
                }
                matches!(received, Received::Gap)
            }
            Message::Canvas(sent) => matches!(self.canvas.receive(sent), Received::Gap),
        };
        if gap {
            return Err("a message before this one never came".into());
        }
        Ok(())
    }

    /// Sends the changes of the user, one message of each thing at a time.
    fn publish(&mut self) {
        let all = [
            self.document.outgoing().map(Message::Document),
            self.notes.outgoing().map(Message::Notes),
            self.cards.outgoing().map(Message::Board),
            self.canvas.outgoing().map(Message::Canvas),
        ];
        for message in all.into_iter().flatten() {
            let line = message.line();
            // The server would close the connection, and the message would come again and again.
            if line.len() as u64 >= lines::TO_SERVER {
                let what = "Your last change was too large for the server. It and what you did after it are gone.";
                self.start_over(what.into());
                return;
            }
            self.line(line);
        }
    }

    /// Gives up what the server does not have and takes everything from it anew.
    fn start_over(&mut self, why: String) {
        self.said = Some(why);
        self.seat = None;
        self.send = None;
        self.online = false;
        self.link.set_off(self.off);
    }

    /// Says where the user is, but not too often. Gives how long the next time has to wait.
    fn tell(&mut self, now: f64) -> Option<f64> {
        if !self.online {
            return None;
        }
        let at = match self.shown {
            Thing::Document => At::Spot(Thing::Document, self.document.spot()),
            Thing::Notes => At::Spot(Thing::Notes, Some(self.notes.spot())),
            Thing::Board => At::Spot(Thing::Board, self.board.spot()),
            Thing::Canvas => At::Canvas(self.canvas.spot()),
        };
        if self.told.as_ref() == Some(&at) {
            return None;
        }
        let wait = self.told_at + TELL;
        if now < wait {
            return Some(wait);
        }
        self.line(at.line(None));
        self.told = Some(at);
        self.told_at = now;
        None
    }

    /// Someone is somewhere else, and so no longer where they were.
    fn place(&mut self, who: &Id, at: At, now: f64) {
        let thing = at.thing();
        let (spot, canvas) = match at {
            At::Spot(_, spot) => (spot, None),
            At::Canvas(spot) => (None, Some(spot)),
        };
        let of = |own| spot.clone().filter(|_| own == thing);
        // A name that is too long shows nowhere.
        let _ = self.document.presence_mut().set(who, of(Thing::Document));
        let _ = self.notes.presence_mut().set(who, of(Thing::Notes));
        let _ = self.board.presence_mut().set(who, of(Thing::Board));
        let _ = self.canvas.set_spot(who, canvas, now);
    }

    fn set_people(&mut self, people: Vec<(Id, String)>) {
        let me = self.seat.as_ref().map(|seat| seat.window.clone());
        let tint = |window: &Id| window.as_str()[1..].parse().unwrap_or(0);
        let all = people.into_iter().map(|(window, name)| {
            let tint = tint(&window);
            Person::new(window, name).tinted(tint)
        });
        let me = me.unwrap_or_else(|| Id::new("nobody"));
        self.people = People::new(me, all.collect()).unwrap_or_default();
        self.document.presence_mut().set_people(self.people.clone());
        self.notes.presence_mut().set_people(self.people.clone());
        self.board.presence_mut().set_people(self.people.clone());
        self.canvas.set_people(self.people.clone());
    }

    fn presence(&mut self) -> &mut Presence {
        match self.shown {
            Thing::Notes => self.notes.presence_mut(),
            Thing::Board => self.board.presence_mut(),
            Thing::Document | Thing::Canvas => self.document.presence_mut(),
        }
    }

    fn moved(&mut self, event: BoardEvent) {
        let BoardEvent::Proposed(proposal) = event else {
            return;
        };
        if self.cards.change(Edit::Change(proposal.change), false) {
            self.board.set_board(self.cards.data().clone());
            let _ = self.board.accept(proposal.number);
        } else {
            let _ = self
                .board
                .reject(proposal.number, "Someone else took the card away");
        }
    }

    /// A new card at the end of the first column.
    pub fn add_card(&mut self) {
        let Some(seat) = &self.seat else {
            return;
        };
        self.made += 1;
        // No other window gives this name.
        let name = format!("{}-{}", seat.window, self.made);
        let title = format!("Card {} of {}", self.made, self.name);
        let record = BoardCard::new(name, "todo", title);
        let before = None;
        if self.cards.change(Edit::Put { record, before }, false) {
            self.board.set_board(self.cards.data().clone());
        }
    }

    fn heard(&mut self, event: PeopleEvent) {
        match event {
            PeopleEvent::Opened(open) => self.open = open,
            PeopleEvent::Hidden(hidden) => self.presence().set_hidden(hidden),
            PeopleEvent::Chosen(who) => {
                let spot = self.board.presence().spot(&who).cloned();
                if let Some(spot) = spot.filter(|_| self.shown == Thing::Board) {
                    self.board.select(&spot.item);
                }
                self.open = false;
            }
            _ => {}
        }
    }
}

/// The thing that shows.
fn thing(s: &Desk, k: &Kit, layer: &mut Vec<El>) -> El {
    match s.shown {
        Thing::Document => BlockEditor::new(|s: &Desk| &s.document, |s: &mut Desk| &mut s.document)
            .stacked(true)
            .save_button(false)
            .on_event(|s, event, _| {
                if let BlockEditorEvent::Save { request, .. } = event {
                    let _ = s.document.saved(request);
                }
            })
            .build(s, k, layer),
        Thing::Notes => MarkdownEditor::new(|s: &Desk| &s.notes, |s: &mut Desk| &mut s.notes)
            .save_button(false)
            .on_event(|s, event, _| {
                if let MarkdownEditorEvent::Save { request, .. } = event {
                    let _ = s.notes.saved(request);
                }
            })
            .build(s, k, layer),
        Thing::Board => KanbanBoard::new(|s: &Desk| &s.board, |s: &mut Desk| &mut s.board)
            .editable(true)
            .on_event(|s: &mut Desk, event, _| s.moved(event))
            .build(s, k),
        Thing::Canvas => CanvasView::new(
            "canvas",
            "Canvas",
            |s: &Desk| &s.canvas,
            |s: &mut Desk| &mut s.canvas,
        )
        .on_event(|_: &mut Desk, _: CanvasEvent, _| {})
        .build_in(s, k, layer),
    }
}

/// What stands above the thing.
fn head(s: &Desk, k: &Kit, layer: &mut Vec<El>) -> El {
    let space = k.ext::<Design>().spacing();
    let at = Thing::ALL.iter().position(|thing| *thing == s.shown);
    let tabs = SegmentedControl::new(&TABS, at)
        .key("tabs")
        .label("What shows")
        .width(Some(360.0))
        .on_pick(|s: &mut Desk, at, _| {
            s.shown = Thing::ALL.get(at).copied().unwrap_or(s.shown);
            s.open = false;
        })
        .build(k);
    let card = Button::new("Add card")
        .control_size(ControlSize::Regular)
        .on_press(Desk::add_card)
        .build(k)
        .key("add-card");
    let network = Switch::new(!s.off)
        .key("network")
        .label("Network")
        .on_toggle(|s: &mut Desk| s.set_off(!s.off))
        .build(k);
    let presence = match s.shown {
        Thing::Document => Some(s.document.presence()),
        Thing::Notes => Some(s.notes.presence()),
        Thing::Board => Some(s.board.presence()),
        // The canvas has its own list.
        Thing::Canvas => None,
    };
    let people = presence.map(|presence| {
        PeopleBar::new("people", presence)
            .open(s.open)
            .narrow(true)
            .on_event(|s: &mut Desk, event, _| s.heard(event))
            .build(k, layer)
    });
    row()
        .self_stretch()
        .items_center()
        .gap(space.group)
        .child(tabs)
        .children((s.shown == Thing::Board).then_some(card))
        .child(col().grow(1.0))
        .child(network)
        .children(people)
}

fn label(k: &Kit, words: impl Into<String>) -> El {
    text(words.into())
        .font(k.ty.ui)
        .color(k.c.text_base)
        .selectable(true)
        .selection_color(k.selection())
}

/// The window.
pub fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let k = &s.kit;
    let space = k.ext::<Design>().spacing();
    let mut layer = Vec::new();
    let head = head(s, k, &mut layer);
    let state = match (s.online, s.off) {
        (true, _) => None,
        (false, true) => Some(ConnectionState::Offline),
        (false, false) => Some(ConnectionState::Connecting),
    };
    let state = state.map(|state| {
        ConnectionStatus::new("connection", state)
            .detail("You can go on. Your changes reach the others when the server is there again.")
            .on_retry(|s: &mut Desk, _| s.set_off(false))
            .build(k)
    });
    let said = s.said.clone().map(|said| {
        let close = Button::new("OK")
            .control_size(ControlSize::Regular)
            .on_press(|s: &mut Desk| s.said = None)
            .build(k)
            .key("said");
        row()
            .self_stretch()
            .items_center()
            .gap(space.group)
            .child(label(k, said))
            .child(close)
    });
    // Before the first welcome there is nothing to change.
    let body = s.seat.is_some().then(|| thing(s, k, &mut layer));
    let body = col().grow(1.0).min_h(0.0).self_stretch().children(body);
    col()
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .padding(space.group)
        .gap(space.group)
        .child(head)
        .children(state)
        .children(said)
        .child(body)
        .children(layer)
}

/// What a frame does: `turn`, and a further frame when it is due.
pub fn poll(s: &mut Desk, clock: f64, tx: &mut Tx) -> bool {
    let (changed, wait) = s.turn(clock);
    if let Some(wait) = wait {
        tx.wake_after(Duration::from_secs_f64((wait - clock).max(0.01)));
    }
    changed
}
