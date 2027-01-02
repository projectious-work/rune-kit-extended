//! `advanced-inputs@v1`, the number, the tags and what all five inputs share (`ADV-001` to
//! `ADV-003`, `ADV-010` to `ADV-015`, `ADV-020` to `ADV-023`).

use rune_kit_extended::model::form::{
    FileRules, Number, NumberError, NumberRules, TagRefusal, TagRules, TransferEvent, TransferItem,
    TransferState, TreeEvent, TreeNode, TreeOutput, TreeState,
};
use rune_kit_extended::rune::{Cx, El, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::{Locale, Messages};
use rune_kit_extended::view::patterns::{
    FileDrop, FileDropEvent, FileDropState, NumberDraft, NumberEvent, NumberInput, TagDraft,
    TagEvent, TagInput, TransferEdits, TransferList, TreeEdits, TreePicker, number_format,
};

use crate::common::{
    button_like, click_node, drawn, focus_in, focus_node, has_state, light, like, only_replaced,
    page, paste, presses, replaced, says, says_like, tab_into, window, words,
};
use crate::support::{nodes, press, type_text};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    Number,
    Tags,
    Transfer,
    Tree,
    Files,
}

pub const ALL: [Which; 5] = [
    Which::Number,
    Which::Tags,
    Which::Transfer,
    Which::Tree,
    Which::Files,
];

pub struct App {
    pub which: Which,
    pub kit: Kit,
    pub handler: bool,
    pub disabled: bool,
    pub required: bool,
    pub hint: Option<String>,
    pub error: Option<String>,
    /// Whether the host applies what the view reports.
    pub applies: bool,
    pub number: NumberDraft,
    pub number_rules: NumberRules,
    pub numbers: Vec<NumberEvent>,
    pub tags: Vec<String>,
    pub draft: TagDraft,
    pub tag_rules: TagRules,
    pub suggestions: Vec<String>,
    pub tag_events: Vec<TagEvent>,
    pub transfer: TransferState,
    pub transfer_edits: TransferEdits,
    pub transfers: Vec<TransferEvent>,
    pub tree: TreeState,
    pub tree_edits: TreeEdits,
    pub tree_events: Vec<TreeEvent>,
    pub tree_out: Vec<TreeOutput>,
    pub files: FileDropState,
    pub file_rules: FileRules,
    pub held: usize,
    pub file_events: Vec<FileDropEvent>,
}

impl App {
    pub fn new(which: Which) -> Self {
        let items = ["Anna", "Bernd", "Carla", "Dana"];
        let items = items.map(|name| TransferItem::new(name.to_lowercase(), name));
        let mut tree = TreeState::new(false);
        let roots = vec![
            TreeNode::branch("docs", "Documents"),
            TreeNode::branch("pics", "Pictures"),
            TreeNode::leaf("note", "Note"),
        ];
        tree.set_roots(roots).expect("roots");
        Self {
            which,
            kit: light(),
            handler: true,
            disabled: false,
            required: false,
            hint: None,
            error: None,
            applies: true,
            number: NumberDraft::new(""),
            number_rules: NumberRules::default(),
            numbers: Vec::new(),
            tags: Vec::new(),
            draft: TagDraft::default(),
            tag_rules: TagRules::default(),
            suggestions: Vec::new(),
            tag_events: Vec::new(),
            transfer: TransferState::new(items.to_vec()).expect("a list"),
            transfer_edits: TransferEdits::default(),
            transfers: Vec::new(),
            tree,
            tree_edits: TreeEdits::default(),
            tree_events: Vec::new(),
            tree_out: Vec::new(),
            files: FileDropState::default(),
            file_rules: FileRules::default(),
            held: 0,
            file_events: Vec::new(),
        }
    }

    /// The number of events of the input that is shown.
    pub fn events(&self) -> usize {
        self.numbers.len()
            + self.tag_events.len()
            + self.transfers.len()
            + self.tree_events.len()
            + self.file_events.len()
    }
}

fn on_tag(app: &mut App, event: TagEvent) {
    if app.applies {
        match &event {
            TagEvent::Added { tags, .. } => app.tags.extend(tags.iter().cloned()),
            TagEvent::Removed { index, .. } => drop(app.tags.remove(*index)),
            _ => {}
        }
    }
    app.tag_events.push(event);
}

/// The builders that all five have.
macro_rules! shared {
    ($app:expr, $input:expr) => {{
        let mut input = $input.disabled($app.disabled).error($app.error.clone());
        if $app.required {
            input = input.required();
        }
        if let Some(hint) = &$app.hint {
            input = input.hint(hint.clone());
        }
        input
    }};
}

