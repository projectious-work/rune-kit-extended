//! Tests of `german-texts@v1`: every text of the library exists in German, says the same, and
//! reaches the components.
#![cfg(all(
    feature = "algorithms",
    feature = "stories",
    feature = "special-inputs",
    feature = "workbench",
    feature = "assistant",
    feature = "bibliography",
    feature = "canvas",
    feature = "charts-special",
    feature = "chemistry",
    feature = "data-grid",
    feature = "biology",
    feature = "drawings",
    feature = "form-designer",
    feature = "editors",
    feature = "exchange",
    feature = "chess",
    feature = "chords",
    feature = "latex",
    feature = "commands",
    feature = "mailbox",
    feature = "maps",
    feature = "marks",
    feature = "math",
    feature = "mobile",
    feature = "node-editor",
    feature = "notices",
    feature = "operations",
    feature = "print",
    feature = "rule-editor",
    feature = "scheduling",
    feature = "viewers"
))]
#![allow(clippy::unwrap_used, reason = "a failed test step stops the test")]

use std::collections::{BTreeMap, BTreeSet};

use rune::{Cx, El, Env, Label, Runtime};
use rune_kit_extended::model::chart::Functions;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::{
    AlgorithmMessages, AssistantMessages, AttachmentMessages, BibliographyMessages,
    BiologyMessages, CanvasCreateMessages, CanvasLibraryMessages, CanvasLookMessages,
    CanvasMessages, CanvasMindMessages, CanvasNoteMessages, CanvasPokerMessages,
    CanvasPresenceMessages, CanvasRecordsMessages, CanvasRemarkMessages, CanvasSlidesMessages,
    CanvasTableMessages, CanvasVoteMessages, ChartMessages, ChemistryMessages, ChessMessages,
    ChordMessages, CommandMessages, CommentMessages, ConditionMessages, DateStyle, DrawingMessages,
    EditorMessages, ExportMessages, FileManagerMessages, FormDesignerMessages, FunctionMessages,
    GanttDetailMessages, GraphMessages, GridTexts, InputMessages, LatexMessages, Locale,
    MailMessages, MapMessages, MarkMessages, MathInputMessages, MathMessages, Messages,
    MobileMessages, MoveMessages, NetworkEditMessages, NotationMessages, NoticeMessages,
    OperationsMessages, PeopleMessages, PlanEditMessages, PlanWorkMessages, PortfolioEditMessages,
    PortfolioMessages, PrintMessages, ReferenceMessages, RuleMessages, ScheduleMessages,
    SourceMessages, SpecialMessages, SwimlaneMessages, TalkMessages, TourMessages, ViewerMessages,
    WorkbenchMessages, german, german_label,
};
use rune_kit_extended::view::stories::{Story, stories};
use serde_json::Value;

/// The fields and texts of a type of texts, read from its debug output, which names each field.
fn fields(debug: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut list = String::new();
    for line in debug.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_suffix(": [") {
            name.clone_into(&mut list);
        } else if line.starts_with('"') {
            // A text of a list, such as the name of a month.
            let text = line.trim_end_matches(',').trim_matches('"');
            out.insert(format!("{list} {}", out.len()), text.to_owned());
        }
        if let Some((name, text)) = line.trim().trim_end_matches(',').split_once(": \"") {
            let text = text.strip_suffix('"').unwrap().replace("\\\"", "\"");
            out.insert(name.to_owned(), text.replace("\\u{a0}", "\u{a0}"));
        }
    }
    out
}

type Texts = BTreeMap<String, String>;

