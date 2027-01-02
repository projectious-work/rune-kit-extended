//! `german-texts@v1` (`GER-001` to `GER-013`) and its journeys 1 and 2.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Debug;
use std::sync::OnceLock;

use rune_kit_extended::model::form::{
    FieldKind, FieldSpec, FormState, Number, Rule, format_number, read_number,
};
use rune_kit_extended::model::time::Weekday;
use rune_kit_extended::rune::{Cx, El, Env, Label, Runtime};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::messages::*;
use rune_kit_extended::view::patterns::number_format;
use rune_kit_extended::view::stories::stories;

use crate::common::{click_node, drawn, light, page, said, says_like, text_rect, window};
use crate::form_view::App;
use crate::forms_and_validation::text;
use crate::support::{click, names};

/// The texts of a type by field, read from its debug output: a text in a list or in a type
/// within gets the field before it and a number.
fn fields<T: Debug>(texts: &T) -> BTreeMap<String, String> {
    let shown = format!("{texts:?}");
    let (mut out, mut word, mut field) = (BTreeMap::new(), String::new(), String::new());
    let mut signs = shown.chars().peekable();
    while let Some(sign) = signs.next() {
        if sign == '"' || sign == '\'' {
            let mut text = String::new();
            while let Some(inner) = signs.next().filter(|s| *s != sign) {
                text.push(inner);
                if inner == '\\' {
                    text.extend(signs.next());
                }
            }
            if sign == '"' {
                let mut key = field.clone();
                while out.contains_key(&key) {
                    key.push('+');
                }
                out.insert(key, text);
            }
        } else if sign == ':' {
            field = std::mem::take(&mut word);
        } else if sign.is_alphanumeric() || sign == '_' {
            word.push(sign);
        } else {
            word.clear();
        }
    }
    out
}

struct Pair {
    /// Type and field.
    place: String,
    english: String,
    german: String,
}

/// Every text of the library in both languages.
fn pairs() -> &'static [Pair] {
    static ALL: OnceLock<Vec<Pair>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = Vec::new();
        macro_rules! both {
            ($($name:ident),+ $(,)?) => {$(
                let (english, german) = (fields(&$name::default()), fields(&$name::german()));
                assert!(!english.is_empty(), stringify!($name));
                let keys = |all: &BTreeMap<String, String>| all.keys().cloned().collect::<Vec<_>>();
                assert_eq!(keys(&english), keys(&german), stringify!($name));
                for (field, english) in english {
                    let german = german[&field].clone();
                    let place = format!("{}::{field}", stringify!($name));
                    out.push(Pair { place, english, german });
                }
            )+};
        }
        both!(
            AlgorithmMessages,
            AssistantMessages,
            BibliographyMessages,
            BiologyMessages,
            CanvasCreateMessages,
            CanvasLibraryMessages,
            CanvasLookMessages,
            CanvasMessages,
            CanvasMindMessages,
            CanvasNoteMessages,
            CanvasPokerMessages,
            CanvasPresenceMessages,
            CanvasRecordsMessages,
            CanvasRemarkMessages,
            CanvasSlidesMessages,
            CanvasTableMessages,
            CanvasVoteMessages,
            ChartMessages,
            ChemistryMessages,
            ChessMessages,
            ChordMessages,
            CommentMessages,
            DrawingMessages,
            EditorMessages,
            ExportMessages,
            FileManagerMessages,
            FunctionMessages,
            GanttDetailMessages,
            GraphMessages,
            GridTexts,
            InputMessages,
            MapMessages,
            MathInputMessages,
            MathMessages,
            Messages,
            MobileMessages,
            MoveMessages,
            NetworkEditMessages,
            NotationMessages,
            NoticeMessages,
            OperationsMessages,
            PeopleMessages,
            PlanEditMessages,
            PlanWorkMessages,
            PortfolioEditMessages,
            PortfolioMessages,
            PrintMessages,
            ReferenceMessages,
            ScheduleMessages,
            SourceMessages,
            SpecialMessages,
            SwimlaneMessages,
            TourMessages,
            ViewerMessages,
            WorkbenchMessages
        );
        out
    })
}