fn number_view(app: &App) -> El {
    let rules = app.number_rules;
    let mut input = shared!(app, NumberInput::new("in", "Thing", &app.number, rules));
    if app.handler {
        input = input.on_event(
            |app: &mut App| &mut app.number,
            |app: &mut App, event, _| app.numbers.push(event),
        );
    }
    input.build(&app.kit)
}

fn tag_view(app: &App) -> El {
    let input = TagInput::new("in", "Thing", &app.tags, &app.draft)
        .rules(app.tag_rules)
        .suggestions(&app.suggestions);
    let mut input = shared!(app, input);
    if app.handler {
        input = input.on_event(
            |app: &mut App| &mut app.draft,
            |app: &mut App, event, _| on_tag(app, event),
        );
    }
    input.build(&app.kit)
}

fn transfer_view(app: &App) -> El {
    let input = TransferList::new(
        "in",
        "Thing",
        |app: &App| &app.transfer,
        |app: &App| &app.transfer_edits,
        |app: &mut App| &mut app.transfer_edits,
    );
    let mut input = shared!(app, input);
    if app.handler {
        input = input.on_event(|app: &mut App, event, _| {
            if app.applies {
                app.transfer.apply(&event);
            }
            app.transfers.push(event);
        });
    }
    input.build(app, &app.kit)
}

fn tree_view(app: &App) -> El {
    let input = TreePicker::new(
        "in",
        "Thing",
        |app: &App| &app.tree,
        |app: &App| &app.tree_edits,
        |app: &mut App| &mut app.tree_edits,
    );
    let mut input = shared!(app, input);
    if app.handler {
        input = input.on_event(|app: &mut App, event, _| {
            if app.applies {
                let out = app.tree.apply(&event);
                app.tree_out.extend(out);
            }
            app.tree_events.push(event);
        });
    }
    input.build(app, &app.kit)
}

fn file_view(app: &App) -> El {
    let input = FileDrop::new("in", "Thing", &app.files, &app.file_rules).held(app.held);
    let mut input = shared!(app, input);
    if app.handler {
        input = input.on_event(
            |app: &mut App| &mut app.files,
            |app: &mut App, event, _| app.file_events.push(event),
        );
    }
    input.build(&app.kit)
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let body = match app.which {
        Which::Number => number_view(app),
        Which::Tags => tag_view(app),
        Which::Transfer => transfer_view(app),
        Which::Tree => tree_view(app),
        Which::Files => file_view(app),
    };
    page(body, Vec::new())
}

pub fn show(app: App) -> Runtime<App> {
    window(app, view, (900.0, 800.0))
}

/// `ADV-001`: label, hint and error are shown, and a text marks what is required.
#[test]
fn adv001_label_hint_and_error_are_shown() {
    let mark = Messages::default().form_required_label;
    for which in ALL {
        let mut app = App::new(which);
        app.hint = Some("A hint of the host".to_owned());
        let mut rt = show(app);
        let all = drawn(&mut rt);
        assert!(all.iter().any(|t| t.contains("Thing")), "{which:?}");
        assert!(!all.iter().any(|t| like(&mark, t)), "{which:?}: {all:?}");
        assert!(says(&mut rt, "A hint of the host"), "{which:?}");
        let mut app = App::new(which);
        app.required = true;
        app.error = Some("Something of the host is wrong".to_owned());
        let mut rt = show(app);
        let all = drawn(&mut rt);
        assert!(all.iter().any(|t| like(&mark, t)), "{which:?}: {all:?}");
        let error = |t: &String| t.contains("Something of the host is wrong");
        assert!(all.iter().any(error), "{which:?}: {all:?}");
    }
}

/// `ADV-001`: disabled by the host, or without a handler, an input takes nothing.
#[test]
fn adv001_disabled_inputs_take_nothing() {
    for which in ALL {
        for handler in [false, true] {
            let mut app = App::new(which);
            app.handler = handler;
            app.disabled = handler;
            app.tags = vec!["one".to_owned()];
            let mut rt = show(app);
            let all = nodes(&mut rt);
            let off = all.iter().any(|n| has_state(n, "disabled"));
            assert!(off, "{which:?} {handler}: {all:#?}");
            for node in &all {
                if ["button", "text-input", "check-box"].contains(&node["role"].as_str().unwrap()) {
                    assert!(has_state(node, "disabled"), "{which:?}: {node}");
                    click_node(&mut rt, node);
                }
            }
            press(&mut rt, Key::Tab);
            assert!(!focus_in(&rt, "in"), "{which:?}: no way in by keyboard");
            type_text(&mut rt, "7");
            press(&mut rt, Key::Enter);
            assert_eq!(rt.state.events(), 0, "{which:?}");
            assert_eq!(rt.state.number.text(), "");
            assert_eq!(rt.state.draft.text(), "");
            assert!(!rt.state.files.is_over());
        }
    }
}

