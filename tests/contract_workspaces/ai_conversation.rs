//! `ai-conversation@v1`, the view: following, asking, looking behind an answer and approving.

use rune_kit_extended::rune::{Cx, El, Key, Runtime, col, el};
use rune_kit_extended::view::assistant::{
    AnswerEnd, AttachedFile, Conversation, ConversationEvent, ConversationLimits,
    ConversationState, Source, Step, StepState,
};
use rune_kit_extended::view::document::LinkTarget;
use rune_kit_extended::view::messages::AssistantMessages;
use serde_json::Value;

use crate::helpers::{
    self, SHIFT, disabled, fits, id, inside, like, marked, middle, press_at, press_named, said,
    says, tab_into, text_rect, texts, there, window,
};
use crate::support;

const SIZE: (f32, f32) = (800.0, 700.0);

struct Host {
    talk: ConversationState,
    events: Vec<ConversationEvent>,
    messages: AssistantMessages,
    handler: bool,
    attaches: bool,
    approval: bool,
    approved: usize,
    asked: usize,
}

fn heard(s: &mut Host, event: ConversationEvent) {
    s.events.push(event.clone());
    match event {
        ConversationEvent::Send { text, files } => {
            s.asked += 1;
            s.talk.ask(format!("sent{}", s.asked), text, files).unwrap();
        }
        ConversationEvent::Stop => s.talk.finish(AnswerEnd::Stopped),
        _ => {}
    }
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let kit = helpers::kit().with_ext(s.messages.clone());
    let approval = s.approval.then(|| {
        el().key("approve")
            .role("button")
            .label("Approve it")
            .size(120.0, 60.0)
            .on_press(|s: &mut Host| s.approved += 1)
    });
    let mut talk = Conversation::new(|s: &Host| &s.talk, |s: &mut Host| &mut s.talk)
        .approval(approval)
        .attaches(s.attaches);
    if s.handler {
        talk = talk.on_event(|s, event, _| heard(s, event));
    }
    col().w_full().h_full().child(talk.build(s, &kit))
}

fn host(limits: ConversationLimits) -> Host {
    Host {
        talk: ConversationState::new("c", limits),
        events: Vec::new(),
        messages: AssistantMessages::default(),
        handler: true,
        attaches: true,
        approval: false,
        approved: 0,
        asked: 0,
    }
}

fn shown(host: Host) -> Runtime<Host> {
    window(host, view, SIZE)
}

/// A window with one question and one answer that ended like this.
fn answered(text: &str, end: Option<AnswerEnd>) -> Runtime<Host> {
    let mut state = host(ConversationLimits::default());
    state.talk.ask("q", "What is it?", Vec::new()).unwrap();
    state.talk.begin("a").unwrap();
    state.talk.append(text).unwrap();
    if let Some(end) = end {
        state.talk.finish(end);
    }
    shown(state)
}

fn all() -> AssistantMessages {
    AssistantMessages::default()
}

fn append(rt: &mut Runtime<Host>, part: &str) {
    rt.state.talk.append(part).unwrap();
    support::settle(rt);
}

/// The place of a link of an answer whose name holds these words.
fn link(rt: &mut Runtime<Host>, words: &str) -> Option<[f32; 4]> {
    let nodes = support::nodes(rt);
    let found = nodes.iter().find(|n| {
        n["role"] == "link" && n["name"].as_str().is_some_and(|name| name.contains(words))
    })?;
    let bounds: Vec<f32> = found["bounds"]
        .as_array()?
        .iter()
        .filter_map(Value::as_f64)
        .map(|n| n.to_string().parse().unwrap())
        .collect();
    bounds.try_into().ok()
}

/// `AIC-010`, `AIC-001`, J1.1: each message is an article with the name of its author; the state of
/// the newest answer is a status; the words of an answer are not announced.
#[test]
fn aic010_messages_are_articles_with_their_author() {
    let mut rt = answered("It is", None);
    for (key, author) in [("c/message/q", all().you), ("c/message/a", all().assistant)] {
        let node = helpers::by_key(&mut rt, key);
        assert_eq!(node["role"], "article");
        assert!(node["name"].as_str().unwrap().contains(&author), "{node}");
    }
    assert!(says(&rt, "What is it?") && says(&rt, "It is"));
    let status = |rt: &mut Runtime<Host>| helpers::by_key(rt, "c/status");
    let running = status(&mut rt);
    assert_eq!(running["role"], "status");
    let _ = said(&mut rt);
    append(&mut rt, " a wonderful xyzzy");
    assert!(says(&rt, "wonderful"));
    let words = said(&mut rt);
    assert!(
        words.iter().all(|(text, _)| !text.contains("xyzzy")),
        "{words:?}"
    );
    assert!(!status(&mut rt)["name"].as_str().unwrap().contains("xyzzy"));
    rt.state.talk.finish(AnswerEnd::Done);
    support::settle(&mut rt);
    assert_ne!(status(&mut rt)["name"], running["name"]);
}

