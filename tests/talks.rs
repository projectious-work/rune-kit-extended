//! Conversations between people (`talks@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "talks")]

use rune_kit_extended::model::base::{Id, Person};
use rune_kit_extended::model::form::{Attachment, AttachmentState};
use rune_kit_extended::model::talk::{
    Answer, Question, Reaction, SendState, Talk, TalkKind, TalkMessage, TalkQuote, TalkReplies,
    TalkSection, TalkText,
};
use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::german;
use rune_kit_extended::view::patterns::AttachmentEvent;
use rune_kit_extended::view::talk::{
    ChannelEvent, ChannelList, ChannelsState, DraftEvent, QuestionEvent, QuestionPage,
    QuestionState, TalkEvent, TalkLimits, TalkRead, TalkState, TalkTarget, TalkView,
};

#[path = "support/window.rs"]
mod window;
use window::{
    click, focused, has, names, node, nodes, press, press_with, rect, save, settle, tab_to,
    type_text,
};

struct App {
    kit: Kit,
    talk: TalkState,
    events: Vec<TalkEvent>,
    size: (f32, f32),
    writes: bool,
}

fn person(id: &str) -> Person {
    let name = match id {
        "me" => "Mira Vale",
        "ann" => "Ann Lee",
        "bob" => "Bob Kim",
        _ => id,
    };
    Person::new(Id::new(id), name)
}

fn at(time: &str) -> Instant {
    Instant::parse(&format!("2027-01-{time}:00Z")).unwrap()
}

fn messages() -> Vec<TalkMessage> {
    let words = TalkText::new("@Mira, is the offer for Kassel out? See https://crm.example/o/17.")
        .mention("@Mira", "me");
    let long = "Almost. The prices for the second half are still open, because the carrier wants \
                to see the volumes of December first. I send it as soon as they are in.";
    let signs = vec![
        Reaction::new("like", vec![person("ann"), person("me")]),
        Reaction::new("done", vec![person("bob")]).count(12),
    ];
    let files = vec![
        Attachment::new("f1", "offer-kassel.pdf").detail("240 KB"),
        Attachment::new("f2", "volumes.xlsx").detail("18 KB"),
    ];
    let quote = TalkQuote::new(Id::new("2"), "Mira Vale", long);
    vec![
        TalkMessage::new("1", person("ann"), at("01T09:30"), words)
            .replies(TalkReplies::new(3).unread(1).last(at("02T08:05"))),
        TalkMessage::new("2", person("me"), at("01T09:41"), long)
            .edited(true)
            .editable(true)
            .reactions(signs),
        TalkMessage::new("3", person("bob"), at("02T08:02"), "Here are both files.").files(files),
        TalkMessage::new(
            "4",
            person("bob"),
            at("02T08:03"),
            "The second one is a draft.",
        ),
        TalkMessage::new("5", person("ann"), at("02T08:10"), "x").deleted(true),
        TalkMessage::new("6", person("ann"), at("02T08:12"), "Thank you!").quote(quote),
        TalkMessage::new("7", person("me"), at("02T08:15"), "It is out.")
            .editable(true)
            .deletable(true)
            .state(SendState::Failed("No connection".into())),
    ]
}

