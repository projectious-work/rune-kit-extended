//! Tests of `german-texts@v1`: every text of the library exists in German, says the same, and
//! reaches the components.
#![cfg(all(
    feature = "stories",
    feature = "special-inputs",
    feature = "planning",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used, reason = "a failed test step stops the test")]

use std::collections::{BTreeMap, BTreeSet};

use rune::{Cx, El, Env, Label, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::{
    DateStyle, InputMessages, Locale, Messages, WorkbenchMessages, german, german_label,
};
use rune_kit_extended::view::stories::{Story, stories};
use serde_json::Value;

/// The fields and texts of a type of texts, read from its debug output, which names each field.
fn fields(debug: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in debug.lines() {
        if let Some((name, text)) = line.trim().trim_end_matches(',').split_once(": \"") {
            let text = text.strip_suffix('"').unwrap().replace("\\\"", "\"");
            out.insert(name.to_owned(), text.replace("\\u{a0}", "\u{a0}"));
        }
    }
    out
}

/// The English and the German texts of every type.
fn tables() -> [(BTreeMap<String, String>, BTreeMap<String, String>); 3] {
    let of = |english: String, german: String| (fields(&english), fields(&german));
    [
        of(
            format!("{:#?}", Messages::default()),
            format!("{:#?}", Messages::german()),
        ),
        of(
            format!("{:#?}", InputMessages::default()),
            format!("{:#?}", InputMessages::german()),
        ),
        of(
            format!("{:#?}", WorkbenchMessages::default()),
            format!("{:#?}", WorkbenchMessages::german()),
        ),
    ]
}

/// The places of a text that are filled in, in alphabetical order.
fn places(text: &str) -> Vec<&str> {
    let mut found: Vec<_> = text
        .split('{')
        .skip(1)
        .filter_map(|rest| Some(rest.split_once('}')?.0))
        .collect();
    found.sort_unstable();
    found
}

/// `GER-001`, `GER-002`: each text has a German one, and that has the same places to fill in.
#[test]
fn ger001_and_ger002_each_text_has_a_german_one_with_the_same_places() {
    let tables = tables();
    assert!(tables[0].0.len() > 600 && tables[1].0.len() > 40);
    for (english, german) in tables {
        assert_eq!(
            english.keys().collect::<Vec<_>>(),
            german.keys().collect::<Vec<_>>()
        );
        for (name, text) in &english {
            let other = &german[name];
            assert!(!other.trim().is_empty(), "{name}");
            assert_eq!(places(text), places(other), "{name}");
            // A text that is split at its spaces keeps its number of words.
            if ["months", "weekdays", "signs"]
                .iter()
                .any(|w| name.contains(w))
            {
                let words = |t: &str| t.split_whitespace().count();
                assert_eq!(words(text), words(other), "{name}");
            }
        }
    }
}

/// `GER-003`: a text that is the same in both languages has only places, signs and these words.
#[test]
fn ger003_no_text_was_left_in_english() {
    let shared = [
        "Online", "Ideal", "Median", "Zoom", "x", "Q", "B", "kB", "MB",
    ];
    for (english, german) in tables() {
        for (name, text) in &english {
            if german[name] != *text {
                continue;
            }
            let mut bare = text.clone();
            for place in places(text) {
                bare = bare.replace(&format!("{{{place}}}"), " ");
            }
            for word in bare.split(|c: char| !c.is_alphabetic()) {
                assert!(word.is_empty() || shared.contains(&word), "{name}: {text}");
            }
        }
    }
}

fn drawn(story: Story, kit: &Kit) -> Value {
    fn view(own: &(Story, Kit), _: &mut Cx<(Story, Kit)>) -> El {
        rune_kit_extended::rune_kit::root((own.0.build)(&own.1), Vec::new())
    }
    let size = (900.0, 900.0);
    let mut rt = Runtime::new((story, kit.clone()), view, size, Env::new(false, 1.0));
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
    serde_json::from_str(&rt.accessibility_json().to_string()).unwrap()
}

fn texts(node: &Value, out: &mut BTreeSet<String>) {
    match node {
        Value::Object(map) => {
            for name in ["name", "description", "value", "placeholder"] {
                if let Some(text) = map.get(name).and_then(Value::as_str) {
                    out.insert(text.to_owned());
                }
            }
            map.values().for_each(|v| texts(v, out));
        }
        Value::Array(all) => all.iter().for_each(|v| texts(v, out)),
        _ => {}
    }
}

/// `GER-010`: with the German kit no component shows an English text of the library. A text is
/// recognised by its words between the places.
#[test]
fn ger010_each_component_shows_the_german_texts() {
    rune::set_labels(german_label);
    let kit = german(Kit::neutral(false));
    let tables = tables();
    // Words of the stories' own data that a text of the library has, too.
    let data = [
        "Week",
        "Next",
        "Year",
        "Calendar",
        "View",
        "Note",
        "Try again",
        "Capacity",
        "Commands",
        "Pages",
        "Start",
    ];
    let mut left = BTreeSet::new();
    // These features came after this specification; their German texts follow, and then their line
    // goes from this list.
    let later = [
        "charts-special",
        "mobile",
        "node-editor",
        "maps",
        "scheduling",
        "exchange",
        "print",
        "editors",
        "viewers",
        "notices",
        "assistant",
        "operations",
    ];
    // The specimens show the names of the tokens.
    let shown = |story: &Story| {
        !story.id.starts_with("tokens.")
            && !story.id.starts_with("design.")
            && !later.contains(&story.feature)
    };
    for story in stories().into_iter().filter(shown) {
        let mut shown = BTreeSet::new();
        texts(&drawn(story, &kit), &mut shown);
        for text in shown {
            for (names, german) in &tables {
                for (name, own) in names {
                    if german[name] != *own && *own == text && !data.contains(&&*text) {
                        left.insert(format!("{}: {name}: {text}", story.id));
                    }
                }
            }
        }
    }
    assert!(left.is_empty(), "{left:#?}");
}

/// `GER-011`: numbers and dates follow the German conventions, too, and what the host sets
/// afterwards counts.
#[test]
fn ger011_the_kit_carries_the_conventions() {
    let kit = german(Kit::neutral(true));
    let locale = kit.ext::<Locale>();
    assert_eq!((locale.decimal, locale.group), (',', Some('.')));
    assert_eq!(*kit.ext::<DateStyle>(), DateStyle::german());
    let own = kit.with_ext(Messages {
        form_submit: "Senden".into(),
        ..Messages::german()
    });
    assert_eq!(own.ext::<Messages>().form_submit, "Senden");
    assert_eq!(own.ext::<Messages>().loading, "Wird geladen");
}

/// `GER-012`: Rune's own words have German names, and the names of the host stay.
#[test]
fn ger012_the_words_of_rune() {
    let all = [
        Label::Cut,
        Label::Copy,
        Label::Paste,
        Label::SelectAll,
        Label::Undo,
        Label::Redo,
        Label::LearnSpelling,
        Label::NoGuesses,
        Label::Spellcheck,
        Label::SpellcheckLanguages,
        Label::Menu("Edit"),
        Label::Menu("Window"),
        Label::Minimize,
        Label::Maximize,
        Label::Restore,
        Label::Zoom,
        Label::Close,
        Label::BringAllToFront,
        Label::StartDictation,
        Label::EmojiAndSymbols,
        Label::SpellingAndGrammar,
        Label::CheckSpellingWhileTyping,
        Label::Substitutions,
        Label::SmartQuotes,
        Label::SmartDashes,
        Label::TextReplacement,
        Label::About("App"),
        Label::Services,
        Label::Hide("App"),
        Label::HideOthers,
        Label::ShowAll,
        Label::Quit("App"),
        Label::MoreNestedLines(1),
        Label::MoreNestedLines(2),
        Label::OpenLink,
        Label::CopyLink,
        Label::SaveImageAs,
        Label::CopyImage,
        Label::CopyImageAddress,
        Label::Key("Ctrl"),
        Label::Clear,
        Label::CloseTab,
        Label::Working,
        Label::NeedsAttention,
        Label::Unread,
        Label::Failed,
        Label::Saved,
        Label::Loading,
        Label::Search(None),
        Label::Search(Some("Mail")),
        Label::ZoomIn,
        Label::ZoomOut,
        Label::ZoomToFit,
        Label::ContextMenu,
        Label::MoveUp,
        Label::MoveDown,
        Label::PreviousMatch,
        Label::NextMatch,
        Label::NoMatches,
        Label::MatchCount(1, 2),
        Label::ExpandFold(3),
        Label::CollapseFold(3),
        Label::TextInput,
        Label::PasswordInput,
        Label::ResizeColumn("Name"),
        Label::ResizeColumnHint,
        Label::Cancel,
    ];
    for label in all {
        let german = german_label(label).unwrap();
        assert_ne!(german, rune::labels::english(label));
    }
    for label in [
        Label::Menu("Bericht"),
        Label::Language("de"),
        Label::Key("F5"),
    ] {
        assert_eq!(german_label(label), None);
    }
}