/// The name of a type, its English and German texts, and those of the kit.
type Table = (&'static str, Texts, Texts, Texts);

/// The English and the German texts of every type.
///
/// The third table holds what the kit of `german` carries.
fn tables() -> Vec<Table> {
    let kit = german(Kit::neutral(false));
    macro_rules! of {
        ($($name:ident)+) => {
            vec![$((
                stringify!($name),
                fields(&format!("{:#?}", $name::default())),
                fields(&format!("{:#?}", $name::german())),
                fields(&format!("{:#?}", kit.ext::<$name>().into_owned())),
            ),)+]
        };
    }
    let mut all = of! {
        Messages
        InputMessages
        WorkbenchMessages
        AssistantMessages
        AttachmentMessages
        MailMessages
        BiologyMessages
        CanvasMessages
        CanvasRecordsMessages
        CanvasCreateMessages
        CanvasLibraryMessages
        CanvasLookMessages
        CanvasNoteMessages
        CanvasPokerMessages
        CanvasSlidesMessages
        CanvasMindMessages
        CanvasPresenceMessages
        CanvasRemarkMessages
        SwimlaneMessages
        CommandMessages
        TalkMessages
        PeopleMessages
        MoveMessages
        SourceMessages
        MobileMessages
        CanvasTableMessages
        CanvasVoteMessages
        ChartMessages
        ChessMessages
        ConditionMessages
        FormDesignerMessages
        RuleMessages
        ChordMessages
        EditorMessages
        CommentMessages
        LatexMessages
        MarkMessages
        ExportMessages
        GridTexts
        MapMessages
        MathMessages
        AlgorithmMessages
        BibliographyMessages
        ChemistryMessages
        NoticeMessages
        TourMessages
        OperationsMessages
        GanttDetailMessages
        PlanEditMessages
        PlanWorkMessages
        NetworkEditMessages
        PortfolioEditMessages
        PortfolioMessages
        ScheduleMessages
        SpecialMessages
        FileManagerMessages
        ViewerMessages
        PrintMessages
        ReferenceMessages
        GraphMessages
        MathInputMessages
    };
    // These are known by their English form.
    let texts = |all: &DrawingMessages| -> Texts {
        let all = all.texts();
        all.map(|(english, text)| (english.into(), text.into()))
            .collect()
    };
    let german = texts(&DrawingMessages::german());
    let english = german.keys().map(|k| (k.clone(), k.clone())).collect();
    let of_kit = texts(&kit.ext::<DrawingMessages>());
    all.push(("DrawingMessages", english, german, of_kit));
    let texts = |all: &FunctionMessages| -> Texts {
        let all = all.texts();
        all.map(|(english, text)| (english.into(), text.into()))
            .collect()
    };
    let german = texts(&FunctionMessages::german());
    let english = german.keys().map(|k| (k.clone(), k.clone())).collect();
    let of_kit = texts(&kit.ext::<FunctionMessages>());
    all.push(("FunctionMessages", english, german, of_kit));
    all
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
    assert!(tables[0].1.len() > 600 && tables[1].1.len() > 40);
    for (_, english, german, _) in tables {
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
        "Online",
        "Bcc",
        "Cc",
        "Navigation",
        "in",
        "Ideal",
        "Median",
        "Atom",
        "Element",
        "Zoom",
        "x",
        "Q",
        "B",
        "kB",
        "MB",
        "GB",
        "April",
        "August",
        "September",
        "November",
        "Name",
        "Text",
        "Person",
        "Block",
        "Code",
        "Link",
        "Ellipse",
        "Orange",
        "Marimekko",
        "r",
        "j",
        "Ω",
        "CSV",
        "TSV",
        "Excel",
        "PNG",
        "PDF",
        "SVG",
        "ID",
        "Region",
        "Integral",
        "Matrix",
        "Roadmap",
        "Portfolio",
        "Axiom",
        "Definition",
        "Lemma",
        "Listing",
        "Listings",
        "Proposition",
        "Plan",
        "Status",
        "Board",
        "Kanban",
        "Person",
        "Team",
        "Server",
        "Cloud",
        "Browser",
        "Laptop",
        "Info",
        "Debug",
        "Trace",
        "Alignment",
        "Generation",
        "Helix",
        "Logo",
        "Polar",
        "Daily",
        "Diode",
        "Motor",
        "Generator",
        "Ring",
        "Option",
    ];
    for (_, english, german, _) in tables() {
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

/// Whether a longer text, such as a summary, holds three or more words of a text of the library in a
/// row.
fn holds(text: &str, own: &str) -> bool {
    own.split(['{', '}']).step_by(2).any(|part| {
        let part = part.trim();
        part.split_whitespace().count() > 2 && text.contains(part)
    }) || filled(text, own)
}

/// Whether a text is this one of the library with its places filled in, such as "Below 100".
fn filled(text: &str, own: &str) -> bool {
    let parts: Vec<_> = own.split(['{', '}']).step_by(2).collect();
    let letters = parts.iter().flat_map(|p| p.chars());
    if parts.len() < 2 || letters.filter(|c| c.is_alphabetic()).count() < 2 {
        return false;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    let Some(mut rest) = text
        .strip_prefix(first)
        .and_then(|rest| rest.strip_suffix(last))
    else {
        return false;
    };
    // Longer sentences are those of the stories, such as "Only owners may delete."
    let short = |value: &str| (1..3).contains(&value.split_whitespace().count());
    for part in &parts[1..parts.len() - 1] {
        match rest.split_once(part) {
            Some((value, after)) if short(value) => rest = after,
            _ => return false,
        }
    }
    short(rest)
}

/// `GER-001`, `GER-010`: every type of texts of `view.messages` has German ones, and `german` sets
/// them in the kit, also where no story shows them.
#[test]
fn ger010_the_kit_carries_the_german_texts_of_every_type() {
    let tables = tables();
    for (name, _, german, of_kit) in &tables {
        assert_eq!(of_kit, german, "{name}");
    }
    let mut known: BTreeSet<_> = tables.iter().map(|t| t.0).collect();
    // It has no fields: `tests/notation_source.rs` looks for a German form of each of its texts.
    let kit = german(Kit::neutral(false));
    assert_eq!(*kit.ext::<NotationMessages>(), NotationMessages::german());
    known.insert("NotationMessages");
    let source = include_str!("../src/view/messages.rs");
    let public = source.split("pub use ").skip(1);
    let names = public.flat_map(|rest| {
        let (list, _) = rest.split_once(';').unwrap();
        list.split(|c: char| !c.is_alphanumeric())
    });
    for name in names.filter(|n| n.ends_with("Messages") || n.ends_with("Texts")) {
        assert!(known.contains(name), "{name} has no German texts here");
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
        "Link",
        // In German this is the word for a day.
        "Tag",
        // Rune Kit names its own grip, and that name cannot be translated.
        "Resize panes",
    ];
    // The same for a word of one story, so that it is still found in the others.
    let own_data: &[(&str, &[&str])] = &[
        ("charts.sparkline.line", &["Line", "Area", "Bars"]),
        ("charts.special.gauge", &["Low", "Use of the hall"]),
        ("charts.special.lens", &["Height"]),
        ("charts.special.tally", &["Vote of the board"]),
        ("charts.special.violin", &["Cycle time"]),
        ("editor.blocks.document", &["Part", "Number"]),
        ("graph.editor.nodes", &["Rows", "Open orders", "Others"]),
        ("graph.topology.states", &["Search"]),
        ("graph.tree.down", &["Design", "Product"]),
        ("patterns.command-palette.list", &["Save"]),
        (
            "patterns.property-inspector.mixed",
            &["Name", "Size", "Width"],
        ),
        (
            "workbench.docking.tabs",
            &["Files", "Log", "Preview", "No errors"],
        ),
        (
            "workbench.ribbon.groups",
            &[
                "Lock", "Commands", "Pages", "Start", "Size", "Copy", "Preview", "Show", "Insert",
            ],
        ),
        ("charts.calendar.days", &["Orders per day"]),
        ("charts.financial.candles", &["Average of 3"]),
        ("charts.special.polar", &["Hours of wind"]),
        ("viewers.json-tree.open", &["Order"]),
        ("diagram.view.flowchart", &["Order", "yes", "no"]),
        (
            "document.viewer.search",
            &["Nothing loads by itself.", "Changes"],
        ),
        ("planning.roadmap.month", &["Build", "Design"]),
        ("maps.map.europe", &["Sales by country"]),
        ("notices.activity.days", &["From 3.90 to 4.20"]),
        ("notices.center.days", &["Open the file"]),
        (
            "notices.quick-start.tasks",
            &["Add a good", "Up to five people."],
        ),
        (
            "patterns.form.groups",
            &[
                "Line 1",
                "Line 1 entfernen",
                "Line 2",
                "Line 2 entfernen",
                "Line hinzufügen",
            ],
        ),
        ("operations.catalog.mixed", &["Database"]),
        ("patterns.access.list", &["Read and change all files in it"]),
        // The German word is the same.
        ("patterns.designer.default", &["Name"]),
        ("patterns.form.invalid", &["Private"]),
        ("patterns.kanban.board", &["Export as CSV"]),
        ("patterns.masked-input.default", &["Code from the message"]),
        ("patterns.motion.unfold", &["Show the order"]),
        ("patterns.state-panel.empty", &["Add a row"]),
        ("patterns.version-history.record", &["Date", "Title"]),
    ];
    let mut left = BTreeSet::new();
    // The specimens show the names of the tokens.
    let shown =
        |story: &Story| !story.id.starts_with("tokens.") && !story.id.starts_with("design.");
    for story in stories().into_iter().filter(shown) {
        let mut shown = BTreeSet::new();
        texts(&drawn(story, &kit), &mut shown);
        let of_story = own_data.iter().find(|(id, _)| *id == story.id);
        let of_story = of_story.map_or(&[][..], |(_, words)| words);
        shown.retain(|text| !data.contains(&&**text) && !of_story.contains(&&**text));
        for text in shown {
            for (_, names, german, _) in &tables {
                for (name, own) in names {
                    // The names of files and of their columns stand in no view, and are common
                    // words that data of a story may have too.
                    let in_file = name.starts_with("file_") || name.starts_with("column_");
                    if !in_file
                        && german[name] != *own
                        && (*own == text || holds(&text, own))
                        && !filled(&text, &german[name])
                    {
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

/// Each text that the reader of functions says has a German one, and each German one is said.
#[test]
fn the_texts_of_functions_are_those_of_the_model() {
    let said = std::cell::RefCell::new(BTreeSet::new());
    let say = |text: &str| {
        said.borrow_mut().insert(text.to_owned());
        String::new()
    };
    Functions::hints(&say);
    for text in ["a", "a ", "cos(t), ", "x ", "x; ", "x; for 0 "] {
        Functions::suggest(text, text.len(), &say);
    }
    let long = [
        "x".repeat(501),
        "(".repeat(100),
        "#".repeat(20_001),
        (0..21).map(|n| format!("{n}\n")).collect(),
    ];
    let short = [
        "",
        "a =",
        "y",
        "x)",
        "x; for",
        "x; fill",
        "x; for 2 to 1",
        "x; a",
        "x\nx",
        "=x",
        "t, t; fill 0 to 1",
        "x; for 0 to 1; for 0 to 1",
        "x; for 0 to 1/0",
    ];
    for text in long.iter().map(String::as_str).chain(short) {
        Functions::parse(text).unwrap_err().mistake(&say);
    }
    let german = FunctionMessages::german();
    let german: BTreeSet<_> = german
        .texts()
        .map(|(english, _)| english.to_owned())
        .collect();
    assert_eq!(said.into_inner(), german);
}
