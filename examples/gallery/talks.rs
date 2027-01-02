//! The pages `talks` and `questions`: a made-up team that talks (`talks`), with channels, threads and
//! files, and a question with its answers. Nothing is sent: the gallery is the host, and the others
//! say what a button makes them say.

use rune::{El, col, row};
use rune_kit_extended::model::base::{Id, Person};
use rune_kit_extended::model::form::{Attachment, AttachmentState};
use rune_kit_extended::model::talk::{
    Answer, Question, Reaction, SendState, Talk, TalkKind, TalkMessage, TalkQuote, TalkReplies,
    TalkSection, TalkText,
};
use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::AttachmentEvent;
use rune_kit_extended::view::talk::{
    ChannelEvent, ChannelList, ChannelsState, DraftEvent, QuestionEvent, QuestionPage,
    QuestionState, TalkDraft, TalkEvent, TalkLimits, TalkRead, TalkState, TalkTarget, TalkView,
};

use super::patterns::button;
use super::{Gallery, layout, phone, space};

/// Saturday, 2 January 2027, 10:00 in Berlin.
const NOW: i64 = 1_798_880_400_000;
const MINUTE: i64 = 60_000;
/// The pages of older messages, and how many are on one.
const PAGES: usize = 3;
const PAGE: usize = 30;
/// The width of the list beside the messages, and of a thread.
const LIST: f32 = 250.0;
const THREAD: f32 = 360.0;
/// From this width of the page on a thread stands beside its conversation.
const WIDE: f32 = 1_050.0;

const PEOPLE: [(&str, &str); 4] = [
    ("mira", "Mira Vale"),
    ("ann", "Ann Lee"),
    ("bob", "Bob Kim"),
    ("cem", "Cem Aydin"),
];
/// What the others said before, one after the other.
const BEFORE: [&str; 7] = [
    "The truck from Kassel is an hour late.",
    "Thanks, I tell the warehouse.",
    "Do we have the signed copy of the contract?",
    "It is in the folder of the customer, together with the price list of last year.",
    "Lunch at twelve?",
    "Yes!",
    "The carrier asks for the volumes of December. I have them for two of the three sites and ask \
     for the third one today.",
];
/// What someone says when the button is pressed.
const NEWS: [(&str, &str); 3] = [
    ("ann", "The carrier has confirmed Monday."),
    ("bob", "Then I book the ramp for nine."),
    ("cem", "Good. I am there from eight on."),
];

fn person(id: &str) -> Person {
    let name = PEOPLE.iter().find(|(known, _)| *known == id);
    Person::new(Id::new(id), name.map_or(id, |(_, name)| name))
}

fn me() -> Id {
    Id::new("mira")
}

fn ago(minutes: i64) -> Instant {
    Instant::from_millis(NOW - minutes * MINUTE).unwrap_or(Instant::EPOCH)
}

fn zone() -> Zone {
    Zone::new("Europe/Berlin").unwrap_or_else(|_| Zone::utc())
}

/// A message, which its author may change and delete if it is the user.
fn message(id: &str, who: &str, minutes: i64, words: impl Into<TalkText>) -> TalkMessage {
    let own = who == "mira";
    TalkMessage::new(id, person(who), ago(minutes), words)
        .editable(own)
        .deletable(own)
}

/// The messages of the channel that is open at the start.
fn kassel() -> Vec<TalkMessage> {
    let asked = TalkText::new(
        "@Mira Vale, is the offer for Kassel out? The notes are at https://crm.example/offers/17",
    )
    .mention("@Mira Vale", "mira");
    let quote = TalkQuote::new(
        Id::new("k2"),
        "Mira Vale",
        "Almost. The prices for the second half are still open, because the carrier wants to see the volumes of December first.",
    );
    vec![
        message("k1", "ann", 1_410, asked).replies(TalkReplies::new(3).unread(1).last(ago(55))),
        message(
            "k2",
            "mira",
            1_402,
            "Almost. The prices for the second half are still open, because the carrier wants to \
             see the volumes of December first.",
        )
        .edited(true)
        .reactions(vec![
            Reaction::new("like", vec![person("ann"), person("mira")]),
            Reaction::new("done", vec![person("bob")]),
        ]),
        message("k3", "bob", 58, "Here are both files.").files(vec![
            Attachment::new("offer", "offer-kassel.pdf").detail("240 KB"),
            Attachment::new("volumes", "volumes.xlsx").detail("18 KB"),
        ]),
        message("k4", "bob", 57, "The second one is a draft."),
        message("k5", "ann", 48, "").deleted(true),
        message("k6", "ann", 46, "Thank you! Then we can send it today.").quote(quote),
        message("k7", "mira", 41, "It is out.").state(SendState::Failed("no connection".into())),
    ]
}

