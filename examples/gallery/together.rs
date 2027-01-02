//! The page `working-together`: two windows of two people with the same document and the same board
//! (`co-editing`). The gallery is the host and the server: it gives every message to both windows in
//! one order. A switch takes the second window off the network, so that both can change the same
//! thing at the same time.

use rune::{El, Tx, col, row, text};
use rune_kit_extended::model::base::{
    Edit, Id, People, Person, Presence, Received, Sent, Shared, Spot,
};
use rune_kit_extended::model::editor::{BlockChange, BlockLimits, JointBlocks};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl, Switch};
use rune_kit_extended::view::editor::{
    BlockEditor, BlockEditorEvent, BlockEditorState, read_blocks,
};
use rune_kit_extended::view::patterns::{
    Board, BoardCard, BoardColumn, BoardEvent, BoardState, KanbanBoard, PeopleBar, PeopleEvent,
};
use rune_kit_extended::view::tokens::Design;

use super::super::{Gallery, layout, phone, space};

const TEXT: &str = "\
# Move to the new office

The movers come on Friday at eight. Everyone packs their own desk.

- Order forty boxes
- Print a plan of the rooms

The old keys go back to the landlord on Monday.
";

/// The people of the page: one with an account, and one who only chose a name.
const PEOPLE: [(&str, &str); 2] = [("mira", "Mira Vale"), ("heron", "Blue Heron")];

type Moves = Edit<rune_kit_extended::view::patterns::CardMove, BoardCard>;

/// One of the two windows.
struct Window {
    document: BlockEditorState,
    board: BoardState,
    cards: Shared<Board>,
    /// Whether the list of the people is open.
    open: bool,
}

/// What the server passed on, in its order.
#[derive(Clone)]
enum Message {
    Document(Sent<BlockChange>),
    Board(Sent<Moves>),
}

/// The state of the page.
pub struct Both {
    windows: [Window; 2],
    order: Vec<Message>,
    /// How many messages each window has taken.
    read: [usize; 2],
    /// Whether the second window is on the network.
    online: bool,
    /// Whether the board shows instead of the document.
    on_board: bool,
    /// The window that a phone shows.
    front: usize,
}

fn board() -> Board {
    let columns = vec![
        BoardColumn::new("todo", "To do"),
        BoardColumn::new("doing", "Doing"),
        BoardColumn::new("done", "Done"),
    ];
    let cards = vec![
        BoardCard::new("boxes", "todo", "Order forty boxes"),
        BoardCard::new("plan", "todo", "Print the plan of the rooms"),
        BoardCard::new("movers", "doing", "Book the movers"),
        BoardCard::new("lease", "done", "Sign the lease"),
    ];
    // The columns and cards are fixed; an error would be one of this file.
    Board::new(columns.clone(), cards).unwrap_or_default()
}

impl Window {
    fn new(at: usize) -> Window {
        let (me, _) = PEOPLE[at];
        let all = PEOPLE.iter().enumerate();
        let all = all.map(|(at, (id, name))| Person::new(Id::new(*id), *name).tinted(at + 1));
        let people = People::new(Id::new(me), all.collect()).unwrap_or_default();
        let mut document = BlockEditorState::new(format!("{me}-notes"));
        let start = JointBlocks::new(read_blocks(TEXT).document, BlockLimits::default());
        let _ = document.share(Shared::new(Id::new(me), start));
        let cards = Shared::new(Id::new(me), board());
        let mut board = BoardState::new(format!("{me}-board"));
        board.set_board(cards.data().clone());
        document.presence_mut().set_people(people.clone());
        board.presence_mut().set_people(people);
        Window {
            document,
            board,
            cards,
            open: false,
        }
    }

    fn receive(&mut self, message: Message) {
        match message {
            Message::Document(message) => {
                let _ = self.document.receive(message);
            }
            Message::Board(message) => {
                if let Received::Others(_) = self.cards.receive(message) {
                    self.board.set_board(self.cards.data().clone());
                }
            }
        }
    }
}