/// `ADV-003`: the texts come from `Messages`.
#[test]
fn adv003_texts_come_from_the_messages() {
    let mut texts = Messages::default();
    let before = replaced!(
        texts,
        form_required_label,
        number_above,
        number_below,
        number_invalid,
        number_places,
        number_too_long,
        number_whole,
        tag_added,
        tag_duplicate,
        tag_remove,
        tag_removed,
        tag_suggestions,
        tag_text_too_long,
        tag_too_long,
        tag_too_many,
        transfer_add,
        transfer_add_all,
        transfer_chosen,
        transfer_heading,
        transfer_moved,
        transfer_remove,
        transfer_remove_all,
        transfer_search,
        transfer_source,
        tree_failed,
        tree_loading,
        tree_search,
        tree_selected,
        file_browse,
        file_drop,
        file_drop_over,
        file_ending,
        file_endings,
        file_size_unknown,
        file_too_large,
        file_too_many
    );
    for which in ALL {
        let mut app = App::new(which);
        app.kit = light().with_ext(texts.clone());
        app.required = true;
        app.number = NumberDraft::new("x");
        app.tags = vec!["qq".to_owned()];
        app.file_rules.extensions = vec!["pdf".to_owned()];
        let mut rt = show(app);
        tab_into(&mut rt, "in");
        match which {
            Which::Tags => type_text(&mut rt, "qq"),
            Which::Number | Which::Files => {}
            Which::Transfer | Which::Tree => type_text(&mut rt, "a"),
        }
        if which != Which::Files {
            press(&mut rt, Key::Enter);
        }
        only_replaced(&mut rt, &before);
    }
}

fn german(text: &str) -> App {
    let mut app = App::new(Which::Number);
    app.kit = light().with_ext(Locale::default().decimal(',').group(Some('.')));
    app.number = NumberDraft::new(text);
    app
}

fn number(text: &str) -> Number {
    Number::parse(text).expect("a number")
}

/// The values of the commits.
fn commits(app: &App) -> Vec<Result<Option<Number>, NumberError>> {
    let all = app.numbers.iter().filter_map(|event| match event {
        NumberEvent::Committed(reading) => Some(reading.value),
        _ => None,
    });
    all.collect()
}

/// `ADV-010`: the format of a kit is the one of its `Locale`.
#[test]
fn adv010_the_format_follows_the_locale() {
    let german = number_format(&light().with_ext(Locale::german()));
    assert_eq!((german.decimal, german.group), (',', Some('.')));
    let neutral = number_format(&light());
    assert_eq!((neutral.decimal, neutral.group), ('.', Some(',')));
}

/// `ADV-002`, `ADV-010`, `ADV-014`, journey 1: typed in German, one event for each change.
#[test]
fn adv010_journey1_a_german_price() {
    let mut rt = show(german(""));
    tab_into(&mut rt, "in");
    type_text(&mut rt, "1.234,5");
    assert_eq!(rt.state.number.text(), "1.234,5");
    // Seven characters, seven changes.
    assert_eq!(rt.state.numbers.len(), 7);
    let NumberEvent::Changed(last) = &rt.state.numbers[6] else {
        panic!("a change");
    };
    assert_eq!(last.text, "1.234,5");
    assert_eq!(last.value, Ok(Some(number("1234.5"))));
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.number.text(), "1.235,5");
    assert_eq!(rt.state.numbers.len(), 8);
    press(&mut rt, Key::Enter);
    assert_eq!(commits(&rt.state), [Ok(Some(number("1235.5")))]);
    // The second half: 1.5 is no number here, and no value is reported.
    let mut rt = show(german(""));
    let invalid = Messages::default().number_invalid;
    tab_into(&mut rt, "in");
    type_text(&mut rt, "1.5");
    assert!(!says_like(&mut rt, &invalid), "not while typing");
    press(&mut rt, Key::Tab);
    assert!(says_like(&mut rt, &invalid));
    assert_eq!(rt.state.number.text(), "1.5", "the typed text is kept");
    assert_eq!(commits(&rt.state), [Err(NumberError::Invalid)]);
}