/// The answers to the first message, with that one.
fn thread_of(root: &TalkMessage) -> Vec<TalkMessage> {
    let mut all = vec![root.clone()];
    if let Some(message) = all.first_mut() {
        message.replies = None;
    }
    if root.id.as_str() == "k1" {
        all.extend([
            message("t1", "bob", 1_395, "Which notes do you mean?"),
            message("t2", "ann", 1_390, "Those of the visit in November."),
            message("t3", "bob", 55, "Found them."),
        ]);
    }
    all
}

/// A page of older messages; the first one is the newest page.
fn older(talk: &str, page: usize) -> Vec<TalkMessage> {
    let made = (0..PAGE).map(|at| {
        // Counted from the newest one back.
        let back = page * PAGE + PAGE - at;
        let who = PEOPLE[(back / 2) % PEOPLE.len()].0;
        let words = BEFORE[back % BEFORE.len()];
        let minutes = 2_900 + i64::try_from(back).unwrap_or(0) * 47;
        message(&format!("{talk}-old-{back}"), who, minutes, words)
    });
    made.collect()
}

fn sections() -> Vec<TalkSection> {
    let channel = |id: &str, name: &str| Talk::new(id, name, TalkKind::Channel);
    let direct = |id: &str| {
        let person = person(id);
        Talk::new(id, person.name(), TalkKind::Direct(person.clone()))
    };
    vec![
        TalkSection::new(
            "channels",
            "Channels",
            vec![
                channel("kassel", "Kassel"),
                channel("sales", "Sales").unread(3, 1),
                channel("lunch", "Lunch").unread(12, 0).muted(true),
                Talk::new("board", "Board", TalkKind::Private),
            ],
        ),
        TalkSection::new(
            "direct",
            "Direct messages",
            vec![
                direct("ann").online(true).unread(2, 2),
                direct("bob").online(true),
                direct("cem").online(false),
                Talk::new("trio", "Ann, Bob and you", TalkKind::Group),
            ],
        ),
    ]
}

/// One conversation with what the host knows of it.
struct Room {
    id: Id,
    name: String,
    talk: TalkState,
    /// How many pages of older messages came.
    pages: usize,
}

impl Room {
    fn new(talk: &Talk) -> Room {
        let id = talk.id.as_str();
        let limits = TalkLimits::default();
        let mut state = TalkState::new(format!("talk-{id}"), me(), zone(), limits);
        state.set_now(ago(0));
        let messages = if id == "kassel" {
            kassel()
        } else {
            older(id, 0)
        };
        // The made-up messages have identities of their own, so nothing is refused here or below.
        let _ = state.set_messages(messages, true);
        if id == "kassel" {
            state.set_unread(Some(Id::new("k3")));
            state.set_reads(vec![
                TalkRead::new(person("bob"), Id::new("k4")),
                TalkRead::new(person("ann"), Id::new("k6")),
            ]);
        }
        Room {
            id: talk.id.clone(),
            name: talk.name.clone(),
            talk: state,
            pages: usize::from(id != "kassel"),
        }
    }
}

/// The state of both pages.
pub struct Talks {
    list: ChannelsState,
    rooms: Vec<Room>,
    /// The room that is open.
    open: usize,
    /// The thread that is open, and the message it belongs to.
    thread: TalkState,
    root: Option<Id>,
    /// Whether the list is shown where there is room for one only.
    listed: bool,
    question: QuestionState,
    /// How many identities were given, for the next one.
    count: usize,
    news: usize,
    said: String,
}

impl Talks {
    pub fn new() -> Talks {
        let mut list = ChannelsState::new("talk-list", zone());
        list.set_now(ago(0));
        let _ = list.set_sections(sections());
        list.choose(Some(Id::new("kassel")));
        let talks = list.sections().iter().flat_map(|section| &section.talks);
        let rooms = talks.map(Room::new).collect();
        Talks {
            list,
            rooms,
            open: 0,
            thread: TalkState::new("talk-thread", me(), zone(), TalkLimits::default()),
            root: None,
            listed: false,
            question: question(),
            count: 0,
            news: 0,
            said: "A made-up team: nothing is sent.".into(),
        }
    }