/// The places of a text, such as `{count}`.
fn places(text: &str) -> BTreeSet<&str> {
    let parts = text.split('{').skip(1);
    parts
        .filter_map(|p| p.split_once('}'))
        .map(|(name, _)| name)
        .collect()
}

/// The words of a text outside its places.
fn words_of(text: &str) -> Vec<String> {
    let mut plain = String::new();
    let mut inside = false;
    for sign in text.chars() {
        inside = (inside || sign == '{') && sign != '}';
        let word = !inside && (sign.is_alphabetic() || sign == '\'');
        plain.push(if word { sign } else { ' ' });
    }
    plain.split_whitespace().map(str::to_owned).collect()
}

/// `GER-001`: each text has a German one, and none is empty where the English one is not.
#[test]
fn ger001_every_text_has_a_german_one() {
    assert!(pairs().len() > 1_000, "{}", pairs().len());
    let missing: Vec<_> = pairs()
        .iter()
        .filter(|p| p.german.trim().is_empty() && !p.english.trim().is_empty())
        .map(|p| &p.place)
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

/// `GER-002`: the same places to fill in.
#[test]
fn ger002_the_same_places() {
    let wrong: Vec<_> = pairs()
        .iter()
        .filter(|p| places(&p.english) != places(&p.german))
        .map(|p| format!("{}: {:?} {:?}", p.place, p.english, p.german))
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// `GER-002`: the names of days and months are split at spaces: 7 and 12 words.
#[test]
fn ger002_as_many_names_of_days_and_months() {
    let mut count = 0;
    for pair in pairs() {
        let field = pair.place.rsplit("::").next().unwrap();
        let wanted = match field {
            "date_weekdays" | "date_weekdays_short" | "plan_weekdays" => 7,
            "date_months" | "date_months_short" => 12,
            _ => continue,
        };
        count += 1;
        for text in [&pair.english, &pair.german] {
            assert_eq!(
                text.split_whitespace().count(),
                wanted,
                "{}: {text}",
                pair.place
            );
        }
    }
    assert_eq!(count, 5);
}

/// Words that are written the same in both languages, without regard to case.
const SAME: &str = "
    a album alarm alpha am ampere an animation april arm atom audio august bach band bar
    basis beta bit block board bold boson box boxplot browser bus byte bytes cache camping
    canvas chart charts chat check chef chi client cloud code codon comic computer container
    content cookie cosinus cursor dashboard datum delta dens design desktop detail details diagonal
    digital diode dock dollar download drop drum editor eis element ellipse email emission
    epsilon eta euro excel export extra fan farm fax feedback feynman filter film flash form
    format forum gamma gantt generator gluon gold graph graphviz hand hardware hash helium
    higgs hold home horizontal host hotel icon import in index information integral international
    internet iota is job journal kanban kappa kilo label lambda land laser latex layout limit
    line linear link links liter log login logo lineal magnet manager map marker markdown matrix
    maximum median medium meeting mermaid meson meter mindmap minimum minus minute mix mobil modal
    moment monitor motor mu multi museum muon name neutral neutrino neutron nominal normal
    november nu objektiv offline ohm omega online operation option optional orange oval
    pan panorama parallel park patch pause person phase phi photon pi pixel pivot plan planning
    plot plus podcast poker polar pool portfolio position positron post problem proton psi
    psychrometer puls punk quark radar radial radio radius rest rho ring risk route router sand
    sankey schema score scroll scrum september server service set sigma signal sinus snap so
    software sonar spider spin spline sponsor sport sprint standard start status stop story
    stream student style sub sunburst super symbol synchron syntax system tab tablet tag tags
    tan tau team telefon tempo tennis tensor term terminal test text theta ticket tikz toast
    ton top tour trace transfer transistor treemap trend tutorial uniform update upload upsilon
    venn version vertex video violin vision volt volume wafer warm wasser watt web wiki wild
    wind winter workshop zebra zero zeta zone zoom zylinder";

/// `GER-003`: a text is the same only without words, or with words that both languages share.
///
/// Abbreviations in capitals, such as `PNG`, names of keys and signs of up to two letters count
/// as shared. The list above is this test's reading of the contract, which names no list.
#[test]
fn ger003_only_shared_words_stay() {
    let same: BTreeSet<&str> = SAME.split_whitespace().collect();
    let shared = |word: &String| {
        let keys = ["Ctrl", "Shift", "Alt", "Tab", "Esc", "Enter"];
        word.chars().count() <= 2
            || word.chars().all(char::is_uppercase)
            || keys.contains(&word.as_str())
            || same.contains(word.to_lowercase().as_str())
    };
    let wrong: Vec<_> = pairs()
        .iter()
        .filter(|p| p.english == p.german && !words_of(&p.english).iter().all(shared))
        .map(|p| format!("{}: {:?}", p.place, p.english))
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// `GER-004`: no text says "du". That they say "Sie" where they address somebody is for a human
/// look.
#[test]
fn ger004_no_text_says_du() {
    let familiar = [
        "du", "dich", "dir", "dein", "deine", "deinen", "deinem", "deiner", "deines", "euch",
        "euer", "eure",
    ];
    let wrong: Vec<_> = pairs()
        .iter()
        .filter(|p| {
            let words = words_of(&p.german);
            words
                .iter()
                .any(|w| familiar.contains(&w.to_lowercase().as_str()))
        })
        .map(|p| format!("{}: {}", p.place, p.german))
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

struct Shown(fn(&Kit) -> El, Kit);

fn story(app: &Shown, _: &mut Cx<Shown>) -> El {
    page((app.0)(&app.1), Vec::new())
}

/// Whether `shown` is `text` with something in each of its places.
fn is_filled(text: &str, shown: &str) -> bool {
    let mut parts = Vec::new();
    for part in text.split('{') {
        parts.push(part.split_once('}').map_or(part, |(_, rest)| rest));
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    let Some(mut rest) = shown.strip_prefix(first) else {
        return false;
    };
    for part in &parts[1..parts.len() - 1] {
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    rest.ends_with(last)
}

/// Draws every eighth story from `first` on with the German kit and looks for English texts.
///
/// A text of a single word may be one of the host of the story, such as a name, and is not
/// compared.
fn stories_are_german(first: usize) {
    let telling = |p: &&Pair| {
        let words = words_of(&p.english);
        let letters: usize = words.iter().map(|w| w.chars().count()).sum();
        p.english != p.german && words.len() >= 2 && letters >= 10
    };
    let (open, whole): (Vec<&Pair>, Vec<&Pair>) = pairs()
        .iter()
        .filter(telling)
        .partition(|p| p.english.contains('{'));
    let whole: HashMap<&str, &Pair> = whole.iter().map(|p| (p.english.as_str(), *p)).collect();
    let mut left = Vec::new();
    for story_of in stories().iter().skip(first).step_by(8) {
        let state = Shown(story_of.build, german(light()));
        let mut rt = Runtime::new(state, story, (1_000.0, 900.0), Env::new(false, 1.0));
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let all: BTreeSet<String> = said(&mut rt).into_iter().collect();
        for shown in all {
            let found = whole.get(shown.as_str()).copied();
            let found = found.or_else(|| {
                let fits = |p: &&&Pair| is_filled(&p.english, &shown);
                open.iter().find(fits).copied()
            });
            if let Some(pair) = found {
                left.push(format!("{}: {shown:?} ({})", story_of.id, pair.place));
            }
        }
    }
    assert!(left.is_empty(), "{left:#?}");
}

macro_rules! story_tests {
    ($($name:ident: $first:literal),+) => {$(
        /// `GER-010`, journey 2: an eighth of the stories with the German kit.
        #[test]
        fn $name() {
            stories_are_german($first);
        }
    )+};
}

story_tests!(
    ger010_journey2_stories_1: 0,
    ger010_journey2_stories_2: 1,
    ger010_journey2_stories_3: 2,
    ger010_journey2_stories_4: 3,
    ger010_journey2_stories_5: 4,
    ger010_journey2_stories_6: 5,
    ger010_journey2_stories_7: 6,
    ger010_journey2_stories_8: 7
);

/// `GER-010`: the German texts are there, not only the English ones gone.
#[test]
fn ger010_a_story_shows_german() {
    let texts = Messages::german();
    for (id, title) in [
        ("patterns.state-panel.loading", &texts.loading),
        ("patterns.state-panel.empty", &texts.empty),
        ("patterns.state-panel.no-results", &texts.no_results),
    ] {
        let all = stories();
        let found = all.iter().find(|s| s.id == id).expect("the story");
        let mut rt = window(Shown(found.build, german(light())), story, (600.0, 400.0));
        assert_eq!(names(&mut rt, "status"), [title.as_str()]);
    }
}

fn invoice(kit: Kit) -> Runtime<App> {
    let form = FormState::new(vec![
        FieldSpec::new("name", "Kunde", FieldKind::Text).rule(Rule::Required),
        FieldSpec::new("day", "Datum", FieldKind::Date),
    ]);
    let mut app = App::new(form.expect("a form"));
    app.form.set("day", text("2026-12-29"));
    app.edits.sync(&app.form);
    app.kit = kit;
    crate::form_view::show(app)
}

/// `GER-010`, `GER-011`, journey 1: errors, date and calendar of a form are German.
#[test]
fn ger011_journey1_a_form_in_german() {
    let (texts, inputs) = (Messages::german(), InputMessages::german());
    let mut rt = invoice(german(light()));
    click(&mut rt, "f/submit");
    assert!(says_like(&mut rt, &texts.form_required));
    assert!(!says_like(&mut rt, &Messages::default().form_required));
    let calendar = crate::common::button_like(&mut rt, &inputs.date_choose, "");
    click_node(&mut rt, &calendar);
    let days: Vec<_> = inputs.date_weekdays_short.split_whitespace().collect();
    let left = |rt: &mut Runtime<App>, day: &str| text_rect(rt, day)[0];
    // The list of names begins with Monday (the day it stands for is told by the German names).
    let (monday, sunday) = (left(&mut rt, "Mo"), left(&mut rt, "So"));
    assert!(days.contains(&"Mo") && days.contains(&"So"), "{days:?}");
    assert!(monday < sunday, "a week begins on Monday");
    let months: Vec<_> = inputs.date_months.split_whitespace().collect();
    assert_eq!(months[11], "Dezember");
    assert!(drawn(&mut rt).iter().any(|t| t.contains("Dezember")));
}

/// `GER-011`: numbers as `1.234,50`, dates with points, weeks from Monday.
#[test]
fn ger011_the_kit_carries_locale_and_dates() {
    let kit = german(light());
    assert_eq!(*kit.ext::<Locale>(), Locale::german());
    assert_eq!(*kit.ext::<DateStyle>(), DateStyle::german());
    let locale = kit.ext::<Locale>();
    assert_eq!((locale.decimal, locale.group), (',', Some('.')));
    assert_eq!(locale.first_day_of_week, Weekday::Monday);
    let format = number_format(&kit);
    let value = Number::parse("1234.5");
    let read = read_number("1.234,50", &format, &Default::default());
    assert_eq!(read, Ok(value));
    assert_eq!(format_number(value.unwrap(), &format), "1.234,5");
}

/// `GER-011`: what the host sets afterwards counts.
#[test]
fn ger011_the_host_has_the_last_word() {
    let kit = german(light())
        .with_ext(Messages::default())
        .with_ext(Locale::german().first_day_of_week(Weekday::Sunday));
    assert_eq!(*kit.ext::<Messages>(), Messages::default());
    assert_eq!(*kit.ext::<InputMessages>(), InputMessages::german());
    let mut rt = invoice(kit);
    click(&mut rt, "f/submit");
    assert!(says_like(&mut rt, &Messages::default().form_required));
    let choose = InputMessages::german().date_choose;
    let calendar = crate::common::button_like(&mut rt, &choose, "");
    click_node(&mut rt, &calendar);
    let (monday, sunday) = (text_rect(&mut rt, "Mo")[0], text_rect(&mut rt, "So")[0]);
    assert!(sunday < monday, "Sunday first now");
}

/// `GER-011`: a function of the host that writes dates decides.
#[test]
fn ger011_a_function_of_the_host_decides() {
    use rune_kit_extended::model::schedule::{Ends, Repeats, Rule};
    use rune_kit_extended::model::time::Date;
    use rune_kit_extended::view::schedule::rule_text;
    let last = Date::new(2026, 12, 29).unwrap();
    let rule = Rule::new(Repeats::Daily).ends(Ends::On(last));
    let shown = rule_text(&rule, &german(light()), |date| format!("<{}>", date.year()));
    assert!(
        shown.contains("<2026>") && !shown.contains("29.12"),
        "{shown}"
    );
}

/// `GER-012`: a German name for each word of Rune, and none for names of the host.
#[test]
fn ger012_words_of_rune() {
    use Label::*;
    let all = [
        Cut,
        Copy,
        Paste,
        SelectAll,
        Undo,
        Redo,
        LearnSpelling,
        NoGuesses,
        Spellcheck,
        SpellcheckLanguages,
        Menu("Edit"),
        Menu("Window"),
        Minimize,
        Maximize,
        Restore,
        Zoom,
        Close,
        BringAllToFront,
        StartDictation,
        EmojiAndSymbols,
        SpellingAndGrammar,
        CheckSpellingWhileTyping,
        Substitutions,
        SmartQuotes,
        SmartDashes,
        TextReplacement,
        About("Atlas"),
        Services,
        Hide("Atlas"),
        HideOthers,
        ShowAll,
        Quit("Atlas"),
        MoreNestedLines(3),
        OpenLink,
        CopyLink,
        SaveImageAs,
        CopyImage,
        CopyImageAddress,
        Clear,
        CloseTab,
        Working,
        NeedsAttention,
        Unread,
        Failed,
        Saved,
        Loading,
        Search(None),
        Search(Some("Atlas")),
        ZoomIn,
        ZoomOut,
        ZoomToFit,
        ContextMenu,
        MoveUp,
        MoveDown,
        PreviousMatch,
        NextMatch,
        NoMatches,
        MatchCount(2, 7),
        ExpandFold(4),
        CollapseFold(4),
        TextInput,
        PasswordInput,
        ResizeColumn("Atlas"),
        ResizeColumnHint,
        Cancel,
    ];
    for label in all {
        let name = german_label(label).unwrap_or_default();
        assert!(!name.trim().is_empty(), "{label:?} has no German name");
        let shown = format!("{label:?}");
        if shown.contains("Atlas") {
            assert!(name.contains("Atlas"), "{shown}: {name}");
        }
        for number in ["(3)", "(4)"] {
            if shown.contains(number) {
                assert!(name.contains(&number[1..2]), "{shown}: {name}");
            }
        }
    }
    assert!(german_label(MatchCount(2, 7)).is_some_and(|t| t.contains('2') && t.contains('7')));
    assert_eq!(german_label(Cancel).as_deref(), Some("Abbrechen"));
    // Rune asks the platform for the name of a language, so that none is needed here.
    let language = german_label(Language("de-DE"));
    assert!(language.is_none_or(|name| name.contains("Deutsch")));
    assert_eq!(german_label(Menu("Atlas")), None, "a menu of the host");
}

/// `GER-013`: without these calls all stays English.
#[test]
fn ger013_without_german_all_is_english() {
    let kit = Kit::neutral(false);
    assert_eq!(*kit.ext::<Messages>(), Messages::default());
    assert_eq!(*kit.ext::<InputMessages>(), InputMessages::default());
    assert_eq!(*kit.ext::<Locale>(), Locale::derive(&kit));
    assert_eq!(number_format(&kit).decimal, '.');
    assert_eq!(Messages::default().loading, "Loading");
    let mut rt = invoice(kit);
    click(&mut rt, "f/submit");
    assert!(says_like(&mut rt, &Messages::default().form_required));
}
