//! `co-editing@v2`, both text editors in two windows with real keys: CEJ1, CEJ2, `COE-027`, `COE-028`, `COE-030`,
//! `COE-032` to `COE-035`.

use rune_kit_extended::model::base::{Id, People, Person, Presence, Received, Sent, Shared, Spot};
use rune_kit_extended::model::editor::{
    BlockChange, BlockLimits, JointBlocks, JointText, TextDelta,
};
use rune_kit_extended::rune::{Color, Cx, El, Key, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::editor::{
    BlockEditorEvent, EditorLayout, MarkdownEditor, MarkdownEditorEvent, MarkdownEditorState,
};
use rune_kit_extended::view::tokens::PeopleTokens;

use crate::block_host::{self, caret, id, limits, rows, text_key};
use crate::common::{
    WIDE, built, command, drawn_in, in_view, light, magenta, page, picture, rest, root, shows_in,
    window,
};
use crate::support;
use crate::together::{Net, Window};

struct Host {
    ed: MarkdownEditorState,
    moved: usize,
    kit: Kit,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let editor = MarkdownEditor::new(|s: &Host| &s.ed, |s: &mut Host| &mut s.ed)
        .on_event(|s: &mut Host, event, _| {
            if matches!(event, MarkdownEditorEvent::Moved) {
                s.moved += 1;
            }
        })
        .build(s, &s.kit, &mut layer);
    root(page(vec![rest(editor)]), layer)
}

/// The people of both windows; `me` is one of them.
fn people(me: &str) -> Presence {
    let all = [("ada", "Ada Lovelace"), ("ben", "Ben Franklin")];
    let all = all.map(|(id, name)| Person::new(Id::new(id), name));
    Presence::new(People::new(Id::new(me), all.to_vec()).expect("two people are allowed"))
}

impl Window for Runtime<Host> {
    type Change = TextDelta;

    fn out(&mut self) -> Option<Sent<TextDelta>> {
        self.state.ed.outgoing()
    }

    fn take(&mut self, message: Sent<TextDelta>) -> Received<TextDelta> {
        let got = self.state.ed.receive(message);
        support::settle(self);
        got.expect("the text is shared")
    }

    fn undo(&mut self) {
        command(self, 'z');
    }

    fn redo(&mut self) {
        self.state.ed.redo();
    }
}

impl Window for Runtime<block_host::Host> {
    type Change = BlockChange;

    fn out(&mut self) -> Option<Sent<BlockChange>> {
        self.state.ed.outgoing()
    }

    fn take(&mut self, message: Sent<BlockChange>) -> Received<BlockChange> {
        let got = self.state.ed.receive(message);
        support::settle(self);
        got.expect("the document is shared")
    }

    fn undo(&mut self) {
        command(self, 'z');
    }

    fn redo(&mut self) {
        self.state.ed.redo();
    }
}

/// The windows of Ada and Ben with the same Markdown text, the focus of each in the source.
fn texts(text: &str, most: usize) -> Net<Runtime<Host>> {
    let first = Shared::new(Id::new("ada"), JointText::new(text, most));
    let second = Shared::join(Id::new("ben"), first.snapshot());
    let open = |shared: Shared<JointText>| {
        let mut ed = MarkdownEditorState::new("ed");
        *ed.presence_mut() = people(shared.site().as_str());
        ed.set_layout(EditorLayout::Write);
        ed.share(shared).expect("the text is within the limits");
        let kit = light();
        let mut rt = window(Host { ed, moved: 0, kit }, view);
        support::click(&mut rt, "ed/source");
        rt
    };
    Net::new(vec![open(first), open(second)])
}

fn documents(markdown: &str, limits: BlockLimits) -> Net<Runtime<block_host::Host>> {
    let host = block_host::host(markdown);
    let document = host.ed.document().clone();
    let first = Shared::new(Id::new("ada"), JointBlocks::new(document, limits));
    let second = Shared::join(Id::new("ben"), first.snapshot());
    let open = |shared: Shared<JointBlocks>| {
        let mut s = block_host::host("x");
        *s.ed.presence_mut() = people(shared.site().as_str());
        s.ed.set_limits(limits);
        s.ed.share(shared)
            .expect("the document is within the limits");
        window(s, block_host::view)
    };
    Net::new(vec![open(first), open(second)])
}

fn select(rt: &mut Runtime<Host>, range: std::ops::Range<usize>) {
    assert!(rt.state.ed.select(range));
    support::settle(rt);
}

/// CEJ1, `COE-020`, `COE-021`, `COE-027`, `COE-011`: two people write in one sentence; both words stay, both go on where they
/// were, and a step back takes only the own words.
#[test]
fn coe027_two_people_write_in_one_sentence() {
    let mut net = texts("say hello now", 1_000);
    select(&mut net.windows[0], 4..4);
    select(&mut net.windows[1], 9..9);
    support::type_text(&mut net.windows[0], "AA");
    support::type_text(&mut net.windows[1], "BB");
    net.finish(&[0, 1]);
    for window in &net.windows {
        assert_eq!(window.state.ed.text(), "say AAhelloBB now");
    }
    support::type_text(&mut net.windows[0], "aa");
    support::type_text(&mut net.windows[1], "bb");
    net.finish(&[1, 0]);
    assert_eq!(net.windows[0].state.ed.text(), "say AAaahelloBBbb now");
    while net.windows[0].state.ed.text().contains('a')
        && net.windows[0].state.ed.text().contains('A')
    {
        let before = net.windows[0].state.ed.text().to_owned();
        net.windows[0].undo();
        assert_ne!(net.windows[0].state.ed.text(), before);
    }
    net.finish(&[0, 1]);
    assert_eq!(net.windows[1].state.ed.text(), "say helloBBbb now");
}

/// `COE-030`, `COE-032`, CEJ1.2: the caret, the chosen words and the name of someone else show; the name stands below the
/// text, and it goes when they leave or are hidden.
#[test]
fn coe032_the_markdown_editor_shows_the_others() {
    let mut net = texts("say hello now", 1_000);
    select(&mut net.windows[1], 4..9);
    let spot = net.windows[1].state.ed.spot();
    assert!(spot.selection() == Some(4..9));
    let ada = &mut net.windows[0];
    assert!(!built(ada, "ed/person/ben") && !built(ada, "ed/name/ben"));
    let ben = Id::new("ben");
    assert!(
        ada.state
            .ed
            .presence_mut()
            .set(&ben, Some(spot.clone()))
            .unwrap()
    );
    support::settle(ada);
    assert!(in_view(ada, "ed/people") && in_view(ada, "ed/person/ben"));
    assert!(shows_in(ada, "ed/people", "Ben Franklin"));
    let below = support::rect(ada, "ed/people")[1];
    let source = support::rect(ada, "ed/source-scroll");
    assert!(below >= source[1] + source[3] - 1.0);
    let said = support::nodes(ada).iter().any(|node| {
        node["name"]
            .as_str()
            .is_some_and(|name| name.contains("Ben Franklin"))
    });
    assert!(said);
    ada.state.ed.presence_mut().set_hidden(true);
    support::settle(ada);
    assert!(!built(ada, "ed/person/ben") && !built(ada, "ed/name/ben"));
    ada.state.ed.presence_mut().set_hidden(false);
    ada.state.ed.presence_mut().set(&ben, None).unwrap();
    support::settle(ada);
    assert!(!built(ada, "ed/person/ben") && !built(ada, "ed/name/ben"));
}

/// `COE-032`, `COE-033`, `COE-050`: the chosen words of someone else are marked in their color of `PeopleTokens`.
#[test]
fn coe032_chosen_words_have_the_color_of_the_person() {
    let pink = Color::srgb(0x00FF_00FF);
    let shown = |spot: Option<Spot>| {
        let mut net = texts("say hello now", 1_000);
        let ada = &mut net.windows[0];
        let mut tokens = ada.state.kit.ext::<PeopleTokens>().into_owned();
        tokens.people = [pink; 8];
        tokens.selection = 1.0;
        ada.state.kit = ada.state.kit.clone().with_ext(tokens);
        ada.state
            .ed
            .presence_mut()
            .set(&Id::new("ben"), spot)
            .unwrap();
        support::settle(ada);
        magenta(&picture(ada, WIDE))
    };
    let spot = texts("say hello now", 1_000).windows[0].state.ed.spot();
    let caret = shown(Some(spot.clone().in_text(4, 4)));
    let words = shown(Some(spot.in_text(0, 13)));
    assert_eq!(shown(None), 0);
    assert!(caret > 10 && words > caret + 200, "{caret} and {words}");
}

/// `COE-032`, `COE-051`: a press on a name scrolls to the place, also with the keyboard.
#[test]
fn coe032_a_press_on_a_name_scrolls_there() {
    let text = (0..300).fold(String::new(), |all, n| all + &format!("Paragraph {n}.\n\n"));
    for by_key in [false, true] {
        let mut net = texts(&text, 100_000);
        let ada = &mut net.windows[0];
        select(ada, 0..0);
        let end = text.len() - 5;
        let spot = ada.state.ed.spot().in_text(end, end);
        ada.state
            .ed
            .presence_mut()
            .set(&Id::new("ben"), Some(spot))
            .unwrap();
        support::settle(ada);
        assert!(!in_view(ada, "ed/name/ben"));
        if by_key {
            for _ in 0..60 {
                if support::focused(ada) == "ed/person/ben" {
                    break;
                }
                support::press(ada, Key::Tab);
            }
            assert_eq!(support::focused(ada), "ed/person/ben");
            support::press(ada, Key::Enter);
        } else {
            support::click(ada, "ed/person/ben");
        }
        assert!(in_view(ada, "ed/name/ben"));
        assert_eq!(ada.state.ed.text(), text);
    }
}

/// `COE-035`: while a text is shared, both editors report that the caret moved.
#[test]
fn coe035_both_editors_report_a_moved_caret() {
    let mut net = texts("say hello now", 1_000);
    let ada = &mut net.windows[0];
    let before = ada.state.ed.spot();
    ada.state.moved = 0;
    support::press(ada, Key::Home);
    support::press(ada, Key::Right);
    support::press(ada, Key::Right);
    assert!(ada.state.moved >= 2);
    assert!(ada.state.ed.spot() != before);
    let mut net = documents("one\n\ntwo", BlockLimits::default());
    let ada = &mut net.windows[0];
    caret(ada, 0, 0);
    ada.state.heard.clear();
    support::press(ada, Key::Right);
    support::press(ada, Key::Down);
    let moved = ada.state.heard.iter();
    assert!(
        moved
            .filter(|e| matches!(e, BlockEditorEvent::Moved))
            .count()
            >= 2
    );
    let spot = ada.state.ed.spot().expect("the caret is in a block");
    assert!(spot.text.is_some());
}

/// CEJ2.1 and CEJ2.2, `COE-025`, `COE-027`: one parts a paragraph while the other writes in its second half; the words and the
/// caret go along, and nothing is lost when the parts are joined again.
#[test]
fn coe025_a_caret_goes_along_when_a_block_is_parted() {
    let mut net = documents("say hello now", BlockLimits::default());
    caret(&mut net.windows[0], 0, 4);
    caret(&mut net.windows[1], 0, 13);
    support::press(&mut net.windows[0], Key::Enter);
    support::type_text(&mut net.windows[1], "!");
    net.finish(&[0, 1]);
    for window in &net.windows {
        assert_eq!(rows(window), ["p say ", "p hello now!"]);
    }
    support::type_text(&mut net.windows[1], "?");
    net.finish(&[0, 1]);
    assert_eq!(rows(&net.windows[0]), ["p say ", "p hello now!?"]);
    support::press(&mut net.windows[0], Key::Backspace);
    support::type_text(&mut net.windows[1], "X");
    net.finish(&[0, 1]);
    support::type_text(&mut net.windows[1], "Y");
    net.finish(&[0, 1]);
    for window in &net.windows {
        assert_eq!(rows(window), ["p say hello now!?XY"]);
    }
    net.windows[0].undo();
    net.finish(&[0, 1]);
    assert_eq!(rows(&net.windows[1]), ["p say ", "p hello now!?XY"]);
}

/// `COE-030`, `COE-033`, `COE-050`: a sign stands beside each block where someone is and covers no word; a voice says who it
/// is, and the name stands below.
#[test]
fn coe033_a_sign_stands_beside_the_block() {
    let mut net = documents(
        "first block\n\nsecond block\n\nthird block",
        BlockLimits::default(),
    );
    caret(&mut net.windows[1], 1, 3);
    let spot = net.windows[1].state.ed.spot();
    let ada = &mut net.windows[0];
    let before = support::rect(ada, &text_key(ada, 1));
    ada.state
        .ed
        .presence_mut()
        .set(&Id::new("ben"), spot)
        .unwrap();
    support::settle(ada);
    assert!(shows_in(ada, "ed/people", "Ben Franklin"));
    let text = support::rect(ada, &text_key(ada, 1));
    assert_eq!(text, before, "no line moves");
    let people = support::rect(ada, "ed/people");
    let signs: Vec<[f32; 4]> = ada
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.visible[2] > 0.5 && e.visible[3] > 0.5 && e.rect[1] < people[1])
        .filter(|e| {
            let words = e.text.as_deref().or(e.accessible_name.as_deref());
            words.is_some_and(|words| words == "BF" || words.contains("Ben Franklin"))
        })
        .filter(|e| e.rect[0] + e.rect[2] <= text[0] + 1.0 || e.rect[0] >= text[0] + text[2] - 1.0)
        .map(|e| e.rect)
        .collect();
    assert!(!signs.is_empty(), "a sign stands beside the words");
    for sign in signs {
        assert!(
            sign[1] < text[1] + text[3] && sign[1] + sign[3] > text[1],
            "it is at the second block"
        );
    }
    let said = support::nodes(ada);
    assert!(said.iter().any(|node| {
        node["name"]
            .as_str()
            .is_some_and(|name| name.contains("Ben Franklin"))
    }));
}