/// `AIC-010`: while an older answer is written again, the status is that of this one.
#[test]
fn aic010_the_status_follows_an_older_answer_that_is_written_again() {
    let mut rt = answered("First", Some(AnswerEnd::Done));
    rt.state.talk.begin("b").unwrap();
    rt.state.talk.append("Second").unwrap();
    rt.state.talk.finish(AnswerEnd::Done);
    support::settle(&mut rt);
    let done = helpers::name_of(&mut rt, "c/status");
    rt.state.talk.restart(&id("a")).unwrap();
    rt.state.talk.append("First again").unwrap();
    support::settle(&mut rt);
    assert_ne!(helpers::name_of(&mut rt, "c/status"), done);
    assert!(there(&rt, "c/stop"));
}

fn long(lines: usize) -> String {
    (0..lines).map(|n| format!("Paragraph {n}\n\n")).collect()
}

fn offset(rt: &Runtime<Host>) -> f64 {
    rt.scroll_offset_f64("c/messages").unwrap().1
}

fn at_end(rt: &Runtime<Host>) -> bool {
    rt.scroll_max_f64("c/messages").unwrap().1 - offset(rt) < 2.0
}

/// `AIC-011`, J1.2: the end of a growing answer stays in view; scrolled back the view stays, a
/// button leads to the end, and so does a question that is sent.
#[test]
fn aic011_the_view_follows_the_end() {
    let mut rt = answered(&long(40), None);
    assert!(at_end(&rt) && rt.state.talk.is_following());
    for n in 0..5 {
        let before = offset(&rt);
        append(&mut rt, &format!("More {n}\n\nand more\n\n"));
        assert!(at_end(&rt) && offset(&rt) > before);
    }
    assert!(!there(&rt, "c/back"));
    let back = |rt: &mut Runtime<Host>| {
        let (x, y) = middle(support::rect(rt, "c/messages"));
        rt.wheel(x, y, 500.0);
        support::settle(rt);
        assert!(!at_end(rt) && !rt.state.talk.is_following());
        offset(rt)
    };
    let before = back(&mut rt);
    append(&mut rt, &long(5));
    assert!((offset(&rt) - before).abs() < 1.0, "the view moves");
    assert!(helpers::name_of(&mut rt, "c/back").contains(&all().newest));
    support::click(&mut rt, "c/back");
    assert!(at_end(&rt) && rt.state.talk.is_following());
    append(&mut rt, &long(5));
    assert!(at_end(&rt));

    rt.state.talk.finish(AnswerEnd::Done);
    support::settle(&mut rt);
    back(&mut rt);
    support::click(&mut rt, "c/question");
    support::type_text(&mut rt, "Next");
    support::press(&mut rt, Key::Enter);
    assert!(at_end(&rt) && says(&rt, "Next"));
}

/// `AIC-012`, J1.2: the messages scroll by keys when they have the focus.
#[test]
fn aic012_the_messages_scroll_by_keys() {
    let mut rt = answered(&long(60), Some(AnswerEnd::Done));
    support::tab_to(&mut rt, "c/messages");
    let end = offset(&rt);
    support::press(&mut rt, Key::PageUp);
    let up = offset(&rt);
    assert!(up < end - 50.0, "{up} and {end}");
    support::press(&mut rt, Key::PageDown);
    assert!(offset(&rt) > up);
    support::press(&mut rt, Key::Home);
    assert!(offset(&rt) < 2.0);
    support::press(&mut rt, Key::End);
    assert!(at_end(&rt));
}

/// `AIC-014`, J1.3: of an answer in 2,000 parts nothing is lost.
#[test]
fn aic014_an_answer_arrives_in_many_parts() {
    let mut rt = answered("Start. ", None);
    let mut expected = "Start. ".to_owned();
    for n in 0..2_000_u32 {
        let part = format!("word{n} ");
        rt.state.talk.append(&part).unwrap();
        expected.push_str(&part);
        if n % 400 == 0 {
            support::settle(&mut rt);
        }
    }
    support::settle(&mut rt);
    assert_eq!(rt.state.talk.messages()[1].text(), expected);
    assert!(says(&rt, "word1999") && at_end(&rt));
}

