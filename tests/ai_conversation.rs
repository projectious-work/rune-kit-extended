//! Conversation with an AI service (`ai-conversation@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "assistant")]

use std::time::{Duration, Instant};

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    ActionCatalog, ActionField, ActionFieldKind, ActionSpec, ProposedAction, ProposedValue,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::assistant::{
    AnswerEnd, AttachedFile, Conversation, ConversationEvent, ConversationLimits,
    ConversationState, Source, Step, StepState,
};
use rune_kit_extended::view::document::LinkTarget;
use rune_kit_extended::view::messages::AssistantMessages;
use rune_kit_extended::view::patterns::{ActionApproval, ActionDecision, ApprovalState};

#[path = "support/window.rs"]
mod window;
use window::{
    click, focused, has, names, node, nodes, press, press_with, rect, save, settle, tab_to,
    type_text,
};

struct App {
    kit: Kit,
    chat: ConversationState,
    approval: ApprovalState,
    decisions: Vec<ActionDecision>,
    events: Vec<ConversationEvent>,
    size: (f32, f32),
    asked: usize,
    listens: bool,
}

const ANSWER: &str = "Two of the **214** open orders are late [1](#source-1):\n\n\
    | Order | Customer | Days late |\n|---|---|---|\n| 4711 | Weber | 6 |\n| 4802 | Lange | 2 |\n\n\
    The carrier reports a closed road near Kassel [2](#source-2). See the \
    [tracking page](https://carrier.example/track?id=4711).";

fn empty() -> App {
    App {
        kit: Kit::neutral(false),
        chat: ConversationState::new("c", ConversationLimits::default()),
        approval: ApprovalState::new("c/approval"),
        decisions: Vec::new(),
        events: Vec::new(),
        size: (900.0, 760.0),
        asked: 0,
        listens: true,
    }
}

fn app() -> App {
    let mut app = empty();
    let chat = &mut app.chat;
    let files = vec![AttachedFile::new("f", "orders.csv").detail("48 KB")];
    chat.ask("q1", "Which orders are late, and why?", files)
        .unwrap();
    chat.begin("a1").unwrap();
    let read = Step::new("s1", "Read the order list").detail("orders.csv, 214 rows");
    chat.step(read.state(StepState::Done)).unwrap();
    let ask = Step::new("s2", "Ask the carrier").detail("GET /track?id=4711");
    chat.step(ask.state(StepState::Done)).unwrap();
    let list = Source::new("o1", "Order list").place("orders.csv, rows 17 and 63");
    chat.source(list.passage("4711;Weber;2026-12-23;open"))
        .unwrap();
    let carrier = Source::new("o2", "Tracking").place("https://carrier.example/track?id=4711");
    chat.source(carrier).unwrap();
    chat.append(ANSWER).unwrap();
    chat.finish(AnswerEnd::Done);
    app
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let approval = app.approval.waiting().map(|_| {
        ActionApproval::new(&app.approval)
            .on_decide(
                |a: &mut App| &mut a.approval,
                |a, decision, _| a.decisions.push(decision),
            )
            .build(&app.kit)
    });
    let mut chat = Conversation::new(|a: &App| &a.chat, |a: &mut App| &mut a.chat)
        .attaches(true)
        .approval(approval);
    if app.listens {
        chat = chat.on_event(|a, event, _| {
            // What a host does with a question.
            if let ConversationEvent::Send { text, files } = &event {
                a.asked += 1;
                let id = a.asked;
                a.chat
                    .ask(format!("sent-{id}"), text.clone(), files.clone())
                    .unwrap();
                a.chat.begin(format!("answer-{id}")).unwrap();
            }
            a.events.push(event);
        });
    }
    col()
        .size(app.size.0, app.size.1)
        .padding(16.0)
        .fill(app.kit.c.bg_base)
        .child(chat.build(app, &app.kit))
}