    fn talk(&self) -> &TalkState {
        &self.rooms[self.open].talk
    }

    fn talk_mut(&mut self) -> &mut TalkState {
        &mut self.rooms[self.open].talk
    }

    fn next(&mut self) -> String {
        self.count += 1;
        format!("new-{}", self.count)
    }

    fn open(&mut self, id: &Id) {
        let Some(at) = self.rooms.iter().position(|room| room.id == *id) else {
            return;
        };
        (self.open, self.root, self.listed) = (at, None, false);
        if let Some(talk) = self.list.talk_mut(id) {
            (talk.unread, talk.mentions) = (0, 0);
        }
    }

    /// Someone says something in the open room.
    fn arrive(&mut self) {
        let (who, words) = NEWS[self.news % NEWS.len()];
        self.news += 1;
        let id = self.next();
        let talk = self.talk_mut();
        talk.set_typing(Vec::new());
        let _ = talk.push(message(&id, who, 0, words));
    }

    fn types(&mut self) {
        let who = NEWS[self.news % NEWS.len()].0;
        self.talk_mut().set_typing(vec![person(who)]);
    }

    fn open_thread(&mut self, id: &Id) {
        let Some(root) = self.talk().message(id).cloned() else {
            return;
        };
        self.thread = TalkState::new("talk-thread", me(), zone(), TalkLimits::default());
        self.thread.set_now(ago(0));
        let _ = self.thread.set_messages(thread_of(&root), false);
        let mut read = root.clone();
        if let Some(replies) = &mut read.replies {
            replies.unread = 0;
        }
        let _ = self.talk_mut().replace(id, read);
        self.root = Some(root.id);
    }

    fn counts_in_thread(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let count = self.thread.messages().len().saturating_sub(1);
        if let Some(mut message) = self.talk().message(&root).cloned() {
            message.replies = Some(TalkReplies::new(count).last(ago(0)));
            let _ = self.talk_mut().replace(&root, message);
        }
    }

    /// Changes a message in the conversation or in its thread.
    fn change(&mut self, threaded: bool, id: &Id, change: impl FnOnce(&mut TalkMessage)) {
        let state = self.place(threaded);
        if let Some(mut message) = state.message(id).cloned() {
            change(&mut message);
            let _ = state.replace(id, message);
        }
    }

    fn place(&mut self, threaded: bool) -> &mut TalkState {
        if threaded {
            &mut self.thread
        } else {
            self.talk_mut()
        }
    }

    fn send(&mut self, threaded: bool, text: TalkText, reply: Option<Id>, files: Vec<Attachment>) {
        let id = self.next();
        let state = self.place(threaded);
        let mut message = message(&id, "mira", 0, text).files(files);
        if let Some(of) = reply.and_then(|id| state.message(&id)) {
            let quote = TalkQuote::new(of.id.clone(), of.author.name(), of.text.text.clone());
            message = message.quote(quote);
        }
        let _ = state.push(message);
        if threaded {
            self.counts_in_thread();
        }
    }

    fn event(&mut self, threaded: bool, event: TalkEvent) {
        match event {
            TalkEvent::Send { text, reply, files } => self.send(threaded, text, reply, files),
            TalkEvent::Edit { message, text } => self.change(threaded, &message, |message| {
                (message.text, message.edited) = (text, true);
            }),
            TalkEvent::Retry(id) => {
                self.change(threaded, &id, |message| message.state = SendState::Sent);
            }
            TalkEvent::Discard(id) => self.place(threaded).remove(&id),
            TalkEvent::Delete(id) => self.change(threaded, &id, |message| message.deleted = true),
            TalkEvent::React { message, sign, on } => {
                self.change(threaded, &message, |message| react(message, &sign, on));
            }
            TalkEvent::Thread(id) => self.open_thread(&id),
            TalkEvent::Back if threaded => self.root = None,
            TalkEvent::Back => self.listed = true,
            TalkEvent::Older => self.older(),
            TalkEvent::Link { address, .. } => {
                self.said = format!("The host would ask before it opens {address}");
            }
            TalkEvent::Mention { target, .. } => {
                let name = person(target.as_str());
                self.said = format!("The host would show {}.", name.name());
            }
            TalkEvent::File { event, .. } => self.said = file(&event),
            TalkEvent::Draft(event) => {
                let count = self.next();
                draft(self.place(threaded).draft_mut(), event, count);
            }
            _ => {}
        }
    }