/// `AIC-013`, J1.3: hostile texts in every place are drawn, and every part can be opened.
#[test]
fn aic013_hostile_texts_in_every_place_are_drawn() {
    let hostile = format!("a{}", "\u{0301}".repeat(30)).repeat(300);
    let mut state = host(ConversationLimits::default());
    let file = AttachedFile::new("f", hostile.clone()).detail(hostile.clone());
    state
        .talk
        .ask("q", hostile.clone(), vec![file.clone()])
        .unwrap();
    state.talk.attach(file);
    state.talk.begin("a").unwrap();
    state.talk.append(&hostile).unwrap();
    let step = Step::new("s", hostile.clone()).detail(hostile.clone());
    state.talk.step(step).unwrap();
    let source = Source::new("o", hostile.clone()).place(hostile.clone());
    state.talk.source(source.passage(hostile.clone())).unwrap();
    state.talk.finish(AnswerEnd::Failed(hostile));
    let mut rt = shown(state);
    support::click(&mut rt, "c/message/a/steps");
    support::click(&mut rt, "c/message/a/source/o");
    assert!(there(&rt, "c/message/a"));
}

fn with_steps(states: &[StepState]) -> Runtime<Host> {
    let mut rt = answered("Found it", None);
    for (n, state) in states.iter().enumerate() {
        let step = Step::new(format!("s{n}"), format!("Step {n}"));
        let step = step.detail(format!("Detail {n}")).state(*state);
        rt.state.talk.step(step).unwrap();
    }
    support::settle(&mut rt);
    rt
}

/// `AIC-020`, J2.1: the steps are closed at first and say how many they are and how many failed;
/// opened, each shows title, detail and state.
#[test]
fn aic020_steps_are_closed_at_first() {
    use StepState as S;
    let mut rt = with_steps(&[S::Done, S::Failed, S::Rejected, S::Running]);
    let key = "c/message/a/steps";
    let line = format!(
        "{} {}",
        helpers::name_of(&mut rt, key),
        inside(&rt, key).join(" ")
    );
    assert!(line.contains('4'), "{line}");
    let failed = all().steps_failed;
    let told = texts(&rt)
        .into_iter()
        .chain([helpers::name_of(&mut rt, key)]);
    assert!(
        told.into_iter()
            .any(|text| text.contains('1') && failed_part(&failed, &text)),
        "one failed step is not told"
    );
    for hidden in ["Step 0", "Detail 1", "Detail 2"] {
        assert!(!says(&rt, hidden), "{hidden}");
    }
    support::tab_to(&mut rt, key);
    support::press(&mut rt, Key::Enter);
    for n in 0..4 {
        assert!(says(&rt, &format!("Step {n}")) && says(&rt, &format!("Detail {n}")));
    }
    for word in [
        all().step_done,
        all().step_failed,
        all().step_rejected,
        all().step_running,
    ] {
        assert!(says(&rt, &word), "{word}");
    }
    support::click(&mut rt, key);
    assert!(!says(&rt, "Detail 0"));
    let mut rt = with_steps(&[S::Done]);
    let words = texts(&rt).join(" ") + &helpers::name_of(&mut rt, key);
    let word = failed_word(&failed);
    assert!(!words.contains(word), "{word:?} is in {words:?}");
}

/// The longest part of a template without its places.
fn failed_word(template: &str) -> &str {
    let parts = template.split(['{', '}']).step_by(2).map(str::trim);
    parts.max_by_key(|part| part.len()).unwrap_or_default()
}

/// Whether a text holds the words of a template, which may stand inside a longer text.
fn failed_part(template: &str, text: &str) -> bool {
    text.contains(failed_word(template))
}

/// `AIC-020`: each state of a step has a sign of its own shape.
#[test]
fn aic020_each_state_of_a_step_has_its_own_sign() {
    use StepState as S;
    let drawn = |state| {
        let mut rt = with_steps(&[state]);
        for word in [
            &mut rt.state.messages.step_done,
            &mut rt.state.messages.step_failed,
            &mut rt.state.messages.step_rejected,
            &mut rt.state.messages.step_running,
            &mut rt.state.messages.step_skipped,
        ] {
            "same".clone_into(word);
        }
        support::settle(&mut rt);
        support::click(&mut rt, "c/message/a/steps");
        rt.pointer_move(790.0, 690.0);
        support::settle(&mut rt);
        let message = support::rect(&rt, "c/message/a");
        let title = text_rect(&rt, "Step 0");
        let line = [message[0], title[1].round(), message[2], title[3]];
        helpers::crop(&helpers::shape(&helpers::picture(&mut rt, SIZE)), 800, line)
    };
    let all = [S::Done, S::Failed, S::Rejected, S::Skipped, S::Running].map(drawn);
    for (n, one) in all.iter().enumerate() {
        for other in &all[n + 1..] {
            assert!(
                helpers::differences(one, other) > 3,
                "two states look the same"
            );
        }
    }
}