impl Both {
    pub fn new() -> Both {
        Both {
            windows: [0, 1].map(Window::new),
            order: Vec::new(),
            read: [0; 2],
            online: true,
            on_board: false,
            front: 0,
        }
    }

    fn is_online(&self, at: usize) -> bool {
        at == 0 || self.online
    }

    /// Passes on what is new, as a server does, and then where everyone is.
    fn pass(&mut self) {
        loop {
            let before = self.order.len();
            for at in [0, 1]
                .into_iter()
                .filter(|at| self.is_online(*at))
                .collect::<Vec<_>>()
            {
                let window = &mut self.windows[at];
                let document = window.document.outgoing().map(Message::Document);
                let board = window.cards.outgoing().map(Message::Board);
                self.order.extend(document.into_iter().chain(board));
            }
            for at in 0..2 {
                while self.is_online(at)
                    && let Some(message) = self.order.get(self.read[at])
                {
                    self.read[at] += 1;
                    self.windows[at].receive(message.clone());
                }
            }
            if self.order.len() == before {
                break;
            }
        }
        for at in 0..2 {
            let other = &self.windows[1 - at];
            let there = |spot: Option<Spot>| spot.filter(|_| self.online);
            let spots = [there(other.document.spot()), there(other.board.spot())];
            let person = Id::new(PEOPLE[1 - at].0);
            let own = &mut self.windows[at];
            let [document, board] = spots;
            let _ = own.document.presence_mut().set(&person, document);
            let _ = own.board.presence_mut().set(&person, board);
        }
    }

    fn wrote(&mut self, at: usize, event: BlockEditorEvent) {
        if let BlockEditorEvent::Save { request, .. } = event {
            let _ = self.windows[at].document.saved(request);
        }
        self.pass();
    }

    fn moved(&mut self, at: usize, event: BoardEvent) {
        let window = &mut self.windows[at];
        if let BoardEvent::Proposed(proposal) = event {
            if window.cards.change(Edit::Change(proposal.change), false) {
                window.board.set_board(window.cards.data().clone());
                let _ = window.board.accept(proposal.number);
            } else {
                let reason = "Someone else took the card away";
                let _ = window.board.reject(proposal.number, reason);
            }
        }
        self.pass();
    }

    fn presence(&mut self, at: usize) -> &mut Presence {
        if self.on_board {
            self.windows[at].board.presence_mut()
        } else {
            self.windows[at].document.presence_mut()
        }
    }

    fn people(&mut self, at: usize, event: PeopleEvent) {
        match event {
            PeopleEvent::Opened(open) => self.windows[at].open = open,
            PeopleEvent::Hidden(hidden) => self.presence(at).set_hidden(hidden),
            PeopleEvent::Chosen(id) => {
                let spot = self.windows[at].board.presence().spot(&id).cloned();
                if let Some(spot) = spot.filter(|_| self.on_board) {
                    self.windows[at].board.select(&spot.item);
                }
                self.windows[at].open = false;
            }
            _ => {}
        }
        self.pass();
    }
}

/// The document of a window.
fn notes<const AT: usize>(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    BlockEditor::new(
        |s: &Gallery| &s.editors.both.windows[AT].document,
        |s: &mut Gallery| &mut s.editors.both.windows[AT].document,
    )
    .stacked(true)
    .save_button(false)
    .on_event(|s, event, _| s.editors.both.wrote(AT, event))
    .build(state, k, layer)
}

/// The board of a window.
fn cards<const AT: usize>(state: &Gallery, k: &Kit) -> El {
    KanbanBoard::new(
        |s: &Gallery| &s.editors.both.windows[AT].board,
        |s: &mut Gallery| &mut s.editors.both.windows[AT].board,
    )
    .editable(true)
    .on_event(|s: &mut Gallery, event, _: &mut Tx| s.editors.both.moved(AT, event))
    .build(state, k)
}