/// `COE-028`: when an own change goes because of a limit, both editors say so. Ten letters are allowed and eight are there.
#[test]
fn coe028_the_editors_say_that_a_change_went() {
    let mut net = texts("12345678", 10);
    select(&mut net.windows[0], 0..0);
    select(&mut net.windows[1], 8..8);
    support::type_text(&mut net.windows[0], "ab");
    support::type_text(&mut net.windows[1], "cd");
    assert!(!built(&net.windows[1], "ed/refused"));
    net.finish(&[0, 1]);
    assert_eq!(
        net.windows[0].state.ed.text(),
        net.windows[1].state.ed.text()
    );
    assert!(net.windows[1].state.ed.text().len() <= 10);
    assert!(built(&net.windows[1], "ed/refused") && !built(&net.windows[0], "ed/refused"));
    let mut net = documents("one", limits(2, 1_000, 10));
    for window in &mut net.windows {
        caret(window, 0, 3);
        support::press(window, Key::Enter);
    }
    net.finish(&[0, 1]);
    assert_eq!(rows(&net.windows[1]).len(), 2);
    assert_eq!(rows(&net.windows[0]), rows(&net.windows[1]));
    assert!(built(&net.windows[1], "ed/refused") && !built(&net.windows[0], "ed/refused"));
}