fn with_sources() -> Runtime<Host> {
    let mut rt = answered("As [1](#source-1) and [2](#source-2) say.", None);
    for (name, title) in [("book", "The book"), ("map", "The map")] {
        let source = Source::new(name, title);
        let source = source
            .place(format!("Shelf of {name}"))
            .passage(format!("Words of {name}"));
        rt.state.talk.source(source).unwrap();
    }
    rt.state.talk.finish(AnswerEnd::Done);
    support::settle(&mut rt);
    rt
}

/// `AIC-021`, J2.2: sources are numbered in their order; a citation and a press show place and
/// passage; the whole source is asked for on request.
#[test]
fn aic021_a_citation_and_a_press_show_a_source() {
    let mut rt = with_sources();
    for (name, number, title) in [("book", "1", "The book"), ("map", "2", "The map")] {
        let key = format!("c/message/a/source/{name}");
        let words = helpers::name_of(&mut rt, &key) + &inside(&rt, &key).join(" ");
        assert!(words.contains(number) && words.contains(title), "{words}");
    }
    assert!(!there(&rt, "c/message/a/source-open") && !says(&rt, "Words of map"));
    let place = link(&mut rt, "2").expect("the citation is a link");
    press_at(&mut rt, place);
    assert!(there(&rt, "c/message/a/source-open"));
    assert!(says(&rt, "Shelf of map") && says(&rt, "Words of map"));
    let below = text_rect(&rt, "Words of map")[1];
    assert!(below > place[1]);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    support::click(&mut rt, "c/message/a/source/book");
    assert!(says(&rt, "Shelf of book") && says(&rt, "Words of book"));
    assert!(!says(&rt, "Words of map"));
    let open = like(&rt, "button", &all().open_source);
    press_at(&mut rt, open[0]);
    let event = ConversationEvent::Source {
        answer: id("a"),
        source: id("book"),
    };
    assert_eq!(rt.state.events, [event]);
}

/// `AIC-022`, J2.3: an answer that broke off or was stopped keeps its text, says so and offers to ask
/// again; every ended answer with a text can be copied.
#[test]
fn aic022_an_unfinished_answer_can_be_asked_for_again() {
    for (end, word) in [
        (
            AnswerEnd::Failed("The line is down".to_owned()),
            "The line is down".to_owned(),
        ),
        (AnswerEnd::Stopped, all().stopped),
    ] {
        let mut rt = answered("Half an answer", Some(end));
        assert!(
            says(&rt, "Half an answer") && says(&rt, &word),
            "{:?}",
            texts(&rt)
        );
        support::click(&mut rt, "c/message/a/retry");
        assert_eq!(rt.state.events, [ConversationEvent::Retry(id("a"))]);
        support::click(&mut rt, "c/message/a/copy");
        let write = rt.take_copy_request().expect("a copy is asked for");
        assert!(write.content().text().contains("Half an answer"));
    }
    let mut rt = answered("A whole answer", Some(AnswerEnd::Done));
    assert!(!there(&rt, "c/message/a/retry"));
    support::tab_to(&mut rt, "c/message/a/copy");
    support::press(&mut rt, Key::Enter);
    assert!(rt.take_copy_request().is_some());
    let rt = answered("It runs", None);
    assert!(!there(&rt, "c/message/a/retry") && !there(&rt, "c/message/a/copy"));
    let rt = answered("", Some(AnswerEnd::Stopped));
    assert!(there(&rt, "c/message/a/retry") && !there(&rt, "c/message/a/copy"));
}

/// `AIC-003`, J2.3: the view says that the rest of a cut answer is not shown.
#[test]
fn aic003_a_cut_answer_says_so() {
    let mut state = host(ConversationLimits {
        answer_bytes: 20,
        ..ConversationLimits::default()
    });
    state.talk.begin("a").unwrap();
    state.talk.append("Short text").unwrap();
    let mut rt = shown(state);
    let template = all().cut;
    let told = |rt: &Runtime<Host>| texts(rt).iter().any(|text| fits(&template, text));
    assert!(!told(&rt));
    assert!(rt.state.talk.append("and far too much of it").is_err());
    support::settle(&mut rt);
    assert!(told(&rt) && says(&rt, "Short text"), "{:?}", texts(&rt));
}

/// `AIC-080`, J2.4: the source of a formula shows until the formula has arrived whole; a question
/// stays as it is written.
#[test]
fn aic080_a_formula_is_set_when_it_is_whole() {
    let mut rt = answered("Look: ", None);
    for sign in "$a^2+b^2".chars() {
        append(&mut rt, &sign.to_string());
    }
    assert!(says(&rt, "$a^2+b^2"), "{:?}", texts(&rt));
    append(&mut rt, "$ is it");
    assert!(
        !says(&rt, "a^2+b^2"),
        "the source still shows: {:?}",
        texts(&rt)
    );
    assert!(says(&rt, "is it"));
    rt.state
        .talk
        .ask("q2", "And $c^2$ too?", Vec::new())
        .unwrap();
    support::settle(&mut rt);
    assert!(says(&rt, "And $c^2$ too?"));
}