fn run(app: App) -> Runtime<App> {
    let (size, dark) = (app.size, app.kit.dark);
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

fn in_view(rt: &Runtime<App>, key: &str) -> bool {
    let list = rect(rt, "c/messages");
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.is_some_and(|e| {
        let end = e.rect[1] + e.rect[3];
        end > list[1] && end <= list[1] + list[3] + 1.0
    })
}

#[test]
fn aic010_a_reader_hears_who_says_what_and_the_state_but_not_each_word() {
    let mut rt = run(empty());
    assert!(has(&mut rt, "No messages yet"));
    rt.state.chat.ask("q", "Why?", Vec::new()).unwrap();
    rt.state.chat.begin("a").unwrap();
    settle(&mut rt);
    assert_eq!(names(&mut rt, "article"), ["You", "Assistant"]);
    node(&mut rt, "feed", "Conversation");
    node(&mut rt, "status", "Answering");
    rt.state.chat.append("Because of").unwrap();
    settle(&mut rt);
    let live: Vec<_> = nodes(&mut rt)
        .into_iter()
        .filter(|n| n.to_string().contains("polite") && n["role"] != "status")
        .collect();
    assert!(live.is_empty(), "{live:?}");
    rt.state.chat.finish(AnswerEnd::Done);
    settle(&mut rt);
    node(&mut rt, "status", "Answer complete");
}

#[test]
fn aic030_enter_sends_and_shift_enter_makes_a_line() {
    let mut rt = run(empty());
    click(&mut rt, "c/question");
    press(&mut rt, Key::Enter);
    assert!(rt.state.events.is_empty(), "nothing to send");
    type_text(&mut rt, "One");
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Enter, shift);
    type_text(&mut rt, "two");
    press(&mut rt, Key::Enter);
    let sent = ConversationEvent::Send {
        text: "One\ntwo".into(),
        files: Vec::new(),
    };
    assert_eq!(rt.state.events, [sent]);
    assert_eq!(rt.state.chat.draft(), "");
    // The next question can be written while the answer runs, but not sent.
    assert_eq!(focused(&rt), "input", "the focus stays in the field");
    type_text(&mut rt, "And then?");
    assert_eq!(rt.state.chat.draft(), "And then?");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events.len(), 1);
    assert!(rt.find("c/send").is_none());
    click(&mut rt, "c/stop");
    assert_eq!(focused(&rt), "input");
    assert_eq!(rt.state.events[1], ConversationEvent::Stop);
    rt.state.chat.finish(AnswerEnd::Stopped);
    settle(&mut rt);
    node(&mut rt, "status", "Answer stopped");
    assert_eq!(rt.state.chat.draft(), "And then?");
    click(&mut rt, "c/send");
    assert_eq!(rt.state.events.len(), 3);
}

#[test]
fn aic031_files_go_with_the_question_and_can_be_taken_away() {
    let mut rt = run(empty());
    click(&mut rt, "c/attach");
    assert_eq!(rt.state.events, [ConversationEvent::Attach]);
    rt.state.chat.attach(AttachedFile::new("a", "a.csv"));
    rt.state
        .chat
        .attach(AttachedFile::new("b", "b\u{202e}vsc.exe"));
    rt.state.chat.set_draft("Compare them");
    settle(&mut rt);
    node(&mut rt, "list-item", "b‹U+202E›vsc.exe");
    click(&mut rt, "c/file/a/remove");
    click(&mut rt, "c/send");
    let ConversationEvent::Send { files, .. } = &rt.state.events[1] else {
        panic!("another event")
    };
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].id, Id::new("b"));
    assert!(rt.state.chat.files().is_empty());
}

#[test]
fn aic032_a_question_above_the_limit_is_kept_and_not_sent() {
    let mut app = empty();
    let limits = ConversationLimits {
        question_letters: 5,
        ..ConversationLimits::default()
    };
    app.chat = ConversationState::new("c", limits);
    app.chat.set_draft("1234567");
    let mut rt = run(app);
    node(
        &mut rt,
        "status",
        "The question is too long by 2 characters.",
    );
    click(&mut rt, "c/send");
    assert!(rt.state.events.is_empty());
    assert_eq!(rt.state.chat.draft(), "1234567");
}

#[test]
fn aic011_the_view_stays_at_the_newest_words_until_the_user_looks_back() {
    let mut app = app();
    app.chat.ask("q2", "Go on", Vec::new()).unwrap();
    app.chat.begin("a2").unwrap();
    let mut rt = run(app);
    for part in 0..60 {
        let part = format!("Paragraph {part} of the answer.\n\n");
        rt.state.chat.append(&part).unwrap();
        settle(&mut rt);
    }
    assert!(rt.state.chat.is_following() && in_view(&rt, "c/message/a2"));
    let [x, y, width, height] = rect(&rt, "c/messages");
    rt.wheel(x + width / 2.0, y + height / 2.0, 500.0);
    settle(&mut rt);
    assert!(!rt.state.chat.is_following());
    let before = rect(&rt, "c/message/a2")[1];
    rt.state.chat.append("More.\n\nAnd more.\n\n").unwrap();
    settle(&mut rt);
    let after = rect(&rt, "c/message/a2")[1];
    assert!((before - after).abs() < 1.0, "what the user reads stays");
    click(&mut rt, "c/newest");
    assert!(rt.state.chat.is_following() && in_view(&rt, "c/message/a2"));
    assert!(rt.find("c/newest").is_none());
}