/// A window with the name of its user and the people who are there.
fn window<const AT: usize>(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    let both = &state.editors.both;
    let (id, name) = PEOPLE[AT];
    let own = &both.windows[AT];
    let presence = if both.on_board {
        own.board.presence()
    } else {
        own.document.presence()
    };
    let people = PeopleBar::new(format!("{id}-people"), presence)
        .open(own.open)
        .narrow(true)
        .on_event(|s: &mut Gallery, event, _| s.editors.both.people(AT, event))
        .build(k, layer);
    let title = if both.is_online(AT) {
        format!("Window of {name}")
    } else {
        format!("Window of {name}, offline")
    };
    let layout = space::of(k);
    let head = row()
        .self_stretch()
        .items_center()
        .justify_between()
        .px(layout.group)
        .py(layout.related)
        .child(front(state, k).unwrap_or_else(|| {
            text(title.clone())
                .font(k.ty.ui)
                .color(k.c.text_base)
                .selectable(true)
                .selection_color(k.selection())
        }))
        .child(people);
    let line = k.ext::<Design>().shape.line;
    let body = if both.on_board {
        col()
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .padding(layout.group)
            .child(cards::<AT>(state, k))
    } else {
        notes::<AT>(state, k, layer)
    };
    col()
        .role("group")
        .label(title)
        .min_w(0.0)
        .min_h(0.0)
        .radius(k.radius.xl)
        .fill(k.c.bg_base)
        .border(line, k.c.border_muted)
        .padding(line)
        .clip_rounded(k.radius.xl)
        .child(head)
        .child(col().self_stretch().h(line).fill(k.c.border_muted))
        .child(body)
}

/// The choice of the window on a phone, which shows one at a time.
fn front(state: &Gallery, k: &Kit) -> Option<El> {
    let names = PEOPLE.map(|(_, name)| name);
    phone::compact(k).on.then(|| {
        SegmentedControl::new(&names, Some(state.editors.both.front))
            .key("together/front")
            .label("The window that shows")
            .on_pick(|s: &mut Gallery, at, _| s.editors.both.front = at)
            .build(k)
    })
}

/// The page; the menus of the editors and the lists of people go to `layer`.
pub fn page(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    let both = &state.editors.both;
    let what = SegmentedControl::new(&["Document", "Board"], Some(usize::from(both.on_board)))
        .key("together/what")
        .segment_key(1, "together/board")
        .label("What both change")
        .on_pick(|s: &mut Gallery, at, _| s.editors.both.on_board = at == 1);
    let what = layout::choice(k, what, 180.0).build(k);
    let network = Switch::new(both.online)
        .key("together/online")
        .label("Blue Heron is online")
        .on_toggle(|s: &mut Gallery| {
            s.editors.both.online = !s.editors.both.online;
            s.editors.both.pass();
        })
        .build(k);
    let items = [what, network];
    let gap = space::of(k).group;
    if phone::compact(k).on {
        let shown = if both.front == 0 {
            window::<0>(state, k, layer)
        } else {
            window::<1>(state, k, layer)
        };
        return col()
            .w_full()
            .gap(gap)
            // The window first, or it begins in the lower half of the phone.
            .child(shown.w_full().h(PART))
            .child(layout::controls(k, items));
    }
    let narrow = state.room.get() < space::NARROW;
    let place = if narrow { col() } else { row() };
    let part = |window: El| {
        let window = window.self_stretch().grow(1.0);
        if narrow { window.h(0.0) } else { window.w(0.0) }
    };
    let windows = place
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .gap(gap)
        .child(part(window::<0>(state, k, layer)))
        .child(part(window::<1>(state, k, layer)));
    layout::work(k, Some(layout::controls(k, items)), windows, None)
}

/// The height of a window on a phone, in points.
const PART: f32 = 440.0;