fn app() -> App {
    let zone = Zone::new("Europe/Berlin").unwrap();
    let mut talk = TalkState::new("t", Id::new("me"), zone, TalkLimits::default());
    talk.set_now(at("02T09:00"));
    talk.set_messages(messages(), false).unwrap();
    talk.set_unread(Some(Id::new("3")));
    talk.set_typing(vec![person("ann")]);
    talk.set_reads(vec![
        TalkRead::new(person("ann"), Id::new("6")),
        TalkRead::new(person("bob"), Id::new("4")),
    ]);
    App {
        kit: Kit::neutral(false),
        talk,
        events: Vec::new(),
        size: (720.0, 760.0),
        writes: true,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let talk = TalkView::new(|a: &App| &a.talk, |a: &mut App| &mut a.talk)
        .title("Kassel", "Offer and contract")
        .back(true)
        .threads(true)
        .attaches(true)
        .writes(app.writes)
        .suggests(['@', '#'])
        .on_event(|a, event, _| a.events.push(event))
        .build(app, &app.kit, &mut layer);
    col()
        .size(app.size.0, app.size.1)
        .fill(app.kit.c.bg_base)
        .child(
            col()
                .grow(1.0)
                .min_h(0.0)
                .self_stretch()
                .padding(12.0)
                .child(talk),
        )
        .children(layer)
}

fn run(app: App) -> Runtime<App> {
    let (size, dark) = (app.size, app.kit.dark);
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

#[test]
fn tlk081_every_size_and_ground_is_readable() {
    for (name, size, dark) in [
        ("talk-light", (720.0, 760.0), false),
        ("talk-phone-dark", (360.0, 760.0), true),
    ] {
        let mut app = app();
        app.size = size;
        if dark {
            app.kit = german(Kit::neutral(true));
        }
        let mut rt = run(app);
        for element in rt.elements() {
            let key = element.key.as_deref().unwrap_or("");
            let [x, _, width, _] = element.rect;
            assert!(x + width <= size.0 + 0.5, "{key} ends at {}", x + width);
        }
        save(&mut rt, size, "talks", name);
    }
}

fn id(id: &str) -> Id {
    Id::new(id)
}

/// The events without those of the field and of what came into view.
fn wishes(rt: &Runtime<App>) -> Vec<TalkEvent> {
    let quiet = |event: &&TalkEvent| !matches!(event, TalkEvent::Draft(_) | TalkEvent::Seen(_));
    rt.state.events.iter().filter(quiet).cloned().collect()
}

fn last(rt: &Runtime<App>) -> TalkEvent {
    wishes(rt).pop().unwrap()
}

/// Many short messages, from `from` on.
fn many(from: usize, to: usize) -> Vec<TalkMessage> {
    let made = (from..to).map(|n| {
        let who = person(if n % 3 == 0 { "ann" } else { "bob" });
        let time = at("01T06:00").millis() + i64::try_from(n).unwrap() * 120_000;
        let time = Instant::from_millis(time).unwrap();
        let words = format!("Message {n}. {}", "Some more words. ".repeat(n % 5));
        TalkMessage::new(format!("m{n}"), who, time, words)
    });
    made.collect()
}

fn long_app() -> App {
    let mut app = app();
    app.talk.set_typing(Vec::new());
    app.talk.set_reads(Vec::new());
    app.talk.set_messages(many(100, 160), true).unwrap();
    app
}

/// Turns the wheel over the messages; up is positive.
fn roll(rt: &mut Runtime<App>, by: f32) {
    let [x, y, width, height] = rect(rt, "t/messages");
    rt.wheel(x + width / 2.0, y + height / 2.0, by);
    settle(rt);
}

/// Presses an element where it is now. `Runtime::click` first ends all movement and brings a list
/// that follows its end back there.
fn tap(rt: &mut Runtime<App>, key: &str) {
    let [x, y, width, height] = rect(rt, key);
    let (x, y) = (x + width / 2.0, y + height / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

/// Opens the menu of a message and presses an entry.
fn choose(rt: &mut Runtime<App>, message: &str, entry: &str) {
    click(rt, &format!("t/message/{message}/more"));
    click(rt, &format!("t/message/{message}/menu/{entry}"));
}

#[test]
fn tlk010_days_and_the_first_unread_message_have_a_line() {
    let mut app = app();
    app.size.1 = 1_000.0;
    let mut rt = run(app);
    let lines = names(&mut rt, "splitter");
    assert_eq!(lines, ["Yesterday", "Today", "New messages"]);
    rt.state.talk.set_now(at("09T09:00"));
    settle(&mut rt);
    assert_eq!(names(&mut rt, "splitter")[1], "2 Jan 2027");
}

#[test]
fn tlk011_each_message_says_who_wrote_it_and_when() {
    let mut app = app();
    app.size.1 = 1_000.0;
    let mut rt = run(app);
    let all = names(&mut rt, "article");
    assert_eq!(all[0], "Ann Lee, 10:30");
    assert_eq!(all[3], "Bob Kim, 9:03", "a joined one too");
    assert_eq!(all.len(), 7);
    assert!(has(&mut rt, "This message was deleted.") && !has(&mut rt, "x"));
    assert!(has(&mut rt, "Ann Lee is typing"));
    assert!(has(&mut rt, "Read by Bob Kim"));
}

#[test]
fn tlk012_what_is_pressed_in_the_words_is_only_reported() {
    let mut app = app();
    app.size.1 = 1_000.0;
    let mut rt = run(app);
    // The links of a text are numbered.
    for link in ["0", "1"] {
        tab_to(&mut rt, link);
        press(&mut rt, Key::Enter);
    }
    let found = wishes(&rt);
    let message = id("1");
    let address = "https://crm.example/o/17".to_owned();
    assert!(
        found.contains(&TalkEvent::Link {
            message: message.clone(),
            address
        }),
        "{found:?}"
    );
    let target = id("me");
    assert!(found.contains(&TalkEvent::Mention { message, target }));
    assert!(
        !format!("{found:?}").contains("crm"),
        "an address is private"
    );
}

#[test]
fn tlk013_new_messages_do_not_pull_the_view_down() {
    let mut rt = run(long_app());
    assert!(rt.find("t/message/m159").is_some() && rt.state.talk.is_following());
    roll(&mut rt, 600.0);
    assert!(!rt.state.talk.is_following());
    let before = rt.scroll_offset_f64("t/messages").unwrap().1;
    for message in many(160, 163) {
        rt.state.talk.push(message).unwrap();
        settle(&mut rt);
    }
    let after = rt.scroll_offset_f64("t/messages").unwrap().1;
    assert!((after - before).abs() < 1.0, "{before} {after}");
    assert!(has(&mut rt, "New messages: 3"));
    tap(&mut rt, "t/newest");
    settle(&mut rt);
    assert!(rt.state.talk.is_following());
    assert!(rt.find("t/message/m162").is_some() && rt.find("t/newest").is_none());
    // At the end, the next one is shown at once.
    rt.state.talk.push(many(163, 164).remove(0)).unwrap();
    settle(&mut rt);
    let list = rect(&rt, "t/messages");
    let newest = rect(&rt, "t/message/m163");
    assert!(newest[1] + newest[3] <= list[1] + list[3] + 1.0);
}

#[test]
fn tlk014_older_messages_come_without_a_jump() {
    let mut rt = run(long_app());
    assert!(!rt.state.events.contains(&TalkEvent::Older));
    for _ in 0..40 {
        roll(&mut rt, 400.0);
    }
    let asked = |rt: &Runtime<App>| {
        wishes(rt)
            .iter()
            .filter(|e| **e == TalkEvent::Older)
            .count()
    };
    assert_eq!(asked(&rt), 1, "once until the host answers");
    assert!(has(&mut rt, "Loading older messages"));
    let before = rect(&rt, "t/message/m100")[1];
    rt.state.talk.prepend(many(50, 100), true).unwrap();
    settle(&mut rt);
    let after = rect(&rt, "t/message/m100")[1];
    assert!((after - before).abs() < 2.0, "{before} {after}");
    assert_eq!(asked(&rt), 1);
    for _ in 0..40 {
        roll(&mut rt, 400.0);
    }
    assert_eq!(asked(&rt), 2);
    rt.state.talk.older_failed("No connection");
    settle(&mut rt);
    assert!(has(
        &mut rt,
        "Older messages could not be loaded: No connection"
    ));
    assert_eq!(asked(&rt), 2, "a failure waits for the user");
    tap(&mut rt, "t/older-load");
    assert_eq!(asked(&rt), 3);
    rt.state.talk.prepend(many(20, 50), false).unwrap();
    settle(&mut rt);
    for _ in 0..30 {
        roll(&mut rt, 400.0);
    }
    assert!(rt.find("t/message/m20").is_some() && rt.find("t/older-load").is_none());
}

#[test]
fn tlk015_the_host_hears_what_was_in_view() {
    let seen = |rt: &Runtime<App>| -> Vec<String> {
        let all = rt.state.events.iter().filter_map(|event| match event {
            TalkEvent::Seen(id) => Some(id.to_string()),
            _ => None,
        });
        all.collect()
    };
    let mut rt = run(long_app());
    assert_eq!(seen(&rt).last().map(String::as_str), Some("m159"));
    let count = seen(&rt).len();
    roll(&mut rt, 600.0);
    rt.state.talk.push(many(160, 161).remove(0)).unwrap();
    settle(&mut rt);
    assert_eq!(seen(&rt).len(), count, "it is below the view");
    tap(&mut rt, "t/newest");
    settle(&mut rt);
    assert_eq!(seen(&rt)[count..], ["m160"]);
}

#[test]
fn tlk016_the_messages_scroll_by_keys() {
    let mut rt = run(long_app());
    rt.update(|_, tx| tx.focus("t/messages", true));
    settle(&mut rt);
    let first = rt.scroll_offset_f64("t/messages").unwrap().1;
    press(&mut rt, Key::PageUp);
    assert!(rt.scroll_offset_f64("t/messages").unwrap().1 < first);
}

#[test]
fn tlk020_an_answer_names_its_message_and_a_quote_leads_to_it() {
    let mut rt = run(app());
    choose(&mut rt, "3", "reply");
    assert!(has(&mut rt, "Reply to Bob Kim"));
    assert_eq!(focused(&rt), "input");
    type_text(&mut rt, "Good.");
    press(&mut rt, Key::Enter);
    let sent = TalkEvent::Send {
        text: "Good.".into(),
        reply: Some(id("3")),
        files: Vec::new(),
    };
    assert_eq!(last(&rt), sent);
    assert!(rt.find("t/about").is_none());
    let count = wishes(&rt).len();
    click(&mut rt, "t/message/6/quote");
    assert_eq!(wishes(&rt).len(), count, "it is loaded");
    let list = rect(&rt, "t/messages");
    let found = rect(&rt, "t/message/2");
    assert!(found[1] >= list[1] - 1.0, "{found:?} {list:?}");
    rt.state.talk.remove(&id("2"));
    settle(&mut rt);
    click(&mut rt, "t/message/6/quote");
    assert_eq!(last(&rt), TalkEvent::Show(id("2")));
}

/// The messages of `many` that are in view.
fn in_view(rt: &mut Runtime<App>) -> Vec<usize> {
    let [_, top, _, height] = rect(rt, "t/messages");
    let all = (0..400).filter(|n| {
        let key = format!("t/message/m{n}");
        let found = rt.find(&key).map(|_| rect(rt, &key));
        found.is_some_and(|[_, y, _, high]| y + high > top && y < top + height)
    });
    all.collect()
}

fn seen(rt: &Runtime<App>) -> Vec<String> {
    let all = rt.state.events.iter().filter_map(|event| match event {
        TalkEvent::Seen(id) => Some(id.to_string()),
        _ => None,
    });
    all.collect()
}

#[test]
fn tlk020_a_message_far_away_comes_into_view() {
    let mut app = long_app();
    let quote = TalkQuote::new(id("m105"), "Bob Kim", "Message 105.");
    let answer = TalkMessage::new("q", person("ann"), at("02T08:20"), "Yes.").quote(quote);
    app.talk.push(answer).unwrap();
    let mut rt = run(app);
    assert!(rt.find("t/message/m105").is_none());
    tap(&mut rt, "t/message/q/quote");
    assert!(in_view(&mut rt).contains(&105) && wishes(&rt).is_empty());
    assert!(!rt.state.talk.is_following());
    rt.update(|app: &mut App, tx| assert!(app.talk.show(&id("m150"), tx)));
    settle(&mut rt);
    assert!(in_view(&mut rt).contains(&150));
}

#[test]
fn tlk017_other_messages_begin_at_their_end_or_where_the_host_says() {
    let mut rt = run(long_app());
    roll(&mut rt, 900.0);
    rt.state.events.clear();
    rt.state.talk.set_messages(many(200, 280), true).unwrap();
    settle(&mut rt);
    assert!(rt.state.talk.is_following() && in_view(&mut rt).contains(&279));
    assert_eq!(seen(&rt).last().map(String::as_str), Some("m279"));
    rt.state.events.clear();
    rt.update(|app: &mut App, tx| {
        app.talk.set_messages(many(300, 380), true).unwrap();
        app.talk.set_unread(Some(id("m310")));
        assert!(app.talk.show(&id("m310"), tx));
    });
    settle(&mut rt);
    let view = in_view(&mut rt);
    assert!(view.contains(&310) && !view.contains(&379), "{view:?}");
    assert!(has(&mut rt, "New messages"));
    let last = format!("m{}", view.last().unwrap());
    let before = format!("m{}", view[view.len() - 2]);
    let seen = seen(&rt).pop().unwrap();
    assert!(seen == last || seen == before, "{seen} in {view:?}");
}

#[test]
fn tlk003_nothing_waits_for_messages_that_are_too_many() {
    let mut app = long_app();
    let mut limits = TalkLimits::default();
    limits.messages = 60;
    app.talk = TalkState::new("t", id("me"), Zone::utc(), limits);
    app.talk.set_messages(many(100, 160), true).unwrap();
    let mut rt = run(app);
    for page in [50..100, 0..50] {
        for _ in 0..40 {
            roll(&mut rt, 400.0);
        }
        assert!(has(&mut rt, "Loading older messages"));
        let fits = page.start == 50;
        let got = rt.state.talk.prepend(many(page.start, page.end), true);
        assert_eq!(got.is_ok(), fits);
        settle(&mut rt);
    }
    assert!(!has(&mut rt, "Loading older messages"));
    assert!(rt.find("t/older-load").is_none() && in_view(&mut rt).contains(&50));
}

#[test]
fn tlk021_a_thread_opens_from_its_answers_and_from_the_menu() {
    let mut app = app();
    app.size.1 = 1_000.0;
    let mut rt = run(app);
    assert!(names(&mut rt, "button").contains(&"Answers: 3, 1 new, last 9:05".to_owned()));
    click(&mut rt, "t/message/1/replies");
    assert_eq!(last(&rt), TalkEvent::Thread(id("1")));
    choose(&mut rt, "3", "thread");
    assert_eq!(last(&rt), TalkEvent::Thread(id("3")));
}

#[test]
fn tlk022_a_reaction_is_given_and_taken_back() {
    let react = |message: &str, sign: &str, on| TalkEvent::React {
        message: id(message),
        sign: id(sign),
        on,
    };
    let mut app = app();
    app.size.1 = 1_000.0;
    let mut rt = run(app);
    let chips = names(&mut rt, "button");
    for name in [
        "Thumbs up, 2, also from you: Ann Lee, Mira Vale",
        "Done, 12: Bob Kim and 11 more",
    ] {
        assert!(chips.iter().any(|chip| chip == name), "{name} in {chips:?}");
    }
    click(&mut rt, "t/message/2/sign/like");
    assert_eq!(last(&rt), react("2", "like", false));
    click(&mut rt, "t/message/2/sign/done");
    assert_eq!(last(&rt), react("2", "done", true));
    choose(&mut rt, "3", "react");
    click(&mut rt, "t/message/3/menu/sign/heart");
    assert_eq!(last(&rt), react("3", "heart", true));
    assert!(rt.find("t/message/3/menu/sign/heart").is_none(), "closed");
    choose(&mut rt, "2", "details");
    assert!(has(&mut rt, "Read by Ann Lee, Bob Kim"));
}

#[test]
fn tlk031_a_name_is_chosen_from_the_suggestions() {
    let mut rt = run(app());
    click(&mut rt, "t/write");
    type_text(&mut rt, "Hi @a");
    let asked = TalkEvent::Draft(DraftEvent::Suggest {
        sign: '@',
        typed: "a".into(),
    });
    assert_eq!(rt.state.events.last(), Some(&asked));
    let found = vec![
        TalkTarget::from(person("ann")),
        TalkTarget::new("all", "all").detail("Everyone here"),
    ];
    rt.state.talk.draft_mut().suggest('@', "a", found);
    settle(&mut rt);
    save(&mut rt, (720.0, 760.0), "talks", "suggestions");
    assert!(has(&mut rt, "Suggestions"), "{:#?}", nodes(&mut rt));
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "and all");
    press(&mut rt, Key::Enter);
    let text = TalkText::new("Hi @Ann Lee and all").mention("@Ann Lee", "ann");
    let sent = TalkEvent::Send {
        text,
        reply: None,
        files: Vec::new(),
    };
    assert_eq!(last(&rt), sent);
}

#[test]
fn tlk040_a_message_that_failed_can_be_sent_again() {
    let mut rt = run(app());
    assert!(has(&mut rt, "Not sent: No connection"));
    click(&mut rt, "t/message/7/retry");
    assert_eq!(last(&rt), TalkEvent::Retry(id("7")));
    click(&mut rt, "t/message/7/discard");
    assert_eq!(last(&rt), TalkEvent::Discard(id("7")));
    for (state, words) in [
        (SendState::Sending, "Sending"),
        (SendState::Sent, "Sent"),
        (SendState::Read, "Read"),
    ] {
        let message = messages().remove(6).state(state);
        rt.state.talk.replace(&id("7"), message).unwrap();
        settle(&mut rt);
        assert!(has(&mut rt, words), "{words}");
    }
}

#[test]
fn tlk042_the_last_message_is_changed_from_the_empty_field() {
    let mut app = app();
    let own = messages().remove(6).state(SendState::Sent);
    app.talk.replace(&id("7"), own).unwrap();
    let mut rt = run(app);
    click(&mut rt, "t/write");
    press(&mut rt, Key::Up);
    assert!(has(&mut rt, "Edit message"));
    press(&mut rt, Key::Escape);
    assert!(!has(&mut rt, "Edit message"));
    press(&mut rt, Key::Up);
    type_text(&mut rt, " Now");
    press(&mut rt, Key::Enter);
    let message = id("7");
    let text = TalkText::new("It is out. Now");
    assert_eq!(last(&rt), TalkEvent::Edit { message, text });
    assert!(rt.state.talk.draft().is_empty());
}

#[test]
fn tlk043_a_message_is_deleted_only_after_a_question() {
    let mut app = app();
    let own = messages().remove(6).state(SendState::Sent);
    app.talk.replace(&id("7"), own).unwrap();
    let mut rt = run(app);
    choose(&mut rt, "7", "delete");
    assert!(wishes(&rt).is_empty() && has(&mut rt, "Delete this message?"));
    assert_eq!(focused(&rt), "t/message/7/keep");
    press(&mut rt, Key::Enter);
    assert!(wishes(&rt).is_empty() && !has(&mut rt, "Delete this message?"));
    choose(&mut rt, "7", "delete");
    click(&mut rt, "t/message/7/delete");
    assert_eq!(last(&rt), TalkEvent::Delete(id("7")));
}

#[test]
fn tlk050_enter_sends_and_shift_enter_does_not() {
    let mut app = app();
    app.talk.set_messages(Vec::new(), false).unwrap();
    let mut rt = run(app);
    assert!(has(&mut rt, "No messages yet"));
    click(&mut rt, "t/write");
    press(&mut rt, Key::Enter);
    assert!(wishes(&rt).is_empty(), "nothing to send");
    type_text(&mut rt, "One");
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Enter, shift);
    type_text(&mut rt, "two");
    press(&mut rt, Key::Enter);
    let sent = |text: &str| TalkEvent::Send {
        text: text.into(),
        reply: None,
        files: Vec::new(),
    };
    assert_eq!(last(&rt), sent("One\ntwo"));
    assert_eq!(focused(&rt), "input");
    assert!(
        rt.state
            .events
            .contains(&TalkEvent::Draft(DraftEvent::Typed))
    );
}

#[test]
fn tlk051_files_of_the_draft_are_waited_for() {
    let mut app = app();
    let loading = Attachment::new("x", "plan.pdf").state(AttachmentState::Running(Some(0.3)));
    app.talk.draft_mut().attach(loading);
    let mut rt = run(app);
    assert!(has(
        &mut rt,
        "The message can be sent when all files are ready."
    ));
    click(&mut rt, "t/attach");
    assert_eq!(
        rt.state.events.last(),
        Some(&TalkEvent::Draft(DraftEvent::Attach))
    );
    click(&mut rt, "t/draft/file/x/remove");
    let removed = DraftEvent::File(AttachmentEvent::Removed(id("x")));
    assert_eq!(rt.state.events.last(), Some(&TalkEvent::Draft(removed)));
    assert!(rt.state.talk.draft().is_empty());
    click(&mut rt, "t/message/3/file/f1/save");
    let message = id("3");
    let event = AttachmentEvent::Saved(id("f1"));
    assert_eq!(last(&rt), TalkEvent::File { message, event });
}

#[test]
fn tlk082_who_only_reads_has_no_field() {
    let mut app = app();
    app.writes = false;
    let mut rt = run(app);
    assert!(rt.find("t/write").is_none());
    click(&mut rt, "t/back");
    assert_eq!(last(&rt), TalkEvent::Back);
}

struct Lists {
    kit: Kit,
    list: ChannelsState,
    page: QuestionState,
    opened: Vec<ChannelEvent>,
    asked: Vec<QuestionEvent>,
    question: bool,
    size: (f32, f32),
}

fn lists() -> Lists {
    let zone = || Zone::new("Europe/Berlin").unwrap();
    let mut list = ChannelsState::new("l", zone());
    list.set_now(at("02T09:00"));
    let channel = |id: &str, name: &str| Talk::new(id, name, TalkKind::Channel);
    let sections = vec![
        TalkSection::new(
            "c",
            "Channels",
            vec![
                channel("sales", "Sales").unread(3, 1),
                channel("kassel", "Kassel").unread(1_200, 0),
                channel("lunch", "Lunch").unread(7, 0).muted(true),
                Talk::new("board", "Board", TalkKind::Private),
            ],
        ),
        TalkSection::new(
            "d",
            "Direct",
            vec![
                Talk::new("ann", "Ann Lee", TalkKind::Direct(person("ann")))
                    .detail("Thank you! The offer is out, and the carrier has the volumes.")
                    .last(at("02T08:12"))
                    .online(true),
                Talk::new("bob", "Bob Kim", TalkKind::Direct(person("bob")))
                    .detail("The second one is a draft.")
                    .last(at("01T08:03"))
                    .unread(2, 2)
                    .online(false),
                Talk::new("trio", "Ann, Bob and you", TalkKind::Group),
            ],
        ),
    ];
    list.set_sections(sections).unwrap();
    list.choose(Some(id("ann")));
    let asked = TalkMessage::new(
        "q",
        person("bob"),
        at("01T07:00"),
        "The label printer cuts off the last line when I choose A5. With A4 it works. \
         What do I have to change?",
    );
    let question = Question::new("How do I print delivery notes on A5?", asked)
        .votes(4, None)
        .tags(vec!["printing".into(), "delivery".into()]);
    let limits = TalkLimits::default();
    let mut page = QuestionState::new("q", id("me"), zone(), question, limits);
    page.set_now(at("02T09:00"));
    let answer = |id: &str, who: &str, time: &str, words: &str| {
        Answer::new(TalkMessage::new(id, person(who), at(time), words))
    };
    page.set_answers(vec![
        answer("a1", "ann", "01T08:00", "Restart the printer.").votes(-2, Some(false)),
        answer(
            "a2",
            "me",
            "01T09:00",
            "Scale to 71 %. It is small, but whole.",
        )
        .votes(5, None),
        answer(
            "a3",
            "ann",
            "02T08:00",
            "Choose tray 2 first, then the paper. See https://help.example/a5.",
        )
        .votes(3, Some(true))
        .best(true),
    ])
    .unwrap();
    Lists {
        kit: Kit::neutral(false),
        list,
        page,
        opened: Vec::new(),
        asked: Vec::new(),
        question: false,
        size: (360.0, 600.0),
    }
}

fn lists_view(app: &Lists, _: &mut Cx<Lists>) -> El {
    let mut layer = Vec::new();
    let inner = if app.question {
        QuestionPage::new(|a: &Lists| &a.page, |a: &mut Lists| &mut a.page)
            .marks_best(true)
            .on_event(|a, event, _| a.asked.push(event))
            .build(app, &app.kit, &mut layer)
    } else {
        ChannelList::new(|a: &Lists| &a.list, |a: &mut Lists| &mut a.list)
            .on_event(|a, event, _| a.opened.push(event))
            .build(app, &app.kit)
    };
    col()
        .size(app.size.0, app.size.1)
        .padding(12.0)
        .fill(app.kit.c.bg_base)
        .child(inner)
        .children(layer)
}

fn run_lists(app: Lists) -> Runtime<Lists> {
    let (size, dark) = (app.size, app.kit.dark);
    let mut rt = Runtime::new(app, lists_view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

#[test]
fn tlk070_the_list_says_what_is_unread() {
    let mut rt = run_lists(lists());
    save(&mut rt, (360.0, 600.0), "talks", "list-light");
    let all = names(&mut rt, "tree-item");
    for name in [
        "Sales, 3 unread, 1 for you",
        "Kassel, 1200 unread",
        "Lunch, 7 unread, muted",
        "Board, private",
        "Ann Lee, online",
        "Bob Kim, offline, 2 unread, 2 for you",
    ] {
        assert!(all.iter().any(|n| n == name), "{name} in {all:?}");
    }
    click(&mut rt, "l/talk/sales");
    assert_eq!(rt.state.opened, [ChannelEvent::Open(id("sales"))]);
    assert_eq!(rt.state.list.chosen(), Some(&id("sales")));
    click(&mut rt, "l/section/c");
    let fold = ChannelEvent::Fold {
        section: id("c"),
        folded: true,
    };
    assert_eq!(rt.state.opened.last(), Some(&fold));
    assert!(rt.find("l/talk/sales").is_none());
    assert!(names(&mut rt, "tree-item").contains(&"Channels, 1203 unread".to_owned()));
}

#[test]
fn tlk071_the_arrow_keys_move_through_the_list() {
    let mut rt = run_lists(lists());
    click(&mut rt, "l/filter");
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Down);
    assert_eq!(focused(&rt), "l/talk/sales");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.opened, [ChannelEvent::Open(id("kassel"))]);
    click(&mut rt, "l/filter");
    type_text(&mut rt, "bOb");
    assert!(rt.find("l/talk/bob").is_some() && rt.find("l/talk/sales").is_none());
    type_text(&mut rt, "x");
    assert!(has(&mut rt, "No conversation found"));
}

fn question(size: (f32, f32)) -> Lists {
    let mut app = lists();
    (app.question, app.size) = (true, size);
    app
}

#[test]
fn tlk073_votes_and_the_best_answer_are_reported() {
    let mut rt = run_lists(question((720.0, 900.0)));
    save(&mut rt, (720.0, 900.0), "talks", "question-light");
    let all = names(&mut rt, "article");
    assert_eq!(all[0], "How do I print delivery notes on A5?");
    assert!(all[1].starts_with("Ann Lee, 9:00"), "the best one: {all:?}");
    assert!(all[2].starts_with("Mira Vale"), "then by votes: {all:?}");
    click(&mut rt, "q/message/q/up");
    click(&mut rt, "q/message/a3/up");
    click(&mut rt, "q/message/a2/mark");
    let vote = |message: &str, vote| QuestionEvent::Vote {
        message: id(message),
        vote,
    };
    let best = QuestionEvent::Best {
        message: id("a2"),
        on: true,
    };
    let asked = [vote("q", Some(true)), vote("a3", None), best];
    assert_eq!(rt.state.asked, asked);
    assert!(node(&mut rt, "group", "Votes: -2")["role"] == "group");
}

#[test]
fn tlk075_an_answer_is_written_below() {
    let mut app = question((360.0, 760.0));
    app.kit = german(Kit::neutral(true));
    let mut rt = run_lists(app);
    for element in rt.elements() {
        let [x, _, width, _] = element.rect;
        assert!(x + width <= 360.5, "{:?}", element.key);
    }
    save(&mut rt, (360.0, 760.0), "talks", "question-phone-dark");
    click(&mut rt, "q/write");
    type_text(&mut rt, "Tray 2.");
    press(&mut rt, Key::Enter);
    let sent = QuestionEvent::Answer {
        text: "Tray 2.".into(),
        files: Vec::new(),
    };
    assert_eq!(rt.state.asked.last(), Some(&sent));
    assert!(!format!("{:?}", rt.state.asked).contains("Tray"));
}

#[test]
fn tlk061_signs_that_cannot_be_seen_show_their_code() {
    let mut app = app();
    let trick = Person::new(id("x"), "Ann\u{202e}eeL");
    let words = "offer\u{202e}fdp.exe";
    let message = TalkMessage::new("x", trick, at("02T08:30"), words);
    app.talk.push(message).unwrap();
    let mut rt = run(app);
    let all = names(&mut rt, "article");
    assert!(all.iter().any(|name| name.contains("202E")), "{all:?}");
    assert!(!has(&mut rt, "offer\u{202e}fdp.exe"));
}

#[test]
fn tlk083_the_debug_output_holds_no_words() {
    let text = || TalkText::new("secret").mention("secret", "ann");
    let message = || id("1");
    let files = || vec![Attachment::new("f", "secret.pdf")];
    let address = || "https://secret.example".to_owned();
    let all = [
        format!(
            "{:?}",
            TalkEvent::Send {
                text: text(),
                reply: None,
                files: files()
            }
        ),
        format!(
            "{:?}",
            TalkEvent::Edit {
                message: message(),
                text: text()
            }
        ),
        format!(
            "{:?}",
            TalkEvent::Link {
                message: message(),
                address: address()
            }
        ),
        format!(
            "{:?}",
            TalkEvent::Draft(DraftEvent::Suggest {
                sign: '@',
                typed: "secret".into()
            })
        ),
        format!(
            "{:?}",
            QuestionEvent::Answer {
                text: text(),
                files: files()
            }
        ),
        format!(
            "{:?}",
            QuestionEvent::Link {
                message: message(),
                address: address()
            }
        ),
        format!(
            "{:?}",
            QuestionEvent::Draft(DraftEvent::Suggest {
                sign: '@',
                typed: "secret".into()
            })
        ),
    ];
    for text in all {
        assert!(!text.contains("secret"), "{text}");
    }
}