fn write(rt: &mut Runtime<Host>, words: &str) {
    support::click(rt, "c/question");
    support::type_text(rt, words);
}

fn sent(text: &str) -> ConversationEvent {
    ConversationEvent::Send {
        text: text.to_owned(),
        files: Vec::new(),
    }
}

/// `AIC-030`, `AIC-062`, J3.1: `Shift+Enter` makes a new line, `Enter` and the button send once; the
/// field is empty then and keeps the focus.
#[test]
fn aic030_enter_sends_and_shift_enter_breaks_the_line() {
    let mut rt = shown(host(ConversationLimits::default()));
    support::tab_to(&mut rt, "c/question");
    support::type_text(&mut rt, "  first");
    support::press_with(&mut rt, Key::Enter, SHIFT);
    assert!(rt.state.events.is_empty());
    support::type_text(&mut rt, "second ");
    assert_eq!(rt.state.talk.draft(), "  first\nsecond ");
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [sent("first\nsecond")]);
    assert_eq!(rt.state.talk.draft(), "");
    assert_eq!(support::focused(&rt), "c/question");
    support::type_text(&mut rt, "third");
    support::click(&mut rt, "c/send");
    assert_eq!(rt.state.events[1..], [sent("third")]);
    assert_eq!(rt.state.talk.draft(), "");
    assert_eq!(support::focused(&rt), "c/question");
}

/// `AIC-030`: without a handler of the host nothing is sent, and the text stays.
#[test]
fn aic030_without_a_handler_the_text_stays() {
    let mut state = host(ConversationLimits::default());
    state.handler = false;
    let mut rt = shown(state);
    write(&mut rt, "Hello");
    support::press(&mut rt, Key::Enter);
    if there(&rt, "c/send") {
        let place = support::rect(&rt, "c/send");
        press_at(&mut rt, place);
    }
    assert_eq!(rt.state.talk.draft(), "Hello");
    assert!(rt.state.talk.messages().is_empty());
}

/// `AIC-031`, J3.2: attached files are listed with name and detail, can be taken away and are sent;
/// attaching is offered only if the host says so.
#[test]
fn aic031_files_are_attached_and_taken_away() {
    let mut rt = shown(host(ConversationLimits::default()));
    support::click(&mut rt, "c/attach");
    assert_eq!(rt.state.events, [ConversationEvent::Attach]);
    assert!(rt.state.talk.files().is_empty());
    let plan = AttachedFile::new("plan", "plan.txt").detail("2 KB");
    rt.state.talk.attach(plan.clone());
    rt.state
        .talk
        .attach(AttachedFile::new("a/b", "map.png").detail("9 MB"));
    support::settle(&mut rt);
    let listed = inside(&rt, "c/files").join(" ");
    for part in ["plan.txt", "2 KB", "map.png", "9 MB"] {
        assert!(listed.contains(part), "{part:?} is not in {listed:?}");
    }
    let remove = "c/file/a%2Fb/remove";
    assert!(helpers::name_of(&mut rt, remove).contains("map.png"));
    support::click(&mut rt, remove);
    assert_eq!(rt.state.talk.files(), std::slice::from_ref(&plan));
    write(&mut rt, "Look at this");
    support::press(&mut rt, Key::Enter);
    let event = ConversationEvent::Send {
        text: "Look at this".to_owned(),
        files: vec![plan],
    };
    assert_eq!(rt.state.events[1..], [event]);
    assert!(rt.state.talk.files().is_empty());
    assert!(
        inside(&rt, "c/message/sent1")
            .join(" ")
            .contains("plan.txt")
    );
    rt.state.attaches = false;
    support::settle(&mut rt);
    assert!(!there(&rt, "c/attach"));
}

/// `AIC-032`, J3.3: an empty question and one above the limit are not sent; the second stays, and
/// the view says by how many characters it is too long.
#[test]
fn aic032_a_question_has_a_length() {
    let mut rt = shown(host(ConversationLimits {
        question_letters: 10,
        ..ConversationLimits::default()
    }));
    write(&mut rt, "   ");
    support::press(&mut rt, Key::Enter);
    assert!(rt.state.events.is_empty());
    rt.state.talk.set_draft("äöü4567890123");
    support::settle(&mut rt);
    support::click(&mut rt, "c/question");
    support::press(&mut rt, Key::Enter);
    assert!(rt.state.events.is_empty());
    assert_eq!(rt.state.talk.draft(), "äöü4567890123");
    // 13 characters are 3 more than 10.
    let told = texts(&rt).into_iter();
    let mut told = told.filter(|text| fits(&all().too_long, text));
    assert!(told.any(|text| text.contains('3')), "{:?}", texts(&rt));
    rt.state.talk.set_draft("äöü4567890");
    support::settle(&mut rt);
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [sent("äöü4567890")]);
}