/// `ADV-014`: the keys step by one and by ten within the bounds, and leave invalid text alone.
#[test]
fn adv014_the_keys_step() {
    let mut app = german("15");
    app.number_rules.min = Some(Number::whole(3));
    app.number_rules.max = Some(Number::whole(20));
    let mut rt = show(app);
    tab_into(&mut rt, "in");
    let steps = [
        (Key::Down, "14"),
        (Key::PageDown, "4"),
        (Key::PageDown, "3"),
        (Key::PageUp, "13"),
        (Key::PageUp, "20"),
        (Key::Up, "20"),
    ];
    for (key, wanted) in steps {
        press(&mut rt, key);
        assert_eq!(rt.state.number.text(), wanted);
    }
    for (text, wanted) in [("", "3"), ("1.5", "1.5"), ("abc", "abc")] {
        let mut app = german(text);
        app.number_rules.min = Some(Number::whole(3));
        let mut rt = show(app);
        tab_into(&mut rt, "in");
        press(&mut rt, Key::Up);
        assert_eq!(rt.state.number.text(), wanted);
    }
}

/// `ADV-013`, `ADV-015`: Enter shows the error and commits; leaving commits only a changed text.
#[test]
fn adv015_commits_on_enter_and_on_leaving() {
    let mut app = german("");
    app.number_rules.max = Some(Number::whole(10));
    let mut rt = show(app);
    tab_into(&mut rt, "in");
    type_text(&mut rt, "11");
    let above = Messages::default().number_above;
    assert!(!says_like(&mut rt, &above));
    press(&mut rt, Key::Enter);
    assert!(says_like(&mut rt, &above));
    let refused = Err(NumberError::AboveMax(Number::whole(10)));
    assert_eq!(commits(&rt.state), [refused]);
    press(&mut rt, Key::Tab);
    assert_eq!(commits(&rt.state).len(), 1, "nothing changed since Enter");
    let mut rt = show(german("7"));
    tab_into(&mut rt, "in");
    press(&mut rt, Key::Tab);
    assert!(commits(&rt.state).is_empty(), "nothing was typed");
    let mut rt = show(german(""));
    tab_into(&mut rt, "in");
    type_text(&mut rt, "8");
    press(&mut rt, Key::Tab);
    assert_eq!(commits(&rt.state), [Ok(Some(Number::whole(8)))]);
}

type Addition = (Vec<String>, Vec<(String, TagRefusal)>);

/// The tags and refusals of the additions.
fn additions(app: &App) -> Vec<Addition> {
    let all = app.tag_events.iter().filter_map(|event| match event {
        TagEvent::Added { tags, refused } => Some((tags.clone(), refused.clone())),
        _ => None,
    });
    all.collect()
}

/// `ADV-002`, `ADV-020` to `ADV-022`, journey 2: typed, pasted and removed recipients.
#[test]
fn adv020_journey2_recipients() {
    let mut rt = show(App::new(Which::Tags));
    tab_into(&mut rt, "in");
    type_text(&mut rt, "anna");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.tags, ["anna"]);
    assert_eq!(rt.state.draft.text(), "");
    paste(&mut rt, "bo, cy, anna");
    assert_eq!(rt.state.tags, ["anna", "bo", "cy"]);
    let all = additions(&rt.state);
    assert_eq!(all.len(), 2, "a pasted text is one action");
    let refused = vec![("anna".to_owned(), TagRefusal::Duplicate)];
    assert_eq!(all[1].1, refused);
    assert_eq!(rt.state.draft.refused(), refused);
    assert!(says_like(&mut rt, &Messages::default().tag_duplicate));
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.tags, ["anna", "bo"]);
    let Some(TagEvent::Removed { index: 2, tag }) = rt.state.tag_events.last() else {
        panic!("{:?}", rt.state.tags);
    };
    assert_eq!(tag, "cy");
}

/// `ADV-020`, `ADV-022`: a comma adds, too; each tag has a button that removes it.
#[test]
fn adv022_each_tag_has_a_button() {
    let mut rt = show(App::new(Which::Tags));
    tab_into(&mut rt, "in");
    type_text(&mut rt, " red ,green,,");
    assert_eq!(rt.state.tags, ["red", "green"]);
    type_text(&mut rt, "b");
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.tags.len(), 2, "the field was not empty");
    let remove = button_like(&mut rt, &Messages::default().tag_remove, "red");
    click_node(&mut rt, &remove);
    assert_eq!(rt.state.tags, ["green"]);
}

