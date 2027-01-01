//! Comments (`comments@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "editors")]

use rune_kit_extended::model::base::{Applied, Id, ModelError, RequestId};
use rune_kit_extended::model::editor::TextPlace;
use rune_kit_extended::rune::{Color, Cx, El, Env, Key, Mods, Runtime, col, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::comments::{
    Comment, CommentBadge, CommentEvent, CommentFilter, CommentLimits, CommentThread, Comments,
    CommentsState,
};
use rune_kit_extended::view::editor::{
    BlockEditor, BlockEditorEvent, BlockEditorState, MarkdownEditor, MarkdownEditorEvent,
    MarkdownEditorState,
};
use rune_kit_extended::view::messages::{CommentMessages, EditorMessages, german};
use rune_kit_extended::view::tokens::EditorTokens;

#[path = "support/editor_window.rs"]
mod window;

use window::{COMMAND, chord, click, focused, has, nodes, press, says, settle, write};

const SHIFT: Mods = Mods {
    shift: true,
    cmd: false,
    ..COMMAND
};

struct App {
    kit: Kit,
    state: CommentsState,
    markdown: MarkdownEditorState,
    blocks: BlockEditorState,
    events: Vec<CommentEvent>,
    wanted: Vec<TextPlace>,
    reached: Vec<Id>,
    listens: bool,
    shows: Shows,
    pressed: usize,
}

#[derive(PartialEq)]
enum Shows {
    Pane,
    Markdown,
    Blocks,
}

fn app(shows: Shows) -> App {
    App {
        kit: Kit::neutral(false),
        state: CommentsState::new("c"),
        markdown: MarkdownEditorState::new("m"),
        blocks: BlockEditorState::new("b"),
        events: Vec::new(),
        wanted: Vec::new(),
        reached: Vec::new(),
        listens: true,
        shows,
        pressed: 0,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let main = match app.shows {
        Shows::Pane => {
            let mut pane = Comments::new(|app: &App| &app.state, |app: &mut App| &mut app.state);
            if app.listens {
                pane = pane.on_event(|app, event, _| app.events.push(event));
            }
            let badge = CommentBadge::new(3)
                .on_press(|app: &mut App, _| app.pressed += 1)
                .build(&app.kit)
                .key("badge");
            col()
                .size(360.0, 700.0)
                .child(row().child(badge))
                .child(pane.build(app, &app.kit))
        }
        Shows::Markdown => {
            MarkdownEditor::new(|app: &App| &app.markdown, |app: &mut App| &mut app.markdown)
                .comment_button(true)
                .on_event(|app, event, _| match event {
                    MarkdownEditorEvent::CommentWanted(place) => app.wanted.push(place),
                    MarkdownEditorEvent::PlaceReached(id) => app.reached.push(id),
                    _ => {}
                })
                .build(app, &app.kit, &mut layer)
        }
        Shows::Blocks => BlockEditor::new(|app: &App| &app.blocks, |app: &mut App| &mut app.blocks)
            .comment_button(true)
            .on_event(|app, event, _| match event {
                BlockEditorEvent::CommentWanted(place) => app.wanted.push(place),
                BlockEditorEvent::PlaceReached(id) => app.reached.push(id),
                _ => {}
            })
            .build(app, &app.kit, &mut layer),
    };
    col().size(1000.0, 700.0).child(main).children(layer)
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (1000.0, 700.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn comment(id: &str, author: &str, text: &str, own: bool) -> Comment {
    Comment {
        id: Id::new(id),
        author: author.into(),
        when: "09:12".into(),
        text: text.into(),
        edited: false,
        own,
    }
}

fn thread(id: &str, comments: Vec<Comment>) -> CommentThread {
    CommentThread {
        id: Id::new(id),
        about: format!("words of {id}"),
        lost: false,
        resolved: false,
        comments,
    }
}

/// Two open conversations and one that is done.
fn three() -> Vec<CommentThread> {
    let own = comment("c2", "Ben", "The answer", true);
    let mut done = thread("t3", vec![comment("c4", "Chris", "Long ago", false)]);
    done.resolved = true;
    vec![
        thread("t1", vec![comment("c1", "Ada", "The question", false), own]),
        thread("t2", vec![comment("c3", "Ben", "Mine alone", true)]),
        done,
    ]
}

fn pane() -> Runtime<App> {
    let mut app = app(Shows::Pane);
    app.state.set_threads(three()).unwrap();
    run(app)
}

fn last(rt: &Runtime<App>) -> CommentEvent {
    rt.state.events.last().unwrap().clone()
}

#[test]
fn com001_the_column_shows_the_conversations_of_the_filter() {
    let mut rt = pane();
    assert!(says(&mut rt, "The question") && says(&mut rt, "Mine alone"));
    assert!(!says(&mut rt, "Long ago"));
    rt.state.state.set_filter(CommentFilter::Resolved);
    settle(&mut rt);
    assert!(says(&mut rt, "Long ago") && !says(&mut rt, "The question"));
    rt.state.state.set_filter(CommentFilter::All);
    settle(&mut rt);
    assert!(says(&mut rt, "Long ago") && says(&mut rt, "The question"));
    rt.state.state.set_threads(Vec::new()).unwrap();
    settle(&mut rt);
    assert!(says(&mut rt, "No comments yet"));
}

#[test]
fn com020_and_com021_an_answer_goes_to_the_host_and_the_words_stay_until_it_is_done() {
    let mut rt = pane();
    click(&mut rt, "c/thread/t1/open");
    assert_eq!(last(&rt), CommentEvent::Opened(Id::new("t1")));
    click(&mut rt, "c/thread/t1/reply");
    write(&mut rt, " One");
    press(&mut rt, Key::Enter);
    write(&mut rt, "Two ");
    chord(&mut rt, Key::Enter, COMMAND);
    let CommentEvent::Reply {
        request,
        thread,
        text,
    } = last(&rt)
    else {
        panic!("{:?}", rt.state.events);
    };
    assert_eq!((thread, &*text), (Id::new("t1"), "One\nTwo"));
    let count = rt.state.events.len();
    chord(&mut rt, Key::Enter, COMMAND);
    assert_eq!(rt.state.events.len(), count, "one request at a time");
    assert_eq!(
        rt.state.state.failed(request, "no connection"),
        Applied::Accepted
    );
    settle(&mut rt);
    assert!(says(&mut rt, "Not done: no connection") && says(&mut rt, "Two"));
    click(&mut rt, "c/thread/t1/reply/send");
    let CommentEvent::Reply { request: again, .. } = last(&rt) else {
        panic!("{:?}", rt.state.events);
    };
    assert_eq!(rt.state.state.done(request), Applied::Stale);
    assert_eq!(rt.state.state.done(again), Applied::Accepted);
    settle(&mut rt);
    assert!(!says(&mut rt, "Two") && !says(&mut rt, "Not done"));
}

fn request(event: &CommentEvent) -> RequestId {
    match event {
        CommentEvent::Add { request, .. }
        | CommentEvent::Reply { request, .. }
        | CommentEvent::Edit { request, .. }
        | CommentEvent::Delete { request, .. }
        | CommentEvent::Resolve { request, .. } => *request,
        _ => panic!("{event:?}"),
    }
}

#[test]
fn com014_words_that_are_not_sent_outlive_the_answer_to_others() {
    let mut rt = pane();
    click(&mut rt, "c/thread/t1/open");
    click(&mut rt, "c/thread/t1/comment/c2/edit");
    write(&mut rt, " one");
    click(&mut rt, "c/thread/t1/comment/c2/edit-field/send");
    let sent = request(&last(&rt));
    click(&mut rt, "c/thread/t2/open");
    click(&mut rt, "c/thread/t2/comment/c3/edit");
    write(&mut rt, " two");
    assert_eq!(rt.state.state.done(sent), Applied::Accepted);
    settle(&mut rt);
    assert!(
        says(&mut rt, "Mine alone two"),
        "only the one that was sent"
    );
    assert!(!says(&mut rt, "The answer one"));
    // Two fields at a time keep their words.
    click(&mut rt, "c/thread/t1/open");
    click(&mut rt, "c/thread/t1/comment/c2/edit");
    write(&mut rt, " three");
    assert!(says(&mut rt, "Mine alone two") && says(&mut rt, "The answer three"));
    click(&mut rt, "c/thread/t1/comment/c2/edit-field/cancel");
    assert!(says(&mut rt, "Mine alone two") && !says(&mut rt, "The answer three"));
}

#[test]
fn com010_no_new_comment_starts_while_one_is_sent() {
    let mut rt = pane();
    starts(&mut rt, "Place A");
    write(&mut rt, "About A");
    click(&mut rt, "c/new/send");
    let sent = request(&last(&rt));
    rt.update(|app: &mut App, tx| assert!(!app.state.start("Place B", tx)));
    settle(&mut rt);
    assert!(says(&mut rt, "Place A") && !says(&mut rt, "Place B"));
    assert_eq!(rt.state.state.done(sent), Applied::Accepted);
    starts(&mut rt, "Place B");
    assert!(says(&mut rt, "Place B") && !says(&mut rt, "About A"));
}

#[test]
fn com021_a_reason_shows_when_another_conversation_is_open() {
    for delete in [false, true] {
        let mut rt = pane();
        click(&mut rt, "c/thread/t1/open");
        if delete {
            click(&mut rt, "c/thread/t1/comment/c2/delete");
            click(&mut rt, "c/thread/t1/comment/c2/gone");
        } else {
            click(&mut rt, "c/thread/t1/reply");
            write(&mut rt, "Yes");
            click(&mut rt, "c/thread/t1/reply/send");
        }
        let sent = request(&last(&rt));
        click(&mut rt, "c/thread/t2/open");
        rt.state.state.set_filter(CommentFilter::Resolved);
        assert_eq!(rt.state.state.failed(sent, "no room"), Applied::Accepted);
        settle(&mut rt);
        assert!(says(&mut rt, "Not done: no room") && says(&mut rt, "words of t1"));
        // It leads to the conversation, where the reason stands at its action.
        click(&mut rt, "c/failed/open");
        assert_eq!(last(&rt), CommentEvent::Opened(Id::new("t1")));
        assert!(rt.presented("c/failed").is_none());
        assert!(says(&mut rt, "Not done: no room"));
        let there = if delete {
            "Delete this comment?"
        } else {
            "Yes"
        };
        assert!(says(&mut rt, there));
        assert_eq!(focused(&mut rt), "words of t1");
    }
    // The reason can be sent away, also when the conversation is gone.
    let mut rt = pane();
    click(&mut rt, "c/thread/t1/resolve");
    let sent = request(&last(&rt));
    rt.state.state.set_threads(Vec::new()).unwrap();
    assert_eq!(rt.state.state.failed(sent, "it is gone"), Applied::Accepted);
    settle(&mut rt);
    assert!(says(&mut rt, "Not done: it is gone"));
    click(&mut rt, "c/failed/dismiss");
    assert!(!says(&mut rt, "Not done"));
    assert_eq!(focused(&mut rt), "Comments");
}

#[test]
fn com012_the_user_changes_only_their_own_comments() {
    let mut rt = pane();
    click(&mut rt, "c/thread/t1/open");
    let keys: Vec<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    assert!(!keys.contains(&"c/thread/t1/comment/c1/edit".to_owned()));
    click(&mut rt, "c/thread/t1/comment/c2/edit");
    assert_eq!(focused(&mut rt), "Edit");
    write(&mut rt, "!");
    click(&mut rt, "c/thread/t1/comment/c2/edit-field/send");
    let CommentEvent::Edit {
        request,
        comment,
        text,
        ..
    } = last(&rt)
    else {
        panic!("{:?}", rt.state.events);
    };
    assert_eq!((comment, &*text), (Id::new("c2"), "The answer!"));
    assert_eq!(rt.state.state.done(request), Applied::Accepted);
    settle(&mut rt);
    click(&mut rt, "c/thread/t1/comment/c2/edit");
    click(&mut rt, "c/thread/t1/comment/c2/edit-field/cancel");
    assert!(says(&mut rt, "The answer"), "the text of the host");
}

#[test]
fn com012_a_comment_goes_only_after_a_question() {
    let mut rt = pane();
    click(&mut rt, "c/thread/t1/open");
    let count = rt.state.events.len();
    click(&mut rt, "c/thread/t1/comment/c2/delete");
    assert!(says(&mut rt, "Delete this comment?"));
    assert_eq!(focused(&mut rt), "Cancel", "the harmless button");
    press(&mut rt, Key::Enter);
    assert!(!says(&mut rt, "Delete this comment?"));
    assert_eq!(rt.state.events.len(), count);
    click(&mut rt, "c/thread/t1/comment/c2/delete");
    click(&mut rt, "c/thread/t1/comment/c2/gone");
    assert!(matches!(last(&rt), CommentEvent::Delete { comment, .. } if comment == Id::new("c2")));
    let mut rt = pane();
    click(&mut rt, "c/thread/t2/open");
    click(&mut rt, "c/thread/t2/comment/c3/delete");
    assert!(says(&mut rt, "Delete the whole conversation?"));
}

#[test]
fn com013_a_conversation_ends_and_goes_on() {
    let mut rt = pane();
    click(&mut rt, "c/thread/t2/resolve");
    let CommentEvent::Resolve {
        request, resolved, ..
    } = last(&rt)
    else {
        panic!("{:?}", rt.state.events);
    };
    assert!(resolved);
    assert_eq!(rt.state.state.done(request), Applied::Accepted);
    let mut threads = three();
    threads[1].resolved = true;
    rt.state.state.set_threads(threads).unwrap();
    rt.state.state.set_filter(CommentFilter::Resolved);
    settle(&mut rt);
    click(&mut rt, "c/thread/t2/resolve");
    assert!(matches!(
        last(&rt),
        CommentEvent::Resolve {
            resolved: false,
            ..
        }
    ));
}

/// Starts a comment with a key, as an editor does.
fn starts(rt: &mut Runtime<App>, about: &'static str) {
    let about = about.to_owned();
    rt.update(move |app: &mut App, tx| assert!(app.state.start(about, tx)));
    settle(rt);
}

#[test]
fn com010_and_com011_a_new_comment_can_be_written_and_given_up() {
    let mut rt = pane();
    starts(&mut rt, "Booking 12");
    assert!(says(&mut rt, "Booking 12"));
    assert_eq!(focused(&mut rt), "Comment");
    write(&mut rt, "Is it paid?");
    press(&mut rt, Key::Escape);
    assert!(rt.state.state.is_starting(), "written words stay");
    starts(&mut rt, "Booking 13");
    assert!(says(&mut rt, "Is it paid?") && says(&mut rt, "Booking 13"));
    click(&mut rt, "c/new/send");
    let CommentEvent::Add { request, text } = last(&rt) else {
        panic!("{:?}", rt.state.events);
    };
    assert_eq!(text, "Is it paid?");
    assert_eq!(rt.state.state.done(request), Applied::Accepted);
    assert!(!rt.state.state.is_starting());
    starts(&mut rt, "Booking 14");
    press(&mut rt, Key::Escape);
    assert_eq!(last(&rt), CommentEvent::Discarded);
    assert!(!rt.state.state.is_starting());
}

#[test]
fn com014_what_the_user_writes_stays_when_other_comments_arrive() {
    let mut rt = pane();
    click(&mut rt, "c/thread/t1/open");
    click(&mut rt, "c/thread/t1/reply");
    write(&mut rt, "Half a sen");
    let mut threads = three();
    threads.insert(0, thread("t0", vec![comment("c9", "Dana", "New", false)]));
    rt.state.state.set_threads(threads).unwrap();
    settle(&mut rt);
    write(&mut rt, "tence");
    assert!(says(&mut rt, "New") && says(&mut rt, "Half a sentence"));
    assert_eq!(rt.state.state.active(), Some(&Id::new("t1")));
    rt.state.state.set_threads(Vec::new()).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.state.active(), None);
}

#[test]
fn com005_show_opens_a_conversation_that_the_filter_hides() {
    let mut rt = pane();
    rt.update(|app: &mut App, tx| {
        assert!(app.state.show(&Id::new("t3"), tx));
        assert!(!app.state.show(&Id::new("none"), tx));
    });
    settle(&mut rt);
    assert_eq!(rt.state.state.filter(), CommentFilter::All);
    assert!(says(&mut rt, "Long ago"));
}

#[test]
fn com052_without_a_host_that_listens_it_is_only_read() {
    let mut app = app(Shows::Pane);
    app.state.set_threads(three()).unwrap();
    app.listens = false;
    let mut rt = run(app);
    click(&mut rt, "c/thread/t1/open");
    let named = |rt: &mut Runtime<App>, name| has(rt, "button", name) || has(rt, "textbox", name);
    for name in ["Reply", "Edit", "Delete", "Resolve"] {
        assert!(!named(&mut rt, name), "{name}");
    }
}

#[test]
fn com006_the_button_of_a_record_says_the_number() {
    let mut rt = pane();
    assert!(has(&mut rt, "button", "Comments: 3"));
    click(&mut rt, "badge");
    assert_eq!(rt.state.pressed, 1);
}

/// Selects the first `count` characters of the open field.
fn mark(rt: &mut Runtime<App>, count: usize) {
    press(rt, Key::Home);
    for _ in 0..count {
        chord(rt, Key::Right, SHIFT);
    }
}

fn quote(rt: &Runtime<App>, blocks: bool) -> (std::ops::Range<usize>, bool) {
    let places = if blocks {
        rt.state.blocks.places()
    } else {
        rt.state.markdown.places()
    };
    let place = &places.first().unwrap().1;
    (place.range.clone(), place.is_lost())
}

#[test]
fn com030_and_com032_words_in_markdown_get_a_comment_whose_mark_moves_along() {
    let mut host = app(Shows::Markdown);
    host.markdown.open("Seven boxes are blue.").unwrap();
    let mut rt = run(host);
    click(&mut rt, "m/source");
    mark(&mut rt, 5);
    click(&mut rt, "m/tools/comment");
    let place = rt.state.wanted.pop().unwrap();
    assert_eq!((&*place.quote, place.range.clone()), ("Seven", 0..5));
    write(&mut rt, "x");
    assert_eq!(rt.state.markdown.text(), "Seven boxes are blue.");
    rt.state.markdown.add_place(Id::new("t1"), place);
    click(&mut rt, "m/source");
    press(&mut rt, Key::Home);
    write(&mut rt, "All ");
    assert_eq!(quote(&rt, false), (4..9, false));
    chord(&mut rt, Key::Command('z'), COMMAND);
    assert_eq!(quote(&rt, false), (0..5, false), "back with the text");
    mark(&mut rt, 5);
    press(&mut rt, Key::Backspace);
    assert!(quote(&rt, false).1, "the words are gone");
}

#[test]
fn com030_and_com034_words_in_a_block_get_a_comment_that_stays_with_the_block() {
    let mut host = app(Shows::Blocks);
    let text = "First one\n\nSeven boxes are blue.\n";
    host.blocks.open_markdown(text).unwrap();
    let mut rt = run(host);
    let id = rt.state.blocks.document().blocks()[1].id.0;
    let key = format!("b/text/{id}");
    click(&mut rt, &key);
    mark(&mut rt, 5);
    click(&mut rt, "b/tools/comment");
    let place = rt.state.wanted.pop().unwrap();
    assert_eq!(&*place.quote, "Seven");
    write(&mut rt, "x");
    let words = rt.state.blocks.document().to_markdown();
    assert!(words.contains("Seven boxes"), "the text let the focus go");
    rt.state.blocks.add_place(Id::new("t1"), place);
    settle(&mut rt);
    click(&mut rt, &key);
    press(&mut rt, Key::Home);
    write(&mut rt, "All ");
    assert_eq!(quote(&rt, true), (4..9, false));
    press(&mut rt, Key::Enter);
    let blocks = rt.state.blocks.document().blocks();
    assert_eq!(blocks.len(), 3);
    let last = blocks[2].id;
    let places = rt.state.blocks.places();
    assert_eq!(places[0].1.block, Some(last), "with its words");
    assert!(!places[0].1.is_lost());
    // The caret in the words opens the conversation.
    rt.state.reached.clear();
    click(&mut rt, "b/text/1");
    click(&mut rt, &format!("b/text/{}", last.0));
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.reached.last(), Some(&Id::new("t1")));
}

#[test]
fn com032_undo_in_both_editors_puts_a_place_back_on_its_own_words() {
    for blocks in [false, true] {
        let text = "Red parts and blue parts end";
        let mut host = app(if blocks {
            Shows::Blocks
        } else {
            Shows::Markdown
        });
        host.markdown.open(text).unwrap();
        host.blocks.open_markdown(text).unwrap();
        let mut rt = run(host);
        let mut place = TextPlace::new(text, 19..24).unwrap();
        if blocks {
            let id = rt.state.blocks.document().blocks()[0].id;
            place = place.within(id, None);
            rt.state.blocks.add_place(Id::new("t1"), place);
            click(&mut rt, &format!("b/text/{}", id.0));
        } else {
            rt.state.markdown.add_place(Id::new("t1"), place);
            click(&mut rt, "m/source");
        }
        let undo = |rt: &mut Runtime<App>| chord(rt, Key::Command('z'), COMMAND);
        press(&mut rt, Key::End);
        (0..6).for_each(|_| press(&mut rt, Key::Left));
        write(&mut rt, "x");
        assert_eq!(quote(&rt, blocks), (19..25, false), "a letter in the words");
        undo(&mut rt);
        assert_eq!(quote(&rt, blocks), (19..24, false));
        press(&mut rt, Key::End);
        (0..6).for_each(|_| press(&mut rt, Key::Left));
        press(&mut rt, Key::Enter);
        undo(&mut rt);
        assert_eq!(
            quote(&rt, blocks),
            (19..24, false),
            "parted, blocks: {blocks}"
        );
        press(&mut rt, Key::End);
        (0..4).for_each(|_| press(&mut rt, Key::Left));
        (0..5).for_each(|_| chord(&mut rt, Key::Left, SHIFT));
        press(&mut rt, Key::Backspace);
        assert!(quote(&rt, blocks).1, "the words are gone, blocks: {blocks}");
        write(&mut rt, "y");
        assert!(quote(&rt, blocks).1, "not on the other parts");
        undo(&mut rt);
        undo(&mut rt);
        assert_eq!(quote(&rt, blocks), (19..24, false), "blocks: {blocks}");
    }
}

#[test]
#[allow(clippy::disallowed_methods, reason = "it measures")]
fn com032_many_places_cost_little() {
    let text = (0..1_900).map(|n| format!("Paragraph {n} parts\n\n"));
    let mut state = BlockEditorState::new("b");
    state.open_markdown(&text.collect::<String>()).unwrap();
    let blocks: Vec<_> = state.document().blocks().iter().map(|b| b.id).collect();
    let mut host = app(Shows::Blocks);
    host.blocks = state;
    let mut rt = run(host);
    let words = TextPlace::new("Paragraph", 0..9).unwrap();
    for n in 0..200 {
        let place = words.clone().within(blocks[n * 9], None);
        rt.state.blocks.add_place(Id::new(format!("c{n}")), place);
    }
    click(&mut rt, &format!("b/text/{}", blocks[0].0));
    let begin = std::time::Instant::now();
    (0..10).for_each(|_| write(&mut rt, "x"));
    let each = begin.elapsed().as_millis() / 10;
    println!("{each} ms for each letter, drawn 40 times");
    assert!(each < 2_000, "{each} ms");
}

#[test]
fn com035_a_place_shows_itself_and_the_focus_stays() {
    let mut host = app(Shows::Blocks);
    let text = (0..200).map(|n| format!("Paragraph {n}\n\n"));
    host.blocks
        .open_markdown(&text.collect::<String>())
        .unwrap();
    let mut rt = run(host);
    let block = rt.state.blocks.document().blocks()[190].id;
    let place = TextPlace::new("Paragraph 190", 10..13).unwrap();
    let place = place.within(block, None);
    rt.state.blocks.add_place(Id::new("t1"), place);
    settle(&mut rt);
    let focus = focused(&mut rt);
    rt.update(|app: &mut App, tx| {
        assert!(app.blocks.show_place(&Id::new("t1"), tx));
        assert!(!app.blocks.show_place(&Id::new("t2"), tx));
    });
    settle(&mut rt);
    assert!(says(&mut rt, "Paragraph 190"), "it scrolled there");
    assert_eq!(focused(&mut rt), focus);
    rt.state.blocks.remove_place(&Id::new("t1"));
    settle(&mut rt);
    assert!(rt.state.blocks.places().is_empty());
}

#[test]
fn com004_lost_words_are_said_and_the_conversation_stays() {
    let mut rt = pane();
    let mut threads = three();
    threads[0].lost = true;
    rt.state.state.set_threads(threads).unwrap();
    settle(&mut rt);
    assert!(says(&mut rt, "is no longer in the document") && says(&mut rt, "The question"));
}

#[test]
fn com041_words_above_the_limit_are_not_sent() {
    let mut rt = pane();
    let limits = CommentLimits {
        text_bytes: 5,
        ..CommentLimits::default()
    };
    rt.state.state.set_limits(limits);
    starts(&mut rt, "Booking");
    write(&mut rt, "123456");
    assert!(says(&mut rt, "This comment is too long."));
    let count = rt.state.events.len();
    chord(&mut rt, Key::Enter, COMMAND);
    assert_eq!(rt.state.events.len(), count);
    press(&mut rt, Key::Backspace);
    chord(&mut rt, Key::Enter, COMMAND);
    assert_eq!(rt.state.events.len(), count + 1);
}

#[test]
fn com051_every_step_works_without_a_pointer() {
    let mut rt = pane();
    // Walks on until the focus is on a control with this name.
    let walk = |rt: &mut Runtime<App>, name: &str| {
        for _ in 0..30 {
            if focused(rt) == name {
                return;
            }
            press(rt, Key::Tab);
        }
        panic!("no way to {name}");
    };
    walk(&mut rt, "words of t1");
    press(&mut rt, Key::Enter);
    assert_eq!(last(&rt), CommentEvent::Opened(Id::new("t1")));
    walk(&mut rt, "Edit");
    walk(&mut rt, "Delete");
    walk(&mut rt, "Reply");
    write(&mut rt, "Yes");
    chord(&mut rt, Key::Enter, COMMAND);
    assert!(matches!(last(&rt), CommentEvent::Reply { .. }));
}

#[test]
fn com040_limits_hold_and_nothing_changes_above_them() {
    let mut state = CommentsState::new("c");
    state.set_limits(CommentLimits {
        threads: 2,
        comments: 2,
        text_bytes: 20,
    });
    let one = |text: &str| thread("t", vec![comment("c", "A", text, false)]);
    state.set_threads(vec![one("fine")]).unwrap();
    let refused = |state: &mut CommentsState, threads| state.set_threads(threads).unwrap_err();
    let limit = |limit| ModelError::LimitExceeded { limit };
    assert_eq!(refused(&mut state, vec![one("a"); 3]), limit("threads"));
    let many = vec![comment("c", "A", "x", false); 3];
    assert_eq!(
        refused(&mut state, vec![thread("t", many)]),
        limit("comments")
    );
    let long = vec![one(&"x".repeat(21))];
    assert_eq!(refused(&mut state, long), limit("text_bytes"));
    assert_eq!(state.threads().count(), 1);
}

#[test]
fn com060_debug_output_has_no_words() {
    let mut state = CommentsState::new("c");
    state.set_threads(three()).unwrap();
    let event = CommentEvent::Add {
        request: RequestId(1),
        text: "secret".into(),
    };
    let out = format!("{state:?} {:?} {event:?}", three());
    for word in ["question", "Ada", "words of", "secret"] {
        assert!(!out.contains(word), "{word}: {out}");
    }
}

#[test]
#[allow(clippy::disallowed_methods, reason = "it measures")]
fn com041_hostile_words_do_not_stop_the_window() {
    let hostile = [
        "x".repeat(10_000),
        "\u{202e}".repeat(3_000),
        "a\u{301}".repeat(3_000),
        "\u{1f468}\u{200d}".repeat(1_400),
        "\n".repeat(10_000),
        "ب".repeat(5_000),
    ];
    let start = std::time::Instant::now();
    for text in hostile {
        let mut host = app(Shows::Pane);
        let all = (0..50).map(|n| CommentThread {
            about: text.clone(),
            ..thread(
                &format!("t{n}"),
                vec![Comment {
                    author: text.clone(),
                    when: text.clone(),
                    ..comment("c", "", &text, true)
                }],
            )
        });
        host.state.set_threads(all.collect()).unwrap();
        run(host);
    }
    assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
}

/// The places of a text that are filled in.
fn gaps(text: &str) -> Vec<&str> {
    let parts = text.split('{').skip(1);
    let mut found: Vec<_> = parts.filter_map(|p| Some(p.split_once('}')?.0)).collect();
    found.sort_unstable();
    found
}

#[test]
fn the_texts_exist_in_german_and_reach_the_column() {
    let both = [
        (
            format!("{:#?}", EditorMessages::default()),
            format!("{:#?}", EditorMessages::german()),
        ),
        (
            format!("{:#?}", CommentMessages::default()),
            format!("{:#?}", CommentMessages::german()),
        ),
    ];
    for (english, german) in &both {
        // The first line is the name of the type.
        for (one, other) in english.lines().zip(german.lines()).skip(1) {
            assert_eq!(gaps(one), gaps(other), "{one} {other}");
        }
    }
    let mut host = app(Shows::Pane);
    host.state.set_threads(three()).unwrap();
    host.kit = german(host.kit);
    let mut rt = run(host);
    assert!(says(&mut rt, "Kommentare") && has(&mut rt, "button", "Erledigt"));
}

#[test]
fn com050_on_touch_every_control_has_44_points() {
    let mut host = app(Shows::Pane);
    host.state.set_threads(three()).unwrap();
    host.kit = Kit::neutral(false).with_touch_controls(true);
    let mut rt = run(host);
    click(&mut rt, "c/thread/t1/open");
    assert!(nodes(&mut rt).len() > 10);
    let small: Vec<_> = rt
        .elements()
        .into_iter()
        // The text of a field lies in a frame that takes the press.
        .filter(|e| e.key.as_deref() != Some("input"))
        .filter(|e| ["button", "radio", "tab", "textbox"].contains(&e.role) && e.rect[3] < 43.9)
        .map(|e| (e.key, e.rect))
        .collect();
    assert!(small.is_empty(), "{small:?}");
}

/// The contrast of `ink` on `ground`, which lies over the page. `Color` is linear light; the window
/// mixes colors as they are encoded.
fn contrast(ink: Color, ground: Color, page: Color) -> f32 {
    let over = |top: Color, below: Color| {
        let encode = |v: f32| match v {
            v if v <= 0.003_130_8 => v * 12.92,
            v => 1.055 * v.powf(1.0 / 2.4) - 0.055,
        };
        let decode = |v: f32| match v {
            v if v <= 0.040_45 => v / 12.92,
            v => ((v + 0.055) / 1.055).powf(2.4),
        };
        let mix = |v: f32, under: f32| decode(encode(v) * top.a + encode(under) * (1.0 - top.a));
        Color {
            r: mix(top.r, below.r),
            g: mix(top.g, below.g),
            b: mix(top.b, below.b),
            a: 1.0,
        }
    };
    let ground = over(ground, page);
    let (a, b) = (over(ink, ground).luminance(), ground.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn com031_text_on_a_marked_place_can_be_read() {
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let tokens = kit.ext::<EditorTokens>();
        let mut found = Vec::new();
        for ground in [tokens.place, tokens.place_active] {
            for ink in [kit.c.text_base, tokens.source_code] {
                found.push(contrast(ink, ground, kit.c.bg_base));
            }
        }
        assert!(found.iter().all(|c| *c >= 4.5), "dark {dark}: {found:?}");
    }
}

#[test]
fn txc004_the_words_of_a_comment_can_be_copied() {
    let mut rt = pane();
    let all = rt.elements();
    let said = all.iter().find(|e| {
        let key = e.parent.and_then(|at| all[at].key.as_deref());
        e.text.is_some() && key.is_some_and(|key| key.ends_with("/words"))
    });
    let said = said.unwrap();
    let ([x, y, _, h], words) = (said.rect, said.text.clone().unwrap());
    for _ in 0..3 {
        rt.pointer_down(x + 5.0, y + h / 2.0);
        rt.pointer_up(x + 5.0, y + h / 2.0);
    }
    settle(&mut rt);
    let selected: Vec<_> = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.selected)
        .collect();
    assert_eq!(selected, [words]);
}