#[test]
fn aic012_the_messages_scroll_by_keys() {
    let mut app = app();
    for at in 0..20 {
        app.chat
            .ask(format!("n{at}"), "Another", Vec::new())
            .unwrap();
    }
    let mut rt = run(app);
    tab_to(&mut rt, "c/messages");
    let first = rt.scroll_offset_f64("c/messages").unwrap().1;
    press(&mut rt, Key::PageUp);
    let next = rt.scroll_offset_f64("c/messages").unwrap().1;
    assert!(next < first, "{first} {next}");
}

#[test]
fn aic020_the_steps_open_and_a_failed_one_is_not_missed() {
    let mut app = app();
    app.chat.begin("a2").unwrap();
    let step = |id: &str, title: &str| Step::new(id, title);
    app.chat.step(step("x", "Search the archive")).unwrap();
    let mut rt = run(app);
    node(&mut rt, "button", "Steps: 1, Search the archive");
    let broken = step("x", "Search the archive").detail("No\u{200b}answer");
    rt.state.chat.step(broken.state(StepState::Failed)).unwrap();
    settle(&mut rt);
    let head = "Steps: 1, failed: 1";
    node(&mut rt, "button", head);
    tab_to(&mut rt, "c/message/a2/steps");
    press(&mut rt, Key::Enter);
    node(&mut rt, "list-item", "Search the archive, Failed");
    assert!(has(&mut rt, "No‹U+200B›answer"), "nothing is hidden");
    assert!(
        node(&mut rt, "button", head)
            .to_string()
            .contains("expanded")
    );
}

/// The first point of the text of a link.
fn press_link(rt: &mut Runtime<App>, name: &str) {
    let found = names(rt, "link");
    assert!(found.iter().any(|n| n == name), "{name} in {found:?}");
    for _ in 0..60 {
        press(rt, Key::Tab);
        let now = nodes(rt).into_iter().find(|n| {
            let states = n["states"].as_array();
            states.is_some_and(|s| s.iter().any(|s| s == "focused"))
        });
        if now.is_some_and(|n| n["role"] == "link" && n["name"] == name) {
            press(rt, Key::Enter);
            return;
        }
    }
    panic!("Tab does not reach the link {name}");
}

#[test]
fn aic021_a_citation_shows_its_source_and_the_host_opens_it() {
    let mut rt = run(app());
    press_link(&mut rt, "1");
    node(&mut rt, "region", "Source 1: Order list");
    assert!(has(&mut rt, "4711;Weber;2026-12-23;open"));
    assert!(rt.state.events.is_empty(), "nothing opens by itself");
    click(&mut rt, "c/message/a1/source-open/open");
    let event = ConversationEvent::Source {
        answer: Id::new("a1"),
        source: Id::new("o1"),
    };
    assert_eq!(rt.state.events, [event]);
    click(&mut rt, "c/message/a1/source/o2");
    node(&mut rt, "region", "Source 2: Tracking");
    click(&mut rt, "c/message/a1/source-open/close");
    assert!(rt.find("c/message/a1/source-open").is_none());
}

#[test]
fn aic040_a_link_of_an_answer_is_only_reported() {
    let mut app = app();
    app.chat.begin("bad").unwrap();
    let text = "[a](javascript:alert(1)) <script>alert(1)</script> \
        ![Picture](https://evil.example/x.png) [none](#source-9)";
    app.chat.append(text).unwrap();
    app.chat.finish(AnswerEnd::Done);
    let mut rt = run(app);
    let links = names(&mut rt, "link");
    assert!(!links.iter().any(|name| name == "a"), "{links:?}");
    let tree = format!("{:?}", nodes(&mut rt));
    assert!(tree.contains("<script>"), "HTML is text");
    press_link(&mut rt, "tracking page");
    let ConversationEvent::Link { answer, target } = &rt.state.events[0] else {
        panic!("another event")
    };
    assert_eq!(answer, &Id::new("a1"));
    let said = format!("{:?}", rt.state.events);
    assert!(!said.contains("carrier"), "{said}");
    let address = "https://carrier.example/track?id=4711";
    assert_eq!(target, &LinkTarget::Address(address.into()));
}

