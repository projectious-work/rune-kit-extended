//! `comments@v1`, the column of conversations: `COM-001` to `COM-022`, `COM-040` to `COM-060`.

use rune_kit_extended::model::base::{Applied, Id, RequestId};
use rune_kit_extended::rune::{Cx, El, Key, Mods, Runtime, el, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::comments::{
    Comment, CommentBadge, CommentEvent, CommentFilter, CommentLimits, CommentThread, Comments,
    CommentsState,
};
use rune_kit_extended::view::editor::{MarkdownEditor, MarkdownEditorState};
use rune_kit_extended::view::messages::CommentMessages;
use rune_kit_extended::view::tokens::Design;

use crate::common::{
    built, controls_have_names, drawn_in, focus_in, in_view, light, limit, name_of, press_named,
    root, says, shows, shows_in, window,
};
use crate::support;

/// A document beside the column, which the focus must never reach by itself.
struct Host {
    com: CommentsState,
    ed: MarkdownEditorState,
    heard: Vec<CommentEvent>,
    handler: bool,
    pressed: usize,
    kit: Kit,
}

fn host(threads: Vec<CommentThread>) -> Host {
    let mut com = CommentsState::new("com");
    com.set_threads(threads)
        .expect("they are within the limits");
    let mut ed = MarkdownEditorState::new("ed");
    ed.open("The document").unwrap();
    Host {
        com,
        ed,
        heard: Vec::new(),
        handler: true,
        pressed: 0,
        kit: light(),
    }
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let mut column = Comments::new(|s: &Host| &s.com, |s: &mut Host| &mut s.com);
    if s.handler {
        column = column.on_event(|s: &mut Host, event, _| s.heard.push(event));
    }
    let document = MarkdownEditor::new(|s: &Host| &s.ed, |s: &mut Host| &mut s.ed)
        .on_event(|_, _, _| ())
        .build(s, &s.kit, &mut layer);
    let badge = CommentBadge::new(3)
        .on_press(|s: &mut Host, tx| {
            s.pressed += 1;
            assert!(s.com.start("The record", tx));
        })
        .build(&s.kit);
    let content = row()
        .w_full()
        .h_full()
        .child(el().w(500.0).h_full().child(document))
        .child(el().w(60.0).key("badge").child(badge))
        .child(el().w(400.0).h_full().child(column.build(s, &s.kit)));
    root(content, layer)
}

fn open(threads: Vec<CommentThread>) -> Runtime<Host> {
    window(host(threads), view)
}

fn words() -> CommentMessages {
    light().ext::<CommentMessages>().into_owned()
}

fn comment(id: &str, text: &str, own: bool) -> Comment {
    let mut comment = Comment::new(
        Id::new(id),
        format!("Author {id}"),
        format!("Time {id}"),
        text,
    );
    comment.own = own;
    comment
}

/// A conversation with a comment of someone else and then one of the user.
fn thread(id: &str) -> CommentThread {
    CommentThread::new(
        Id::new(id),
        format!("About {id}"),
        vec![
            comment(&format!("{id}1"), &format!("First in {id}"), false),
            comment(&format!("{id}2"), &format!("Second in {id}"), true),
        ],
    )
}

fn resolved(id: &str) -> CommentThread {
    let mut thread = thread(id);
    thread.resolved = true;
    thread
}

fn start(rt: &mut Runtime<Host>, about: &'static str) -> bool {
    let mut begun = false;
    rt.update(|s, tx| begun = s.com.start(about, tx));
    support::settle(rt);
    begun
}

fn show(rt: &mut Runtime<Host>, id: &str) -> bool {
    let mut shown = false;
    rt.update(|s, tx| shown = s.com.show(&Id::new(id), tx));
    support::settle(rt);
    shown
}

fn request(event: &CommentEvent) -> Option<RequestId> {
    match event {
        CommentEvent::Add { request, .. }
        | CommentEvent::Reply { request, .. }
        | CommentEvent::Edit { request, .. }
        | CommentEvent::Delete { request, .. }
        | CommentEvent::Resolve { request, .. } => Some(*request),
        _ => None,
    }
}

fn requests(rt: &Runtime<Host>) -> Vec<RequestId> {
    rt.state.heard.iter().filter_map(request).collect()
}

fn last(rt: &Runtime<Host>) -> RequestId {
    *requests(rt).last().expect("the column reported a request")
}

fn done(rt: &mut Runtime<Host>) {
    let request = last(rt);
    assert_eq!(rt.state.com.done(request), Applied::Accepted);
    support::settle(rt);
}

fn failed(rt: &mut Runtime<Host>, reason: &str) {
    let request = last(rt);
    let answer = rt.state.com.failed(request, reason);
    assert_eq!(answer, Applied::Accepted);
    support::settle(rt);
}

/// Writes into the field with this key.
fn write(rt: &mut Runtime<Host>, key: &str, words: &str) {
    support::click(rt, key);
    support::type_text(rt, words);
}

/// `COM-001`: the conversations stand in the order of the host, each with what it is about and its comments.
#[test]
fn com001_conversations_show_in_the_order_of_the_host() {
    let rt = open(vec![thread("b"), thread("a")]);
    for id in ["a", "b"] {
        let key = format!("com/thread/{id}");
        let said = drawn_in(&rt, &key).join(" ");
        assert!(said.contains(&format!("About {id}")));
        for part in ["Author", "Time"] {
            assert!(
                said.contains(&format!("{part} {id}1")) && said.contains(&format!("{part} {id}2"))
            );
        }
        assert!(
            said.contains(&format!("First in {id}")) && said.contains(&format!("Second in {id}"))
        );
    }
    assert!(support::rect(&rt, "com/thread/b")[1] < support::rect(&rt, "com/thread/a")[1]);
}

/// `COM-001`: the user chooses between open, resolved and all, and the column says when there is none.
#[test]
fn com001_the_user_chooses_what_shows() {
    let m = words();
    let mut rt = open(vec![thread("a"), resolved("b")]);
    let seen = |rt: &Runtime<Host>| (shows(rt, "About a"), shows(rt, "About b"));
    assert!(rt.state.com.filter() == CommentFilter::Open);
    assert_eq!(seen(&rt), (true, false));
    for (name, filter, shown) in [
        (&m.resolved, CommentFilter::Resolved, (false, true)),
        (&m.all, CommentFilter::All, (true, true)),
        (&m.open, CommentFilter::Open, (true, false)),
    ] {
        press_named(&mut rt, "com/filter", name);
        assert!(rt.state.com.filter() == filter, "{name}");
        assert_eq!(seen(&rt), shown, "{name}");
    }
    let mut rt = open(Vec::new());
    for (filter, none) in [
        (CommentFilter::Open, &m.none_open),
        (CommentFilter::Resolved, &m.none_resolved),
        (CommentFilter::All, &m.none),
    ] {
        rt.state.com.set_filter(filter);
        support::settle(&mut rt);
        assert!(says(&mut rt, none), "{none}");
    }
}

/// `COM-001`: a changed comment says so.
#[test]
fn com001_a_changed_comment_says_so() {
    let m = words();
    let mut changed = thread("a");
    changed.comments[0].edited = true;
    let rt = open(vec![changed]);
    assert!(shows_in(&rt, "com/thread/a", &m.edited));
    let rt = open(vec![thread("a")]);
    assert!(!shows_in(&rt, "com/thread/a", &m.edited));
}

/// `COM-003`, CJ2.1: an opened conversation is reported and offers a field for an answer.
#[test]
fn com003_an_opened_conversation_offers_a_field() {
    let mut rt = open(vec![thread("a"), thread("b")]);
    assert!(rt.state.com.active().is_none());
    assert!(!built(&rt, "com/thread/a/reply"));
    support::click(&mut rt, "com/thread/a/open");
    assert!(rt.state.com.active() == Some(&Id::new("a")));
    assert!(matches!(rt.state.heard.as_slice(), [CommentEvent::Opened(id)] if *id == Id::new("a")));
    assert!(built(&rt, "com/thread/a/reply") && !built(&rt, "com/thread/b/reply"));
}

/// `COM-004`: a conversation whose words are gone says so and stays.
#[test]
fn com004_a_conversation_without_its_words_says_so() {
    let m = words();
    let mut lost = thread("a");
    lost.lost = true;
    let rt = open(vec![lost, thread("b")]);
    assert!(shows_in(&rt, "com/thread/a", &m.lost) && !shows_in(&rt, "com/thread/b", &m.lost));
    assert!(shows_in(&rt, "com/thread/a", "First in a"));
}

/// `COM-005`: a conversation that the choice hides is shown, opened and scrolled to.
#[test]
fn com005_the_host_shows_a_hidden_conversation() {
    let mut all: Vec<CommentThread> = (0..60).map(|n| thread(&format!("t{n}"))).collect();
    all.push(resolved("z"));
    let mut rt = open(all);
    assert!(show(&mut rt, "z"));
    assert!(rt.state.com.filter() == CommentFilter::All);
    assert!(rt.state.com.active() == Some(&Id::new("z")));
    assert!(in_view(&rt, "com/thread/z"));
    assert!(!show(&mut rt, "nobody"));
}

/// `COM-006`, `COM-010`, `COM-011`, CJ3: the button of a record shows the number and says it; a press starts a comment
/// about the record, and giving it up is reported.
#[test]
fn com006_the_button_of_a_record_starts_a_comment() {
    let mut rt = open(Vec::new());
    assert!(shows_in(&rt, "badge", "3"));
    let names = support::names(&mut rt, "button");
    let name = names.iter().find(|name| name.contains('3'));
    let name = name.expect("the number is said").clone();
    rt.click_by_role("button", &name);
    support::settle(&mut rt);
    assert_eq!(rt.state.pressed, 1);
    assert!(rt.state.com.is_starting() && focus_in(&rt, "com/new"));
    assert!(shows_in(&rt, "com/draft", "The record"));
    support::click(&mut rt, "com/new/cancel");
    assert!(!rt.state.com.is_starting());
    assert!(matches!(
        rt.state.heard.as_slice(),
        [CommentEvent::Discarded]
    ));
}

/// `COM-010`: words in the field stay when the host starts a comment about another place.
#[test]
fn com010_words_in_the_field_stay() {
    let mut rt = open(Vec::new());
    assert!(!rt.state.com.is_starting() && !built(&rt, "com/new"));
    assert!(start(&mut rt, "one place"));
    assert!(focus_in(&rt, "com/new") && shows_in(&rt, "com/draft", "one place"));
    support::type_text(&mut rt, "my words");
    support::click(&mut rt, "ed/source");
    assert!(start(&mut rt, "other place"));
    assert!(focus_in(&rt, "com/new") && shows_in(&rt, "com/new", "my words"));
    assert!(shows_in(&rt, "com/draft", "other place"));
}

/// `COM-010`: while a new comment waits for the host, no other starts, and the host learns it.
#[test]
fn com010_no_second_comment_starts_while_one_waits() {
    let mut rt = open(Vec::new());
    assert!(start(&mut rt, "one place"));
    support::type_text(&mut rt, "words");
    support::click(&mut rt, "com/new/send");
    assert!(
        matches!(rt.state.heard.as_slice(), [CommentEvent::Add { text, .. }] if text == "words")
    );
    assert!(!start(&mut rt, "other place"));
    done(&mut rt);
    assert!(!rt.state.com.is_starting());
    assert!(start(&mut rt, "other place"));
    assert!(!shows_in(&rt, "com/new", "words"));
}

/// `COM-011`: Escape closes a field only without words.
#[test]
fn com011_escape_closes_only_an_empty_field() {
    let mut rt = open(vec![thread("a")]);
    start(&mut rt, "place");
    support::type_text(&mut rt, "x");
    support::press(&mut rt, Key::Escape);
    assert!(rt.state.com.is_starting() && shows_in(&rt, "com/new", "x"));
    assert!(rt.state.heard.is_empty());
    support::click(&mut rt, "com/new");
    support::press(&mut rt, Key::End);
    support::press(&mut rt, Key::Backspace);
    support::press(&mut rt, Key::Escape);
    assert!(!rt.state.com.is_starting());
    assert!(matches!(
        rt.state.heard.as_slice(),
        [CommentEvent::Discarded]
    ));
}

const OWN: &str = "com/thread/a/comment/a2";

/// `COM-012`, CJ2.2: only the own comment can be changed.
#[test]
fn com012_the_user_changes_only_their_own_comment() {
    let mut rt = open(vec![thread("a")]);
    support::click(&mut rt, "com/thread/a/open");
    assert!(built(&rt, &format!("{OWN}/edit")) && built(&rt, &format!("{OWN}/delete")));
    for button in ["edit", "delete"] {
        assert!(!built(&rt, &format!("com/thread/a/comment/a1/{button}")));
    }
    support::click(&mut rt, &format!("{OWN}/edit"));
    let field = format!("{OWN}/edit-field");
    assert!(shows_in(&rt, &field, "Second in a"));
    support::click(&mut rt, &field);
    support::press(&mut rt, Key::End);
    support::type_text(&mut rt, "!");
    support::click(&mut rt, &format!("{field}/send"));
    let found = rt.state.heard.iter().find_map(|event| match event {
        CommentEvent::Edit {
            thread,
            comment,
            text,
            ..
        } => Some((thread.as_str(), comment.as_str(), text.as_str())),
        _ => None,
    });
    assert_eq!(found, Some(("a", "a2", "Second in a!")));
    assert!(!shows(&rt, "First in a!"));
}

/// `COM-012`, CJ2.2: a comment goes only after a question, which the user can answer with no.
#[test]
fn com012_a_comment_goes_only_after_a_question() {
    let m = words();
    let mut rt = open(vec![thread("a")]);
    support::click(&mut rt, "com/thread/a/open");
    support::click(&mut rt, &format!("{OWN}/delete"));
    assert!(requests(&rt).is_empty());
    assert!(says(&mut rt, &m.delete_question) && !says(&mut rt, &m.delete_all_question));
    support::click(&mut rt, &format!("{OWN}/keep"));
    assert!(requests(&rt).is_empty() && !built(&rt, &format!("{OWN}/gone")));
    support::click(&mut rt, &format!("{OWN}/delete"));
    support::click(&mut rt, &format!("{OWN}/gone"));
    assert!(rt.state.heard.iter().any(|event| matches!(event,
        CommentEvent::Delete { thread, comment, .. } if thread.as_str() == "a" && comment.as_str() == "a2")));
    assert!(
        shows(&rt, "Second in a"),
        "it goes when the host takes it away"
    );
}

/// `COM-012`: the question about the first comment says that the whole conversation goes.
#[test]
fn com012_the_first_comment_takes_the_conversation_with_it() {
    let m = words();
    assert_ne!(m.delete_question, m.delete_all_question);
    let mut first = thread("a");
    first.comments[0].own = true;
    let mut rt = open(vec![first]);
    support::click(&mut rt, "com/thread/a/open");
    support::click(&mut rt, "com/thread/a/comment/a1/delete");
    assert!(says(&mut rt, &m.delete_all_question));
}

/// `COM-013`, CJ2.3: the user resolves a conversation and opens it again; a resolved one has no field.
#[test]
fn com013_a_resolved_conversation_offers_no_field() {
    let mut rt = open(vec![thread("a")]);
    rt.state.com.set_filter(CommentFilter::All);
    support::click(&mut rt, "com/thread/a/open");
    support::click(&mut rt, "com/thread/a/resolve");
    let told = |rt: &Runtime<Host>| {
        let all = rt.state.heard.iter().rev();
        all.filter_map(|event| match event {
            CommentEvent::Resolve { resolved, .. } => Some(*resolved),
            _ => None,
        })
        .next()
    };
    assert_eq!(told(&rt), Some(true));
    done(&mut rt);
    rt.state.com.set_threads(vec![resolved("a")]).unwrap();
    support::settle(&mut rt);
    if rt.state.com.active().is_none() {
        support::click(&mut rt, "com/thread/a/open");
    }
    assert!(!built(&rt, "com/thread/a/reply") && !built(&rt, &format!("{OWN}/edit-field")));
    support::click(&mut rt, "com/thread/a/resolve");
    assert_eq!(told(&rt), Some(false));
}

/// `COM-014`: words in the fields stay for each conversation while others arrive.
#[test]
fn com014_words_stay_while_other_conversations_arrive() {
    let mut rt = open(vec![thread("a"), thread("b")]);
    for id in ["a", "b"] {
        support::click(&mut rt, &format!("com/thread/{id}/open"));
        write(
            &mut rt,
            &format!("com/thread/{id}/reply"),
            &format!("answer to {id}"),
        );
    }
    let now = vec![thread("new"), thread("b"), thread("a")];
    rt.state.com.set_threads(now).unwrap();
    support::settle(&mut rt);
    assert!(shows_in(&rt, "com/thread/b/reply", "answer to b"));
    support::click(&mut rt, "com/thread/a/open");
    assert!(shows_in(&rt, "com/thread/a/reply", "answer to a"));
}

/// `COM-014`: several comments can be changed at once, and an answer closes only the field of its request.
#[test]
fn com014_an_answer_closes_only_its_own_field() {
    let mut both = thread("a");
    both.comments[0].own = true;
    let mut rt = open(vec![both]);
    support::click(&mut rt, "com/thread/a/open");
    let other = "com/thread/a/comment/a1";
    support::click(&mut rt, &format!("{OWN}/edit"));
    support::click(&mut rt, &format!("{other}/edit"));
    write(&mut rt, &format!("{other}/edit-field"), "zz");
    write(&mut rt, "com/thread/a/reply", "answer");
    write(&mut rt, &format!("{OWN}/edit-field"), "yy");
    support::click(&mut rt, &format!("{OWN}/edit-field/send"));
    done(&mut rt);
    assert!(!built(&rt, &format!("{OWN}/edit-field")));
    assert!(shows_in(&rt, &format!("{other}/edit-field"), "zz"));
    assert!(shows_in(&rt, "com/thread/a/reply", "answer"));
}

/// `COM-020`: only one request is open at a time; each has a number of its own, and an answer counts once.
#[test]
fn com020_one_request_is_open_at_a_time() {
    let mut rt = open(vec![thread("a")]);
    support::click(&mut rt, "com/thread/a/open");
    write(&mut rt, "com/thread/a/reply", "answer");
    support::click(&mut rt, "com/thread/a/reply/send");
    assert!(rt.state.heard.iter().any(|event| matches!(event,
        CommentEvent::Reply { thread, text, .. } if thread.as_str() == "a" && text == "answer")));
    assert_eq!(requests(&rt).len(), 1);
    let first = last(&rt);
    for key in ["com/thread/a/reply/send", "com/thread/a/resolve"] {
        if built(&rt, key) {
            support::click(&mut rt, key);
        }
    }
    assert_eq!(requests(&rt).len(), 1, "the first one is still open");
    let other = RequestId(first.0.wrapping_add(1_000));
    assert_eq!(rt.state.com.done(other), Applied::Stale);
    assert_eq!(rt.state.com.failed(other, "no"), Applied::Stale);
    done(&mut rt);
    assert_eq!(rt.state.com.done(first), Applied::Stale);
    support::click(&mut rt, "com/thread/a/resolve");
    assert_eq!(requests(&rt).len(), 2);
    assert_ne!(last(&rt), first);
}

/// `COM-021`, CJ2.1: a failure shows its reason at the place of the action, and the words stay.
#[test]
fn com021_a_failure_keeps_the_words() {
    let mut rt = open(vec![thread("a")]);
    support::click(&mut rt, "com/thread/a/open");
    write(&mut rt, "com/thread/a/reply", "answer");
    support::click(&mut rt, "com/thread/a/reply/send");
    failed(&mut rt, "The line is down");
    assert!(shows_in(&rt, "com/thread/a", "The line is down"));
    assert!(shows_in(&rt, "com/thread/a/reply", "answer"));
    support::click(&mut rt, "com/thread/a/reply/send");
    assert_eq!(requests(&rt).len(), 2);
    done(&mut rt);
    assert!(!shows(&rt, "The line is down"));
    assert!(!built(&rt, "com/thread/a/reply") || !shows_in(&rt, "com/thread/a/reply", "answer"));
}

/// `COM-021`: where the place of the action does not show, the reason stands above, leads there and can be dismissed.
#[test]
fn com021_a_reason_of_a_hidden_place_stands_above() {
    for leads in [true, false] {
        let mut rt = open(vec![thread("a"), thread("b")]);
        support::click(&mut rt, "com/thread/a/open");
        write(&mut rt, "com/thread/a/reply", "answer");
        support::click(&mut rt, "com/thread/a/reply/send");
        support::click(&mut rt, "com/thread/b/open");
        assert!(!built(&rt, "com/failed"));
        failed(&mut rt, "The line is down");
        assert!(shows_in(&rt, "com/failed", "The line is down"));
        if leads {
            support::click(&mut rt, "com/failed/open");
            assert!(rt.state.com.active() == Some(&Id::new("a")));
            assert!(shows_in(&rt, "com/thread/a/reply", "answer"));
        } else {
            support::click(&mut rt, "com/failed/dismiss");
            assert!(!built(&rt, "com/failed") && !shows(&rt, "The line is down"));
        }
    }
}

/// `COM-022`, CJ1.2: when a field goes away after sending, the focus stays in the column.
#[test]
fn com022_the_focus_stays_in_the_column() {
    let mut rt = open(vec![thread("a")]);
    support::click(&mut rt, "ed/source");
    start(&mut rt, "place");
    support::type_text(&mut rt, "words");
    support::press_with(&mut rt, Key::Enter, Mods::CMD);
    done(&mut rt);
    rt.state
        .com
        .set_threads(vec![thread("a"), thread("n")])
        .unwrap();
    support::settle(&mut rt);
    assert!(!built(&rt, "com/new"));
    assert!(
        support::focused(&rt).starts_with("com"),
        "{}",
        support::focused(&rt)
    );
    support::click(&mut rt, "com/thread/a/open");
    support::click(&mut rt, &format!("{OWN}/edit"));
    support::click(&mut rt, &format!("{OWN}/edit-field"));
    support::type_text(&mut rt, "!");
    support::press_with(&mut rt, Key::Enter, Mods::CMD);
    done(&mut rt);
    assert!(!built(&rt, &format!("{OWN}/edit-field")));
    assert!(support::focused(&rt).starts_with("com"));
    support::type_text(&mut rt, "zzz");
    assert_eq!(rt.state.ed.text(), "The document");
}

/// `COM-040`, CJ4.1: the limits of the catalog, each exactly and one above; a refusal changes nothing.
#[test]
fn com040_conversations_above_a_limit_are_refused() {
    let normal = CommentLimits::default();
    assert_eq!(
        (normal.threads, normal.comments, normal.text_bytes),
        (2_000, 200, 10_000)
    );
    let limits = CommentLimits {
        threads: 2,
        comments: 3,
        text_bytes: 10,
    };
    let made = |threads: usize, comments: usize, text: &str| -> Vec<CommentThread> {
        let of = |n: usize| {
            let all = (0..comments).map(|c| comment(&format!("{n}-{c}"), text, false));
            CommentThread::new(Id::new(format!("{n}")), "", all.collect())
        };
        (0..threads).map(of).collect()
    };
    let mut com = CommentsState::new("com");
    com.set_limits(limits);
    com.set_threads(made(2, 3, "0123456789"))
        .expect("it is at every limit");
    assert_eq!(limit(com.set_threads(made(3, 1, "x"))), "threads");
    assert_eq!(limit(com.set_threads(made(1, 4, "x"))), "comments");
    assert_eq!(
        limit(com.set_threads(made(1, 1, "0123456789a"))),
        "text_bytes"
    );
    assert_eq!(com.threads().count(), 2);
}

/// `COM-041`: a comment above `text_bytes` is not sent, and the column says so; one exactly at it is.
#[test]
fn com041_a_long_comment_is_not_sent() {
    let m = words();
    let mut rt = open(Vec::new());
    rt.state.com.set_limits(CommentLimits {
        text_bytes: 5,
        ..CommentLimits::default()
    });
    start(&mut rt, "place");
    support::type_text(&mut rt, "äbcde");
    support::press_with(&mut rt, Key::Enter, Mods::CMD);
    assert!(requests(&rt).is_empty());
    assert!(says(&mut rt, &m.too_long));
    support::press(&mut rt, Key::Backspace);
    support::press_with(&mut rt, Key::Enter, Mods::CMD);
    assert_eq!(requests(&rt).len(), 1, "five bytes are allowed");
}

/// `COM-041`, CJ4.1: words that take the layout too much work are taken back in a field.
#[test]
fn com041_words_of_too_much_work_are_taken_back() {
    let mut rt = open(Vec::new());
    start(&mut rt, "place");
    support::type_text(&mut rt, "ok");
    rt.paste("\u{20d0}".repeat(3_000));
    support::settle(&mut rt);
    support::press_with(&mut rt, Key::Enter, Mods::CMD);
    assert!(matches!(rt.state.heard.as_slice(), [CommentEvent::Add { text, .. }] if text == "ok"));
}

/// `COM-041`, CJ4.1: long signs, joined letters and turned text of others are drawn.
#[test]
fn com041_hostile_comments_are_drawn() {
    let hostile = [
        "w".repeat(10_000),
        "\u{20d0}".repeat(3_000),
        "\u{202e}turned\u{0}".to_owned(),
        "\n".repeat(9_000),
        "漢".repeat(3_000),
    ];
    for text in hostile {
        let mut all = thread("a");
        all.comments[0].text.clone_from(&text);
        all.comments[0].author = text.chars().take(200).collect();
        all.about = text.chars().take(200).collect();
        let mut rt = open(vec![all, thread("b")]);
        support::click(&mut rt, "com/thread/a/open");
        assert!(rt.state.com.active() == Some(&Id::new("a")));
    }
}

/// `COM-041`, security of the contract: words are plain text; no link in them counts.
#[test]
fn com041_words_are_plain_text() {
    let mut plain = thread("a");
    plain.comments[0].text = "**no** [link](https://x.org)".into();
    let mut rt = open(vec![plain]);
    assert!(shows(&rt, "**no** [link](https://x.org)"));
    assert!(support::names(&mut rt, "link").is_empty());
}

/// `COM-050`: each control is at least 44 points high where the kit asks for touch, and distances follow the design
/// layer.
#[test]
fn com050_controls_are_high_enough_and_distances_follow() {
    let mut s = host(vec![thread("a")]);
    s.kit = s.kit.with_touch_controls(true);
    let mut rt = window(s, view);
    support::click(&mut rt, "com/thread/a/open");
    let mut seen = 0;
    for e in rt.elements() {
        let own = e.key.as_deref().is_some_and(|key| key.starts_with("com/"));
        let control = ["button", "radio", "tab", "textbox"].contains(&e.role);
        if own && control && !e.exiting && e.visible[3] > 0.5 {
            assert!(e.rect[3].max(e.target[3]) >= 43.9, "{:?}", e.key);
            seen += 1;
        }
    }
    assert!(seen > 3);
    let place = |by: f32| {
        let mut s = host(vec![thread("a"), thread("b")]);
        let mut design = s.kit.ext::<Design>().into_owned();
        design.space.related *= by;
        design.space.group *= by;
        design.space.control *= by;
        design.space.panel *= by;
        s.kit = s.kit.with_ext(design);
        support::rect(&window(s, view), "com/thread/b")
    };
    assert_ne!(place(1.0), place(3.0));
}

/// `COM-051`, CJ2 with the keyboard alone: open, answer, send with the command key and Enter, and resolve.
#[test]
fn com051_a_conversation_goes_on_with_the_keyboard_alone() {
    let mut rt = open(vec![thread("a"), thread("b")]);
    support::tab_to(&mut rt, "com/thread/b/open");
    support::press(&mut rt, Key::Enter);
    assert!(rt.state.com.active() == Some(&Id::new("b")));
    if !focus_in(&rt, "com/thread/b/reply") {
        support::tab_to(&mut rt, "com/thread/b/reply");
    }
    support::type_text(&mut rt, "answer");
    support::press_with(&mut rt, Key::Enter, Mods::CMD);
    assert!(rt.state.heard.iter().any(|event| matches!(event,
        CommentEvent::Reply { thread, text, .. } if thread.as_str() == "b" && text == "answer")));
    done(&mut rt);
    support::tab_to(&mut rt, "com/thread/b/resolve");
    support::press(&mut rt, Key::Enter);
    assert_eq!(requests(&rt).len(), 2);
    done(&mut rt);
    for button in ["delete", "gone"] {
        support::tab_to(&mut rt, &format!("com/thread/b/comment/b2/{button}"));
        support::press(&mut rt, Key::Enter);
    }
    assert_eq!(requests(&rt).len(), 3);
    controls_have_names(&rt);
    assert!(!name_of(&rt, "com/thread/a").is_empty());
}

/// `COM-052`: without a handler the conversations show, and nothing that changes them is offered.
#[test]
fn com052_without_a_handler_nothing_is_offered() {
    let mut s = host(vec![thread("a")]);
    s.handler = false;
    let mut rt = window(s, view);
    assert!(shows(&rt, "First in a") && shows(&rt, "Author a2"));
    if built(&rt, "com/thread/a/open") {
        support::click(&mut rt, "com/thread/a/open");
    }
    for key in [
        "com/thread/a/reply",
        "com/thread/a/resolve",
        "com/thread/a/comment/a2/edit",
        "com/thread/a/comment/a2/delete",
    ] {
        assert!(!built(&rt, key), "{key}");
    }
}

/// `COM-053`: of 2,000 conversations only those near the view are drawn.
#[test]
fn com053_only_conversations_near_the_view_are_drawn() {
    let rt = open((0..2_000).map(|n| thread(&format!("t{n}"))).collect());
    let all = rt.elements().into_iter().filter(|e| {
        let text = e.text.as_deref().unwrap_or_default();
        text.contains("About t")
    });
    assert!((1..200).contains(&all.count()));
}

/// `COM-060`: the debug output of state, conversations, comments and events holds no words, no name and no reason.
#[test]
fn com060_no_words_in_the_debug_output() {
    let secret = "topsecret";
    let mut own = Comment::new(Id::new("c"), secret, secret, secret);
    own.own = true;
    let one = CommentThread::new(Id::new("a"), secret, vec![own.clone()]);
    let mut rt = open(vec![one.clone()]);
    support::click(&mut rt, "com/thread/a/open");
    write(&mut rt, "com/thread/a/reply", secret);
    support::click(&mut rt, "com/thread/a/reply/send");
    failed(&mut rt, secret);
    support::click(&mut rt, "com/thread/a/comment/c/edit");
    write(&mut rt, "com/thread/a/comment/c/edit-field", secret);
    support::click(&mut rt, "com/thread/a/comment/c/edit-field/send");
    assert!(rt.state.heard.len() >= 3);
    let said = format!("{:?} {one:?} {own:?} {:?}", rt.state.com, rt.state.heard);
    assert!(!said.contains(secret));
}