/// `ADV-002`, `ADV-021`: what is refused alone reports no addition, but is named with its reason.
#[test]
fn adv021_a_refusal_is_named() {
    let texts = Messages::default();
    let cases = [
        ("one", TagRefusal::Duplicate, &texts.tag_duplicate),
        ("longer", TagRefusal::TooLong(5), &texts.tag_too_long),
        ("two", TagRefusal::TooMany(1), &texts.tag_too_many),
    ];
    for (typed, reason, text) in cases {
        let mut app = App::new(Which::Tags);
        app.tags = vec!["one".to_owned()];
        app.tag_rules.max_chars = Some(5);
        if typed == "two" {
            app.tag_rules.max_tags = Some(1);
        }
        let mut rt = show(app);
        tab_into(&mut rt, "in");
        type_text(&mut rt, typed);
        press(&mut rt, Key::Enter);
        assert!(additions(&rt.state).is_empty(), "{typed}");
        assert_eq!(rt.state.tags, ["one"]);
        assert_eq!(rt.state.draft.refused(), [(typed.to_owned(), reason)]);
        assert!(says_like(&mut rt, text), "{typed}");
    }
}

/// `ADV-021`: a pasted text of more than 10,000 characters is refused as a whole.
#[test]
fn adv021_a_too_long_paste_is_refused() {
    let mut rt = show(App::new(Which::Tags));
    tab_into(&mut rt, "in");
    // 3,334 times three characters are 10,002.
    paste(&mut rt, &"ab,".repeat(3_334));
    assert!(rt.state.tags.is_empty());
    assert!(additions(&rt.state).is_empty());
    assert_eq!(rt.state.draft.refused()[0].1, TagRefusal::TextTooLong);
    assert!(says_like(&mut rt, &Messages::default().tag_text_too_long));
}

fn suggested(rt: &mut Runtime<App>) -> Vec<String> {
    let all = nodes(rt);
    let options = all.iter().filter(|n| n["role"] == "list-box-option");
    options.map(|n| words(&n["name"])).collect()
}

fn with_suggestions() -> Runtime<App> {
    let mut app = App::new(Which::Tags);
    app.tags = vec!["tea0".to_owned()];
    app.suggestions = (0..12).map(|at| format!("tea{at}")).collect();
    let mut rt = show(app);
    tab_into(&mut rt, "in");
    type_text(&mut rt, "tea");
    rt
}

/// `ADV-023`: at most 8 suggestions that are no tags yet; the keys choose, add and hide them.
#[test]
fn adv023_suggestions_are_listed() {
    let mut rt = with_suggestions();
    let all = suggested(&mut rt);
    assert_eq!(all.len(), 8, "{all:?}");
    assert!(all[0].contains("tea1"), "tea0 is a tag: {all:?}");
    assert!(all[7].contains("tea8"), "{all:?}");
    presses(&mut rt, &Key::Down, 2);
    press(&mut rt, Key::Enter);
    let added = rt.state.tags[1..].to_vec();
    assert_eq!(added.len(), 1, "{added:?}");
    assert!(rt.state.suggestions[1..9].contains(&added[0]), "{added:?}");
    let mut rt = with_suggestions();
    press(&mut rt, Key::Escape);
    assert!(suggested(&mut rt).is_empty());
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.tags[1..], ["tea"], "the typed text");
}

/// `ADV-023`: a press adds a suggestion.
#[test]
fn adv023_a_press_adds_a_suggestion() {
    let mut rt = with_suggestions();
    let all = nodes(&mut rt);
    let third = all.iter().filter(|n| n["role"] == "list-box-option").nth(2);
    click_node(&mut rt, &third.expect("a suggestion").clone());
    assert_eq!(rt.state.tags[1..], ["tea3"]);
    assert_eq!(additions(&rt.state).len(), 1);
}

/// `ADV-022`, `ADV-003`: the buttons of the tags are reached by keyboard.
#[test]
fn adv003_a_tag_is_removed_by_keyboard() {
    let mut app = App::new(Which::Tags);
    app.tags = vec!["red".to_owned(), "green".to_owned()];
    let mut rt = show(app);
    let remove = Messages::default().tag_remove;
    for _ in 0..8 {
        press(&mut rt, Key::Tab);
        let node = focus_node(&mut rt);
        let name = words(&node["name"]);
        if node["role"] == "button" && like(&remove, &name) && name.contains("red") {
            press(&mut rt, Key::Enter);
            assert_eq!(rt.state.tags, ["green"]);
            return;
        }
    }
    // Backspace is the other way by keyboard, and it takes the last tag only (`ADV-022`).
    panic!("the button of a tag is not reached by Tab");
}