/// `AIC-033`, J3.4: while an answer runs, the view offers to stop it, and the next question can be
/// written.
#[test]
fn aic033_a_running_answer_can_be_stopped() {
    let mut rt = answered("It runs", None);
    assert!(there(&rt, "c/stop") && !there(&rt, "c/send"));
    write(&mut rt, "Next");
    assert_eq!(rt.state.talk.draft(), "Next");
    support::click(&mut rt, "c/stop");
    assert_eq!(rt.state.events, [ConversationEvent::Stop]);
    assert!(there(&rt, "c/send") && !there(&rt, "c/stop"));
    assert_eq!(rt.state.talk.draft(), "Next");
    support::click(&mut rt, "c/question");
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events[1..], [sent("Next")]);
}

/// `AIC-034`, J3.5: a pasted or dropped text with more than `answer_bytes`, and such a draft of the
/// host, is taken back; the field keeps its text and the view says so.
#[test]
fn aic034_too_much_text_is_taken_back() {
    let limits = || ConversationLimits {
        answer_bytes: 100,
        ..ConversationLimits::default()
    };
    let big = "ä".repeat(60);
    for way in 0..3 {
        let mut rt = shown(host(limits()));
        write(&mut rt, "Before");
        let refused = |rt: &Runtime<Host>| texts(rt).iter().any(|t| fits(&all().refused, t));
        assert!(!refused(&rt));
        match way {
            0 => {
                rt.paste(&big);
            }
            1 => {
                let at = middle(support::rect(&rt, "c/question"));
                rt.drop_text(big.clone(), Some(at));
            }
            _ => rt.state.talk.set_draft(big.clone()),
        }
        support::settle(&mut rt);
        assert_eq!(rt.state.talk.draft(), "Before", "way {way}");
        assert!(refused(&rt), "way {way}: {:?}", texts(&rt));
        support::click(&mut rt, "c/question");
        support::press(&mut rt, Key::End);
        support::type_text(&mut rt, "!");
        assert_eq!(rt.state.talk.draft(), "Before!");
    }
    // Together with what is there, exactly 100 bytes are allowed.
    let mut rt = shown(host(limits()));
    write(&mut rt, "Before");
    rt.paste("b".repeat(94));
    support::settle(&mut rt);
    assert_eq!(rt.state.talk.draft().len(), 100);
}

/// `AIC-034`: what is typed above the limit is taken back too.
#[test]
fn aic034_typing_ends_at_the_limit() {
    let mut rt = shown(host(ConversationLimits {
        answer_bytes: 10,
        ..ConversationLimits::default()
    }));
    write(&mut rt, "abcdefghij");
    assert_eq!(rt.state.talk.draft(), "abcdefghij");
    support::type_text(&mut rt, "k");
    assert_eq!(rt.state.talk.draft(), "abcdefghij");
    assert!(texts(&rt).iter().any(|text| fits(&all().refused, text)));
}

/// `AIC-034`, J3.5: a text within `answer_bytes` that is hard to lay out, as all its characters are
/// marks on one letter, is taken back. How long it takes is not measured.
#[test]
fn aic034_a_hostile_text_within_the_limit_is_taken_back() {
    let limits = ConversationLimits::default();
    let hostile = format!("a{}", "\u{20d0}".repeat(80_000));
    assert!(hostile.len() < limits.answer_bytes);
    let mut rt = shown(host(limits));
    write(&mut rt, "Before");
    rt.paste(&hostile);
    support::settle(&mut rt);
    assert_eq!(rt.state.talk.draft(), "Before");
    assert!(texts(&rt).iter().any(|text| fits(&all().refused, text)));
}