    fn older(&mut self) {
        let room = &mut self.rooms[self.open];
        let page = older(room.id.as_str(), room.pages);
        room.pages += 1;
        let _ = room.talk.prepend(page, room.pages < PAGES);
    }

    fn asked(&mut self, event: QuestionEvent) {
        match event {
            QuestionEvent::Vote { message, vote } => self.vote(&message, vote),
            QuestionEvent::Best { message, on } => self.answers(|answer| {
                // There is one best answer at most.
                answer.best = on && *answer.id() == message;
            }),
            QuestionEvent::Answer { text, files } => {
                let id = self.next();
                let mut all = self.question.answers().to_vec();
                all.push(Answer::new(message(&id, "mira", 0, text).files(files)));
                let _ = self.question.set_answers(all);
            }
            QuestionEvent::Link { address, .. } => {
                self.said = format!("The host would ask before it opens {address}");
            }
            QuestionEvent::File { event, .. } => self.said = file(&event),
            QuestionEvent::Draft(event) => {
                let count = self.next();
                draft(self.question.draft_mut(), event, count);
            }
            _ => {}
        }
    }

    fn answers(&mut self, change: impl Fn(&mut Answer)) {
        let mut all = self.question.answers().to_vec();
        all.iter_mut().for_each(change);
        let _ = self.question.set_answers(all);
    }

    fn vote(&mut self, id: &Id, vote: Option<bool>) {
        let worth = |vote: Option<bool>| vote.map_or(0, |up| if up { 1 } else { -1 });
        let asked = self.question.question();
        if asked.message.id == *id {
            let mut asked = asked.clone();
            asked.votes += worth(vote) - worth(asked.mine);
            asked.mine = vote;
            self.question.set_question(asked);
            return;
        }
        self.answers(|answer| {
            if answer.id() == id {
                answer.votes += worth(vote) - worth(answer.mine);
                answer.mine = vote;
            }
        });
    }
}

/// Gives a sign of the user to a message, or takes it back.
fn react(message: &mut TalkMessage, sign: &Id, on: bool) {
    let known = message.reactions.iter_mut().find(|r| r.sign == *sign);
    match known {
        Some(reaction) if on => {
            reaction.who.push(person("mira"));
            reaction.count += 1;
        }
        Some(reaction) => {
            reaction.who.retain(|who| *who.id() != me());
            reaction.count = reaction.count.saturating_sub(1);
        }
        None if on => {
            let reaction = Reaction::new(sign.as_str(), vec![person("mira")]);
            message.reactions.push(reaction);
        }
        None => {}
    }
    message.reactions.retain(|reaction| reaction.count > 0);
}

fn file(event: &AttachmentEvent) -> String {
    match event {
        AttachmentEvent::Opened(id) => {
            format!("The host would show the file \u{201c}{id}\u{201d}.")
        }
        AttachmentEvent::Saved(id) => format!("The host would save the file \u{201c}{id}\u{201d}."),
        _ => String::new(),
    }
}

/// What the host does for the field: it finds people, and takes files.
fn draft(draft: &mut TalkDraft, event: DraftEvent, next: String) {
    match event {
        DraftEvent::Suggest { sign, typed } => {
            let wanted = typed.to_lowercase();
            let people = PEOPLE.iter().map(|(id, _)| person(id));
            let found = people.filter(|person| person.name().to_lowercase().contains(&wanted));
            draft.suggest(sign, &typed, found.map(TalkTarget::from).collect());
        }
        DraftEvent::Attach => {
            let file = Attachment::new(next, "packing-list.pdf").detail("made up");
            draft.attach(file.state(AttachmentState::Ready));
        }
        _ => {}
    }
}