#[test]
fn aic022_an_answer_that_broke_off_says_so_and_can_be_asked_again() {
    let mut app = app();
    app.chat.begin("a2").unwrap();
    app.chat.append("The first").unwrap();
    app.chat.finish(AnswerEnd::Failed("No connection".into()));
    let mut rt = run(app);
    let said = "The answer broke off: No connection";
    node(&mut rt, "status", said);
    click(&mut rt, "c/message/a2/copy");
    let copied = rt.take_copy_request().unwrap();
    assert_eq!(copied.content().text(), "The first");
    click(&mut rt, "c/message/a2/retry");
    let id = Id::new("a2");
    assert_eq!(rt.state.events, [ConversationEvent::Retry(id.clone())]);
    rt.state.chat.restart(&id).unwrap();
    settle(&mut rt);
    assert!(has(&mut rt, "Waiting for the answer"));
}

fn propose(app: &mut App) {
    let field = ActionField::new("to", "To", ActionFieldKind::Text { max: 200 });
    let mail = ActionSpec::new("mail", "Send an email").field(field);
    let catalog = ActionCatalog::new(vec![mail]).unwrap();
    let to = ProposedValue::Text("weber@example.org".into());
    let list = catalog.check(&[ProposedAction::new("m", "mail").argument("to", to)]);
    assert!(app.approval.open(list.unwrap()).is_some());
}

#[test]
fn aic050_actions_wait_below_the_messages_apart_from_the_words_of_the_agent() {
    let mut app = app();
    app.chat.begin("a2").unwrap();
    app.chat.append("I would write to the customer.").unwrap();
    propose(&mut app);
    let mut rt = run(app);
    let message = rect(&rt, "c/message/a2");
    let approve = rect(&rt, "c/approval/1/approve");
    assert!(
        approve[1] > message[1] + message[3],
        "{message:?} {approve:?}"
    );
    assert!(in_view(&rt, "c/approval/1/approve"));
    click(&mut rt, "c/approval/1/approve");
    assert_eq!(rt.state.decisions.len(), 1);
    assert_eq!(rt.state.decisions[0].approved.len(), 1);
}

#[test]
#[allow(clippy::disallowed_methods)] // A test measures the time.
fn aic013_hostile_text_does_not_hold_the_window() {
    for text in [
        "\u{200d}".repeat(40_000),
        "👩\u{200d}".repeat(20_000),
        "a\u{301}".repeat(60_000),
        "https://a.example/".repeat(8_000),
        "> ".repeat(20_000),
        "**a".repeat(60_000),
        "[1](#source-1)".repeat(10_000),
    ] {
        let start = Instant::now();
        let mut app = empty();
        app.chat.ask("q", text.clone(), Vec::new()).unwrap();
        app.chat.begin("a").unwrap();
        let _ = app.chat.append(&text);
        let step = Step::new("s", text.clone()).detail(text.clone());
        app.chat.step(step).unwrap();
        let source = Source::new("o", text.clone()).place(text.clone());
        app.chat.source(source.passage(text.clone())).unwrap();
        app.chat.finish(AnswerEnd::Failed(text.clone()));
        let mut rt = run(app);
        let mut slowest = start.elapsed();
        for part in ["c/message/a/steps", "c/message/a/source/o"] {
            tab_to(&mut rt, part);
            let start = Instant::now();
            press(&mut rt, Key::Enter);
            slowest = slowest.max(start.elapsed());
        }
        let what: String = text.chars().take(6).collect();
        assert!(slowest < Duration::from_secs(10), "{what:?} {slowest:?}");
    }
}

#[test]
#[allow(clippy::disallowed_methods)] // A test measures the time.
fn aic014_a_long_answer_arrives_in_small_parts_without_a_wait() {
    let mut app = empty();
    app.chat.begin("a").unwrap();
    let part = "A sentence with **some** words. ";
    let mut slowest = Duration::ZERO;
    for at in 0..2_000 {
        let part = if at % 10 == 9 { "\n\n" } else { part };
        let start = Instant::now();
        app.chat.append(part).unwrap();
        slowest = slowest.max(start.elapsed());
    }
    assert!(slowest < Duration::from_millis(150), "{slowest:?}");
}

#[test]
fn aic060_the_host_replaces_every_text() {
    let mut app = app();
    app.kit = app.kit.with_ext(AssistantMessages {
        you: "Sie".into(),
        done: "Antwort vollständig".into(),
        send: "Senden".into(),
        ..AssistantMessages::default()
    });
    let mut rt = run(app);
    node(&mut rt, "article", "Sie");
    node(&mut rt, "status", "Antwort vollständig");
    node(&mut rt, "button", "Senden");
}