/// `AIC-040`, `AIC-062`, J4.1, J4.2: a usual link is reported with its answer and target, by pointer
/// and by key, and is not passed on to be opened; one with another scheme is plain text.
#[test]
fn aic040_links_are_reported_and_open_nothing() {
    let text = "See [the page](https://example.org/a) or [a trap](javascript:alert(1)).";
    let mut rt = answered(text, Some(AnswerEnd::Done));
    assert!(link(&mut rt, "a trap").is_none());
    assert!(says(&rt, "a trap"));
    let place = link(&mut rt, "the page").expect("a usual link");
    press_at(&mut rt, place);
    let event = ConversationEvent::Link {
        answer: id("a"),
        target: LinkTarget::Address("https://example.org/a".to_owned()),
    };
    assert_eq!(rt.state.events, std::slice::from_ref(&event));
    assert!(rt.state.talk.messages().len() == 2);
    assert!(rt.take_url_requests().is_empty(), "the link opens");

    let mut rt = answered(text, Some(AnswerEnd::Done));
    let on_link = |rt: &mut Runtime<Host>| {
        let all = support::nodes(rt);
        all.iter().any(|n| {
            let name = n["name"].as_str().unwrap_or_default();
            n["role"] == "link" && name.contains("the page") && helpers::is(n, "focused")
        })
    };
    let reached = (0..60).any(|_| {
        support::press(&mut rt, Key::Tab);
        on_link(&mut rt)
    });
    assert!(reached, "Tab does not reach the link");
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, std::slice::from_ref(&event));
    assert!(rt.take_url_requests().is_empty(), "the link opens");
}

/// `AIC-041`, J4.1: HTML is text, and a picture is its description.
#[test]
fn aic041_html_and_pictures_are_text() {
    let text = "Some <b>bold</b> words and ![a grey cat](https://example.org/cat.png) here.\n\n<script>alert(1)</script>";
    let mut rt = answered(text, Some(AnswerEnd::Done));
    let drawn = texts(&rt).join(" ");
    for part in ["<b>bold</b>", "a grey cat", "<script>alert(1)</script>"] {
        assert!(drawn.contains(part), "{part:?} is not in {drawn:?}");
    }
    assert!(support::names(&mut rt, "image").is_empty());
    assert!(rt.state.events.is_empty());
}

/// `AIC-042`, J4.3: names, titles, places, reasons and passages show hidden signs by their code and
/// are plain text.
#[test]
fn aic042_hidden_signs_show_their_code() {
    let odd = |word: &str| format!("**{word}**\u{202E}x");
    let seen = |word: &str| format!("**{word}**‹U+202E›x");
    let mut state = host(ConversationLimits::default());
    let file = AttachedFile::new("f", odd("file")).detail(odd("size"));
    state.talk.ask("q", "Look", vec![file.clone()]).unwrap();
    state.talk.begin("a").unwrap();
    state.talk.append("Words").unwrap();
    let step = Step::new("s", odd("step")).detail(odd("detail"));
    state.talk.step(step.state(StepState::Done)).unwrap();
    let source = Source::new("o", odd("title")).place(odd("place"));
    state.talk.source(source.passage(odd("passage"))).unwrap();
    state.talk.finish(AnswerEnd::Failed(odd("reason")));
    let mut rt = shown(state);
    support::click(&mut rt, "c/message/a/steps");
    support::click(&mut rt, "c/message/a/source/o");
    let drawn = texts(&rt).join(" ");
    for word in [
        "file", "size", "step", "detail", "title", "place", "passage", "reason",
    ] {
        assert!(
            drawn.contains(&seen(word)),
            "{:?} is not in {drawn:?}",
            seen(word)
        );
    }
    assert!(!drawn.contains('\u{202E}'));
    rt.state.talk.attach(file);
    support::settle(&mut rt);
    assert!(inside(&rt, "c/files").join(" ").contains(&seen("file")));
}

/// Whether an accessibility node with this key lies inside an article.
fn in_article(rt: &mut Runtime<Host>, key: &str) -> bool {
    fn walk(value: &Value, key: &str, article: bool) -> bool {
        match value {
            Value::Object(map) => {
                let article = article || map.get("role").is_some_and(|role| role == "article");
                (article && map.get("key").is_some_and(|own| own == key))
                    || map.values().any(|v| walk(v, key, article))
            }
            Value::Array(all) => all.iter().any(|v| walk(v, key, article)),
            _ => false,
        }
    }
    let tree = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    walk(&tree, key, false)
}

/// `AIC-050`, J5.1: the approval of actions comes into view below the newest message, outside every
/// article.
#[test]
fn aic050_an_approval_stands_below_the_newest_message() {
    let mut rt = answered(&long(40), Some(AnswerEnd::Done));
    assert!(at_end(&rt));
    rt.state.approval = true;
    support::settle(&mut rt);
    let place = support::rect(&rt, "approve");
    let list = support::rect(&rt, "c/messages");
    assert!(
        place[1] >= list[1] && place[1] + place[3] <= list[1] + list[3] + 1.0,
        "{place:?}"
    );
    let newest = support::rect(&rt, "c/message/a");
    assert!(place[1] >= newest[1] + newest[3] - 1.0);
    assert!(helpers::has_node(&mut rt, "approve") && !in_article(&mut rt, "approve"));
    assert!(in_article(&mut rt, "c/message/a/copy"));
    support::click(&mut rt, "approve");
    assert_eq!(rt.state.approved, 1);
}