fn question() -> QuestionState {
    let asked = message(
        "q",
        "cem",
        2_960,
        "The label printer cuts off the last line when I choose A5. With A4 it works. What do I \
         have to change?",
    );
    let asked = Question::new("How do I print delivery notes on A5?", asked)
        .votes(4, None)
        .tags(vec!["printing".into(), "warehouse".into()]);
    let limits = TalkLimits::default();
    let mut state = QuestionState::new("question", me(), zone(), asked, limits);
    state.set_now(ago(0));
    let _ = state.set_answers(vec![
        Answer::new(message("a1", "bob", 2_900, "Restart the printer.")).votes(-2, Some(false)),
        Answer::new(message(
            "a2",
            "ann",
            1_500,
            "Scale the page to 71 %. Everything is there then, but the code for the scanner gets small.",
        ))
        .votes(5, None),
        Answer::new(message(
            "a3",
            "bob",
            120,
            "Choose tray 2 first, then the paper: the printer forgets the size when the tray \
             changes. It is described at https://help.example/a5",
        ))
        .votes(3, Some(true))
        .best(true),
    ]);
    state
}

/// A view of a conversation, or of the thread that is open in it.
fn view(threaded: bool) -> TalkView<Gallery> {
    let talk = if threaded {
        TalkView::new(
            |s: &Gallery| &s.talks.thread,
            |s: &mut Gallery| &mut s.talks.thread,
        )
    } else {
        TalkView::new(
            |s: &Gallery| s.talks.talk(),
            |s: &mut Gallery| s.talks.talk_mut(),
        )
    };
    talk.on_event(move |s, event, _| s.talks.event(threaded, event))
        .attaches(true)
        .suggests(['@'])
}

/// A panel of a fixed width.
fn aside(panel: El, width: f32) -> El {
    col().self_stretch().w(width).child(panel)
}

/// The body of the page `talks`. The menus go into `layer`.
pub fn page(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    let talks = &state.talks;
    let width = state.room.get();
    let narrow = phone::compact(k).on || width < space::NARROW;
    let list = || {
        ChannelList::new(
            |s: &Gallery| &s.talks.list,
            |s: &mut Gallery| &mut s.talks.list,
        )
        .on_event(|s, event, _| {
            if let ChannelEvent::Open(id) = event {
                s.talks.open(&id);
            }
        })
        .build(state, k)
    };
    let mut main = |threaded: bool| {
        let view = view(threaded);
        let view = if threaded {
            view.title("Thread", talks.rooms[talks.open].name.clone())
                .back(true)
        } else {
            view.title(talks.rooms[talks.open].name.clone(), "")
                .threads(true)
                .back(narrow)
        };
        view.build(state, k, layer)
    };
    let threaded = talks.root.is_some();
    let body = if narrow {
        let shown = if talks.listed { list() } else { main(threaded) };
        layout::panel(k, shown)
    } else {
        let beside = threaded && width >= WIDE;
        let talk = main(threaded && !beside);
        row()
            .self_stretch()
            .grow(1.0)
            .min_h(0.0)
            .gap(space::of(k).group)
            .child(aside(layout::panel(k, list()), LIST))
            .child(layout::panel(k, talk))
            .children(beside.then(|| aside(layout::panel(k, main(true)), THREAD)))
    };
    let arrive = button(k, "talks-arrive", "Let someone write", |s| s.talks.arrive());
    let types = button(k, "talks-typing", "Let someone type", |s| s.talks.types());
    let note = layout::status(k, "talks-note", &talks.said);
    let controls = layout::controls(k, [types, arrive]);
    layout::told(k, Some(controls), note, body, None)
}

/// The body of the page `questions`.
pub fn questions(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    let main = QuestionPage::new(
        |s: &Gallery| &s.talks.question,
        |s: &mut Gallery| &mut s.talks.question,
    )
    .on_event(|s, event, _| s.talks.asked(event))
    .marks_best(true)
    .attaches(true)
    .suggests(['@'])
    .build(state, k, layer);
    let note = layout::status(k, "questions-note", &state.talks.said);
    layout::told(k, None, note, layout::panel(k, main), None)
}

/// The menus of the open page, over the whole window.
pub fn layers(state: &Gallery, k: &Kit) -> Vec<El> {
    let mut layer = Vec::new();
    match state.page() {
        super::Page::Talks => drop(page(state, k, &mut layer)),
        super::Page::Questions => drop(questions(state, k, &mut layer)),
        _ => {}
    }
    layer
}