#[test]
fn aic061_the_conversation_fits_a_narrow_window() {
    let mut app = app();
    app.size = (390.0, 760.0);
    app.chat
        .attach(AttachedFile::new("long", "a-very-long-name-".repeat(9)));
    propose(&mut app);
    let mut rt = run(app);
    click(&mut rt, "c/message/a1/steps");
    click(&mut rt, "c/message/a1/source/o2");
    for element in rt.elements() {
        let [x, _, width, height] = element.rect;
        let inside = x >= -0.5 && x + width <= 390.5;
        let seen = element.visible[2] > 0.5 && height > 0.0;
        assert!(inside || !seen, "{:?} {:?}", element.key, element.rect);
    }
    assert_eq!(focused(&rt), "c/message/a1/source/o2");
    assert!(rect(&rt, "c/messages")[3] > 300.0);
}

#[test]
fn aic010_the_state_is_that_of_the_running_answer() {
    let mut app = empty();
    app.chat.ask("1", "One", Vec::new()).unwrap();
    app.chat.begin("2").unwrap();
    app.chat.finish(AnswerEnd::Stopped);
    app.chat.ask("3", "Two", Vec::new()).unwrap();
    app.chat.begin("4").unwrap();
    app.chat.finish(AnswerEnd::Done);
    app.chat.restart(&Id::new("2")).unwrap();
    let mut rt = run(app);
    node(&mut rt, "status", "Answering");
    assert!(rt.find("c/stop").is_some());
}

#[test]
fn aic030_without_a_host_that_listens_a_question_stays() {
    let mut app = empty();
    app.listens = false;
    let mut rt = run(app);
    click(&mut rt, "c/question");
    type_text(&mut rt, "Why?");
    press(&mut rt, Key::Enter);
    click(&mut rt, "c/send");
    assert_eq!(rt.state.chat.draft(), "Why?");
}

// The field takes back what would hold the window, however it is made.
#[test]
#[allow(clippy::disallowed_methods)] // A test measures the time.
fn aic034_a_hostile_paste_changes_nothing() {
    let joined = "\u{200d}".repeat(5_000) + "\n";
    for text in [
        "\u{200d}".repeat(60_000),
        "\u{fe0f}".repeat(60_000),
        "\u{202e}a".repeat(30_000),
        "a book ".repeat(60_000),
        joined.repeat(17),
    ] {
        let mut rt = run(empty());
        click(&mut rt, "c/question");
        type_text(&mut rt, "Look:");
        let start = Instant::now();
        rt.paste(text.clone());
        rt.frame(1.0 / 60.0);
        let took = start.elapsed();
        assert!(took < Duration::from_secs(3), "{took:?}");
        settle(&mut rt);
        assert!(rt.state.chat.draft() == "Look:");
        node(
            &mut rt,
            "status",
            "This text cannot be shown here. Nothing was changed.",
        );
        type_text(&mut rt, "!");
        assert!(rt.state.chat.draft() == "Look:!");
        rt.state.chat.set_draft(text);
        assert!(rt.state.chat.draft() == "Look:!");
    }
}

#[test]
fn the_conversation_is_drawn_light_dark_and_narrow() {
    for (name, dark, size) in [
        ("light", false, (900.0, 860.0)),
        ("dark", true, (900.0, 860.0)),
        ("narrow-light", false, (390.0, 860.0)),
        ("narrow-dark", true, (390.0, 860.0)),
    ] {
        for (what, second) in [("", false), ("approval-", true)] {
            let mut app = app();
            app.kit = Kit::neutral(dark);
            app.size = size;
            if second {
                app.chat
                    .ask("q2", "Tell the customers.", Vec::new())
                    .unwrap();
                app.chat.begin("a2").unwrap();
                let step = Step::new("w", "Write the email");
                app.chat.step(step.state(StepState::Done)).unwrap();
                app.chat
                    .append(
                        "I wrote an email to **Weber**. Please check it below before it goes out.",
                    )
                    .unwrap();
                propose(&mut app);
            }
            let mut rt = run(app);
            if !second {
                click(&mut rt, "c/message/a1/steps");
                click(&mut rt, "c/message/a1/source/o1");
            }
            save(&mut rt, size, "ai-conversation", &format!("{what}{name}"));
        }
    }
}

/// Each question alone is quick enough. Many of them in view must not hold the window either.
#[test]
#[allow(clippy::disallowed_methods)] // A test measures the time.
fn aic013_many_slow_questions_do_not_hold_the_window() {
    let mut app = empty();
    for at in 0..40 {
        let text = format!("{at} {}", "<-".repeat(8_000));
        let _ = app.chat.ask(format!("q{at}"), text, Vec::new());
    }
    let start = Instant::now();
    run(app);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
}