/// `AIC-060`, J6.2: every text comes from the messages, the host or the conversation.
#[test]
fn aic060_every_text_comes_from_the_messages_or_the_conversation() {
    use StepState as S;
    let mut rt = with_steps(&[S::Done, S::Failed]);
    rt.state.messages = marked!(
        all(),
        answering,
        assistant,
        attach,
        close_source,
        conversation,
        copied,
        copy,
        cut,
        done,
        empty,
        empty_detail,
        failed,
        files,
        newest,
        no_passage,
        open_source,
        question,
        refused,
        remove_file,
        retry,
        send,
        source,
        sources,
        step_done,
        step_failed,
        step_rejected,
        step_running,
        step_skipped,
        steps,
        steps_failed,
        stop,
        stopped,
        too_long,
        waiting,
        you,
    );
    let own = [
        "What is it?",
        "Found it",
        "Step 0",
        "Step 1",
        "Detail 0",
        "Detail 1",
        "The book",
        "plan.txt",
    ];
    let check = |rt: &mut Runtime<Host>| {
        support::settle(rt);
        let foreign = helpers::foreign(rt, &own);
        assert!(foreign.is_empty(), "{foreign:?}");
    };
    check(&mut rt);
    support::click(&mut rt, "c/message/a/steps");
    rt.state
        .talk
        .source(Source::new("book", "The book"))
        .unwrap();
    rt.state.talk.attach(AttachedFile::new("plan", "plan.txt"));
    check(&mut rt);
    support::click(&mut rt, "c/message/a/source/book");
    rt.state.talk.finish(AnswerEnd::Stopped);
    check(&mut rt);
    rt.state.talk.clear();
    check(&mut rt);
}

/// `AIC-061`, J6.1: with open steps, an open source, a long file name and an approval everything
/// fits into 390 points, and controls are high enough.
#[test]
fn aic061_everything_fits_into_390_points() {
    let mut rt = with_sources();
    rt.state.talk.begin("b").unwrap();
    rt.state.talk.append("Another one").unwrap();
    let step = Step::new("s", "A step with a rather long title that has to wrap");
    rt.state
        .talk
        .step(step.detail("And a long detail ".repeat(5)))
        .unwrap();
    rt.state
        .talk
        .finish(AnswerEnd::Failed("No answer came back in time".to_owned()));
    let name = format!("{}.txt", "a_very_long_name_".repeat(8));
    rt.state
        .talk
        .attach(AttachedFile::new("f", name).detail("2 KB"));
    rt.state.approval = true;
    support::click(&mut rt, "c/message/a/source/map");
    support::click(&mut rt, "c/message/b/steps");
    helpers::resize(&mut rt, (390.0, 1_600.0));
    helpers::all_within(&rt, 390.0);
    helpers::all_high_enough(&rt);
}

/// `AIC-062`: every action works by keys.
#[test]
fn aic062_every_action_works_by_keys() {
    let mut rt = with_sources();
    support::tab_to(&mut rt, "c/message/a/source/map");
    support::press(&mut rt, Key::Enter);
    assert!(says(&rt, "Words of map"));
    let open = like(&rt, "button", &all().open_source)[0];
    tab_into(&mut rt, open);
    support::press(&mut rt, Key::Text(" ".to_owned()));
    assert!(matches!(
        rt.state.events.last(),
        Some(ConversationEvent::Source { .. })
    ));
    press_named(&mut rt, &helpers::filled(&all().close_source, &[]));
    assert!(!says(&rt, "Words of map"));
    rt.state.talk.attach(AttachedFile::new("plan", "plan.txt"));
    support::settle(&mut rt);
    for (key, done) in [
        ("c/file/plan/remove", 0),
        ("c/attach", 1),
        ("c/question", 2),
    ] {
        support::tab_to(&mut rt, key);
        if done == 2 {
            support::type_text(&mut rt, "Hello");
            assert!(!disabled(&mut rt, "c/send"));
            support::tab_to(&mut rt, "c/send");
        }
        support::press(&mut rt, Key::Enter);
        match done {
            0 => assert!(rt.state.talk.files().is_empty()),
            1 => assert_eq!(rt.state.events.last(), Some(&ConversationEvent::Attach)),
            _ => assert_eq!(rt.state.events.last(), Some(&sent("Hello"))),
        }
    }
    rt.state.talk.begin("run").unwrap();
    support::settle(&mut rt);
    support::tab_to(&mut rt, "c/stop");
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events.last(), Some(&ConversationEvent::Stop));
    support::tab_to(&mut rt, "c/message/run/retry");
    support::press(&mut rt, Key::Enter);
    assert_eq!(
        rt.state.events.last(),
        Some(&ConversationEvent::Retry(id("run")))
    );
}