/// CEJ2.3, `COE-034`: both add a block at the end with keys; both stay.
#[test]
fn coe034_both_add_a_block_at_the_end() {
    let mut net = documents("one", BlockLimits::default());
    for (window, word) in net.windows.iter_mut().zip(["A", "B"]) {
        caret(window, 0, 3);
        support::press(window, Key::Enter);
        support::type_text(window, word);
    }
    assert_ne!(id(&net.windows[0], 1), id(&net.windows[1], 1));
    net.finish(&[0, 1]);
    let all = rows(&net.windows[0]);
    assert_eq!(all, rows(&net.windows[1]));
    assert!(all.len() == 3 && all.contains(&"p A".to_owned()) && all.contains(&"p B".to_owned()));
}

/// `COE-061`: a name is plain text of a bounded length; a sign that turns the direction shows by its code, and signs that
/// join the parts of an emoji stay.
#[test]
fn coe061_names_are_drawn_plainly() {
    let shown = |name: &str| {
        let mut net = texts("words", 1_000);
        let ada = &mut net.windows[0];
        let all = vec![
            Person::new(Id::new("ada"), "Ada"),
            Person::new(Id::new("ben"), name),
        ];
        let people = People::new(Id::new("ada"), all).unwrap();
        let spot = ada.state.ed.spot();
        ada.state.ed.presence_mut().set_people(people);
        ada.state
            .ed
            .presence_mut()
            .set(&Id::new("ben"), Some(spot))
            .unwrap();
        support::settle(ada);
        drawn_in(ada, "ed/people").concat()
    };
    let turned = shown("Ben\u{202e}neB");
    assert!(
        !turned.contains('\u{202e}') && turned.to_lowercase().contains("202e"),
        "{turned}"
    );
    assert!(shown("👩\u{200d}🔬 Bo").contains("👩\u{200d}🔬"));
    assert!(shown(&"long ".repeat(10_000)).len() < 2_000);
}

/// A press with Shift in a window leaves the others as they are; `Mods` has no effect on messages.
#[test]
fn coe010_a_selection_is_no_change() {
    let mut net = texts("say hello now", 1_000);
    support::press(&mut net.windows[0], Key::Home);
    support::press_with(&mut net.windows[0], Key::Right, Mods::SHIFT);
    assert!(net.windows[0].out().is_none());
}
