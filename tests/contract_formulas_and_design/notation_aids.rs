//! `notation-source@v1`: options, help and mistakes for every notation of the catalog.

use std::cell::RefCell;
use std::collections::BTreeSet;

use rune_kit_extended::model::algorithm::Algorithm;
use rune_kit_extended::model::base::{SourceHint, SourceMistake, SourceOption, fitting};
use rune_kit_extended::model::bibliography::{
    Bibliography, BibliographyLimits, Entry, EntryKind, Person as Author,
};
use rune_kit_extended::model::biology::{Alignment, Membrane, Pedigree, Phylogeny};
use rune_kit_extended::model::chemistry::{Equation, Scheme, Structure};
use rune_kit_extended::model::chess::{ChessGame, ChessLimits, ChessPosition};
use rune_kit_extended::model::chords::{Chord, ChordError, Naming, Song, Tab};
use rune_kit_extended::model::drawing::{BitFields, TimingDiagram};
use rune_kit_extended::model::math::{Formula, MathStyle};
use rune_kit_extended::model::references::{ReferenceFault, References};
use rune_kit_extended::model::viewers::{JsonDocument, JsonLimits};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{DiagramProblem, DiagramState};
use rune_kit_extended::view::messages::{
    AlgorithmMessages, ChordMessages, MathMessages, NotationMessages,
};

type Say<'a> = &'a dyn Fn(&str) -> String;

/// The texts at which options are asked for: the sample, or what the help writes where the contract shows no text.
fn samples(aid: &Aid) -> Vec<String> {
    if !aid.sample.is_empty() {
        return vec![aid.sample.to_owned()];
    }
    let hints = (aid.hints)(&english).into_iter();
    hints.map(|h| h.insert.unwrap_or(h.write)).collect()
}

/// One notation of the catalog: a text that is right, and its aid.
struct Aid {
    name: &'static str,
    sample: &'static str,
    /// A text that the reader has to refuse; empty where no text is refused.
    wrong: &'static str,
    suggest: fn(&str, usize, Say) -> Vec<SourceOption>,
    hints: fn(Say) -> Vec<SourceHint>,
    mistake: fn(&str, Say) -> Option<SourceMistake>,
}

const TIMING: &str = r#"{ "signal": [
  { "name": "clk", "wave": "p...", "node": ".a" },
  { "name": "data", "wave": "x3.x", "data": ["A"], "node": ".b" }
], "edge": ["a~>b later"] }"#;
const FIELDS: &str = r#"{ "reg": [ { "bits": 8, "name": "op" }, { "bits": 4, "name": "rd" } ], "config": { "bits": 12 } }"#;
const ALGORITHM: &str = "\\begin{algorithmic}\n\\STATE $x \\gets 1$\n\\IF{$x > 0$}\n\\STATE stop\n\\ENDIF\n\\end{algorithmic}";
const CHESS: &str = "[White \"Ada\"]\n\n1. e4 e5 2. Nf3 {good} Nc6 (2... d6) *";
const SONG: &str = "{title: A song}\n{start_of_verse}\n[C]Some [G7]words\n{end_of_verse}\n";
const TAB: &str = "e|--0--|\nB|--1--|\nG|--0--|\nD|--2--|\nA|--3--|\nE|-----|\n";
const WORKS: &str = "@book{knuth, author = {Donald Knuth}, title = {Art}, year = 1968}";
const LABELS: &str = "> [!theorem] One {#thm:one}\n> It holds.\n\nSee @thm:one.";

fn drawn() -> [Aid; 5] {
    [
        Aid {
            name: "timing",
            sample: TIMING,
            wrong: r#"{ "signal": [ { "name": "clk", "wave": "p..." "#,
            suggest: TimingDiagram::suggest,
            hints: TimingDiagram::hints,
            mistake: |t, say| Some(TimingDiagram::from_wavejson(t).err()?.mistake(t, say)),
        },
        Aid {
            name: "fields",
            sample: FIELDS,
            wrong: r#"{ "reg": [ { "bits": 8, "name": "op" "#,
            suggest: BitFields::suggest,
            hints: BitFields::hints,
            mistake: |t, say| Some(BitFields::from_wavejson(t).err()?.mistake(t, say)),
        },
        Aid {
            name: "mermaid",
            sample: "flowchart LR\n  a[One] --> b[Two]\n  b --> c\n",
            wrong: "",
            suggest: DiagramState::suggest,
            hints: |say| DiagramState::hints("flowchart LR\n", say),
            mistake: |_, _| None,
        },
        Aid {
            name: "json",
            sample: r#"{ "name": "Ada", "list": [1, true, null] }"#,
            wrong: r#"{ "name": }"#,
            suggest: JsonDocument::suggest,
            hints: JsonDocument::hints,
            mistake: |t, say| {
                let read = JsonDocument::parse(t, &JsonLimits::default());
                Some(read.err()?.mistake(t, say))
            },
        },
        Aid {
            name: "references",
            sample: LABELS,
            wrong: "",
            suggest: References::suggest,
            hints: References::hints,
            mistake: |_, _| None,
        },
    ]
}

fn living() -> [Aid; 4] {
    [
        Aid {
            name: "alignment",
            sample: ">one\nMKV-LA\n>two\nMKVILA\n",
            wrong: ">one\nMKV\n>two\nMKVILA\n",
            suggest: Alignment::suggest,
            hints: Alignment::hints,
            mistake: |t, say| Some(Alignment::parse(t).err()?.mistake(t, say)),
        },
        Aid {
            name: "membrane",
            sample: "",
            wrong: "\u{1}",
            suggest: Membrane::suggest,
            hints: Membrane::hints,
            mistake: |t, say| Some(Membrane::read(t).err()?.mistake(t, say)),
        },
        Aid {
            name: "phylogeny",
            sample: "((Ape:1,Bat:2)90:3,Cat:4);",
            wrong: "((Ape:1,Bat:2",
            suggest: Phylogeny::suggest,
            hints: Phylogeny::hints,
            mistake: |t, say| Some(Phylogeny::parse(t).err()?.mistake(t, say)),
        },
        Aid {
            name: "family",
            sample: "",
            wrong: "\u{1}",
            suggest: Pedigree::suggest,
            hints: Pedigree::hints,
            mistake: |t, say| Some(Pedigree::read(t).err()?.mistake(say)),
        },
    ]
}

fn chemical() -> [Aid; 4] {
    [
        Aid {
            name: "mhchem",
            sample: "2H2 + O2 ->[heat] 2H2O",
            wrong: "H2O + (Na",
            suggest: Equation::suggest,
            hints: Equation::hints,
            mistake: |t, say| Some(Equation::parse(t).err()?.mistake(t, say)),
        },
        Aid {
            name: "smiles",
            sample: "CC(=O)Oc1ccccc1",
            wrong: "CC(=O",
            suggest: Structure::suggest_smiles,
            hints: Structure::hints_smiles,
            mistake: |t, say| Some(Structure::from_smiles(t).err()?.mistake(t, say)),
        },
        Aid {
            name: "chemfig",
            sample: "H-C(-[2]H)(-[6]H)-O-H",
            wrong: "H-C(-[2]H",
            suggest: Structure::suggest_chemfig,
            hints: Structure::hints_chemfig,
            mistake: |t, say| Some(Structure::from_chemfig(t).err()?.mistake(t, say)),
        },
        Aid {
            name: "scheme",
            sample: "",
            wrong: "",
            suggest: Scheme::suggest,
            hints: Scheme::hints,
            mistake: |t, say| Some(Scheme::parse(t).err()?.mistake(t, say)),
        },
    ]
}

fn played() -> [Aid; 5] {
    [
        Aid {
            name: "chess game",
            sample: CHESS,
            wrong: "1. e4 e5 2. Ke4",
            suggest: ChessGame::suggest,
            hints: ChessGame::hints,
            mistake: |t, say| {
                let read = ChessGame::parse(t, &ChessLimits::default());
                Some(read.err()?.mistake(t, say))
            },
        },
        Aid {
            name: "chess position",
            sample: "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1",
            wrong: "4k3/9/8/8 w - - 0 1",
            suggest: ChessPosition::suggest,
            hints: ChessPosition::hints,
            mistake: |t, say| Some(ChessPosition::read(t).err()?.mistake(t, say)),
        },
        Aid {
            name: "song",
            sample: SONG,
            wrong: "",
            suggest: |t, caret, say| Song::suggest(t, caret, Naming::English, say),
            hints: Song::writing_hints,
            mistake: |t, _| {
                let error = Song::parse(t, Naming::English).err()?;
                Some(error.mistake(t, ChordMessages::default().fault(&error)))
            },
        },
        Aid {
            name: "tablature",
            sample: TAB,
            wrong: "e|--0--|\nB|--1%-|\n",
            suggest: Tab::suggest,
            hints: Tab::hints,
            mistake: |t, _| {
                let error = Tab::parse(t).err()?;
                Some(error.mistake(t, ChordMessages::default().fault(&error)))
            },
        },
        Aid {
            name: "chord",
            sample: "Dm7/G",
            wrong: "Xyz",
            suggest: |t, caret, say| Chord::suggest(t, caret, Naming::English, say),
            hints: Chord::hints,
            mistake: |t, _| {
                let error = Chord::parse(t, Naming::English).err()?;
                Some(error.mistake(t, ChordMessages::default().fault(&error)))
            },
        },
    ]
}

fn written() -> [Aid; 4] {
    [
        Aid {
            name: "bibliography",
            sample: WORKS,
            wrong: "@book{a, title = {Never closed",
            suggest: Bibliography::suggest,
            hints: Bibliography::hints,
            mistake: |t, say| {
                let read = Bibliography::read(t, &BibliographyLimits::default()).ok()?;
                Some(read.faults.first()?.mistake(t, say))
            },
        },
        Aid {
            name: "citations",
            sample: "See [@knuth, p. 12] and @knuth.",
            wrong: "",
            suggest: |t, caret, say| works(1).suggest_citations(t, caret, say),
            hints: Bibliography::citation_hints,
            mistake: |_, _| None,
        },
        Aid {
            name: "formula",
            sample: r"\frac{a}{b} + \alpha_1",
            wrong: r"\frac{a}{",
            suggest: Formula::suggest,
            hints: Formula::hints,
            mistake: |t, _| {
                let error = Formula::parse(t, MathStyle::default()).err()?;
                Some(error.mistake(MathMessages::default().fault(&error)))
            },
        },
        Aid {
            name: "algorithm",
            sample: ALGORITHM,
            wrong: "\\begin{algorithmic}\n\\IF{$x$}\n\\STATE a\n\\end{algorithmic}",
            suggest: Algorithm::suggest,
            hints: Algorithm::hints,
            mistake: |t, _| {
                let error = Algorithm::parse(t).err()?;
                Some(error.mistake(t, AlgorithmMessages::default().fault(&error)))
            },
        },
    ]
}

/// The notations of `[notations]`: 19 entries, of which three have two kinds of texts.
fn aids() -> Vec<Aid> {
    let mut all = Vec::new();
    all.extend(drawn());
    all.extend(living());
    all.extend(chemical());
    all.extend(played());
    all.extend(written());
    all
}

fn works(count: usize) -> Bibliography {
    let mut all = Bibliography::new();
    for i in 0..count {
        let key = if i == 0 {
            "knuth".to_owned()
        } else {
            format!("work{i}")
        };
        let entry = Entry::new(key, EntryKind::Book).author(Author::new("Donald", "Knuth"));
        all.add(entry.with("title", "Art")).unwrap();
    }
    all
}

fn english(text: &str) -> String {
    text.to_owned()
}

/// Each place between two characters, the end too.
fn places(text: &str) -> Vec<usize> {
    let all = text.char_indices().map(|(at, _)| at);
    all.chain([text.len()]).collect()
}

fn check_options(name: &str, text: &str, caret: usize, options: &[SourceOption]) {
    for option in options {
        let range = &option.replace;
        let at = format!("{name}, caret {caret}, {range:?}, {}", option.label);
        assert!(range.start <= caret && caret <= range.end, "{at}");
        assert!(text.get(range.clone()).is_some(), "{at}");
        assert!(!option.label.trim().is_empty(), "{at}");
    }
}

/// `NTS-001`: at every place of a sample each option replaces a range at the caret, on whole characters.
#[test]
fn nts001_options_stand_at_the_caret() {
    for aid in aids() {
        let mut offered = 0;
        for text in samples(&aid) {
            for caret in places(&text) {
                let options = (aid.suggest)(&text, caret, &english);
                check_options(aid.name, &text, caret, &options);
                offered += options.len();
            }
        }
        assert!(offered > 0, "{} offers nothing", aid.name);
    }
}

/// `NTS-001`: the same where the text has mistakes and letters of several bytes elsewhere.
#[test]
fn nts001_options_of_texts_with_mistakes() {
    for aid in aids() {
        let odd = format!("ä{}ü\n{}", aid.sample, aid.wrong);
        for text in [aid.wrong, odd.as_str()] {
            for caret in places(text) {
                let options = (aid.suggest)(text, caret, &english);
                check_options(aid.name, text, caret, &options);
            }
        }
    }
}

/// `NTS-001`: a mistake far behind the caret does not take the options away.
#[test]
fn nts001_a_mistake_elsewhere_keeps_the_options() {
    for (aid, text) in [
        (&drawn()[0], TIMING),
        (&drawn()[1], FIELDS),
        (&written()[2], r"\fr"),
    ] {
        let caret = if text.len() < 5 {
            text.len()
        } else {
            text.find("\"name").unwrap()
        };
        let right = (aid.suggest)(text, caret, &english);
        let wrong = (aid.suggest)(&format!("{text} }} {{ ("), caret, &english);
        assert!(!right.is_empty() && !wrong.is_empty(), "{}", aid.name);
    }
}

/// `NTS-002`: at least three examples for each notation, with words for each.
#[test]
fn nts002_each_notation_has_a_help() {
    for aid in aids() {
        let hints = (aid.hints)(&english);
        assert!(hints.len() >= 3, "{}: {}", aid.name, hints.len());
        for hint in hints {
            assert!(!hint.write.trim().is_empty(), "{}", aid.name);
            assert!(
                !hint.means.trim().is_empty(),
                "{}: {}",
                aid.name,
                hint.write
            );
        }
    }
}

fn check_mistake(name: &str, text: &str, mistake: &SourceMistake) {
    assert!(!mistake.words.trim().is_empty(), "{name}: {text}");
    if let Some(at) = &mistake.at {
        assert!(text.get(at.clone()).is_some(), "{name}: {at:?} in {text}");
    }
}

/// What can be wrong with a text of Mermaid.
fn problems() -> [DiagramProblem; 5] {
    [
        DiagramProblem::Nothing,
        DiagramProblem::Unsupported,
        DiagramProblem::TooDeep,
        DiagramProblem::TooManyItems,
        DiagramProblem::TooComplex,
    ]
}

/// `NTS-002`: the problems of a diagram and the errors of a song and a scheme are mistakes too, with the line where it is
/// known.
#[test]
fn nts002_diagrams_songs_and_schemes_have_mistakes() {
    let text = "flowchart LR\n  a --> b\n";
    for problem in problems() {
        check_mistake("mermaid", text, &problem.mistake(text, &english));
    }
    let text = "{title: A song}\nwords § here\nlast";
    let error = ChordError::UnknownSign {
        line: 2, sign: '§'
    };
    let mistake = error.mistake(text, ChordMessages::default().fault(&error));
    check_mistake("song", text, &mistake);
    let at = mistake.at.expect("the reader knows the line");
    assert!(
        at.start >= 16 && at.end <= 16 + "words § here\n".len(),
        "{at:?}"
    );
    let Err(error) = Scheme::parse("") else {
        panic!("an empty text is a scheme");
    };
    check_mistake("scheme", "", &error.mistake("", &english));
}

/// `NTS-002`, NJ1.2: each sample is read; a wrong text has a mistake in words. That a protein and a family refuse a control
/// character is a reading: the contract gives no wrong text for them.
#[test]
fn nts002_a_wrong_text_has_a_mistake_in_words() {
    for aid in aids() {
        if !aid.sample.is_empty() {
            let mistake = (aid.mistake)(aid.sample, &english);
            assert!(
                mistake.is_none(),
                "{}: {}",
                aid.name,
                mistake.unwrap().words
            );
        }
        if !aid.wrong.is_empty() {
            let mistake = (aid.mistake)(aid.wrong, &english);
            let mistake = mistake.unwrap_or_else(|| panic!("{} takes a wrong text", aid.name));
            check_mistake(aid.name, aid.wrong, &mistake);
        }
    }
}

/// `NTS-002`: each sample with one sign less and with a wrong sign: each error becomes a mistake at a place of the text.
#[test]
fn nts002_every_error_becomes_a_mistake() {
    for aid in aids() {
        for at in places(aid.sample) {
            let (before, after) = aid.sample.split_at(at);
            let mut chars = after.chars();
            let _ = chars.next();
            for text in [
                format!("{before}{}", chars.as_str()),
                format!("{before}§{}", chars.as_str()),
            ] {
                if let Some(mistake) = (aid.mistake)(&text, &english) {
                    check_mistake(aid.name, &text, &mistake);
                }
            }
        }
    }
}

/// `NTS-002`: a reader that knows the place gives it.
#[test]
fn nts002_a_mistake_has_its_place() {
    let text = "{\n  \"a\": 1,\n  \"b\": ?\n}";
    let error = JsonDocument::parse(text, &JsonLimits::default()).unwrap_err();
    let mistake = error.mistake(text, &english);
    let at = mistake.at.expect("a place");
    assert_eq!(text[..at.start].matches('\n').count(), 2, "{at:?}");

    let error = ChessGame::parse("1. e4 e5 2. Ke4", &ChessLimits::default()).unwrap_err();
    let at = error
        .mistake("1. e4 e5 2. Ke4", &english)
        .at
        .expect("a place");
    // "Ke4" begins at the byte 12.
    assert!(at.start <= 12 && at.end >= 12, "{at:?}");
}

/// What a notation says in English in its options, its help and its mistakes.
fn said() -> BTreeSet<String> {
    let all = RefCell::new(BTreeSet::new());
    let say = |text: &str| {
        all.borrow_mut().insert(text.to_owned());
        text.to_owned()
    };
    for aid in aids() {
        let _ = (aid.hints)(&say);
        for text in samples(&aid) {
            for caret in places(&text) {
                let _ = (aid.suggest)(&text, caret, &say);
                // The text up to here has other mistakes at each place.
                let _ = (aid.mistake)(&text[..caret], &say);
            }
        }
        let _ = (aid.mistake)(aid.wrong, &say);
    }
    for problem in problems() {
        let _ = problem.mistake("flowchart LR\n", &say);
    }
    all.into_inner()
}

/// `NTS-003`: every text has a German one; an application changes it; another stays English.
#[test]
fn nts003_every_text_has_a_german_one() {
    let german = NotationMessages::german();
    let known: BTreeSet<&str> = german.texts().map(|(english, _)| english).collect();
    let said = said();
    assert!(said.len() > 50, "only {} texts", said.len());
    let missing: Vec<&String> = said
        .iter()
        .filter(|t| !known.contains(t.as_str()))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
    let different = said.iter().filter(|t| german.say(t) != **t).count();
    // Names of notations may be the same in both, but not most of the texts.
    assert!(different * 2 > said.len(), "{different} of {}", said.len());

    let first = said.first().unwrap();
    let own = NotationMessages::german().with(first.clone(), "my words");
    assert_eq!(own.say(first), "my words");
    assert_eq!(NotationMessages::english().say(first), *first);
    assert_eq!(
        german.say("a text that nobody knows"),
        "a text that nobody knows"
    );
    let kit = Kit::neutral(false).with_ext(own);
    assert_eq!(kit.ext::<NotationMessages>().say(first), "my words");
}

/// `NTS-003`: the help speaks the language of `say`.
#[test]
fn nts003_the_help_takes_the_words_of_the_application() {
    let german = NotationMessages::german();
    for aid in aids() {
        let means =
            |say: Say| -> Vec<String> { (aid.hints)(say).into_iter().map(|h| h.means).collect() };
        assert_ne!(means(&english), means(&|t| german.say(t)), "{}", aid.name);
    }
}

/// `NTS-004`: with 100,000 bytes there are options, with one more there are none.
#[test]
fn nts004_no_options_for_a_long_text() {
    for aid in aids() {
        let found = samples(&aid).into_iter().find_map(|text| {
            let caret = places(&text).into_iter().find(|c| {
                let options = (aid.suggest)(&text, *c, &english);
                !options.is_empty()
            });
            caret.map(|caret| (text, caret))
        });
        let (sample, caret) = found.expect(aid.name);
        let text = format!("{sample}{}", " ".repeat(100_001 - sample.len()));
        assert!(
            (aid.suggest)(&text, caret, &english).is_empty(),
            "{}",
            aid.name
        );
    }
    let text = format!("{}\\fr", " ".repeat(99_997));
    assert_eq!(text.len(), 100_000);
    assert!(!Formula::suggest(&text, text.len(), &english).is_empty());
}

/// `NTS-004`: deep and broken texts end in options and mistakes.
#[test]
fn nts004_deep_and_broken_texts_end() {
    let texts: Vec<String> = [
        "(", "[", "{", "\\frac{", "@", "\"", "-", "{\"a\":[", "\n", "1. e4 (",
    ]
    .iter()
    .map(|sign| sign.repeat(50_000 / sign.len()))
    .collect();
    for aid in aids() {
        for text in &texts {
            check_options(
                aid.name,
                text,
                text.len(),
                &(aid.suggest)(text, text.len(), &english),
            );
            if let Some(mistake) = (aid.mistake)(text, &english) {
                check_mistake(
                    aid.name,
                    "a deep text",
                    &SourceMistake::anywhere(mistake.words),
                );
            }
        }
    }
}

/// `NTS-005`: an unknown label does not keep the document from being drawn, and its mistake says so.
#[test]
fn nts005_a_mistake_says_that_the_text_is_drawn() {
    let text = "See @thm:nix here.";
    let fault = ReferenceFault::Unknown("thm:nix".to_owned());
    let mistake = fault.mistake(text, &english);
    assert!(mistake.drawn);
    let at = mistake.at.clone().expect("a place");
    assert!(text[at].contains("thm:nix"));
    let error = JsonDocument::parse("{", &JsonLimits::default()).unwrap_err();
    assert!(!error.mistake("{", &english).drawn, "nothing can be drawn");
}

fn names(options: &[SourceOption]) -> BTreeSet<String> {
    options.iter().map(|o| o.insert.trim().to_owned()).collect()
}

/// The moves that the rules allow after these moves of the main line.
fn allowed(text: &str) -> BTreeSet<String> {
    let games = ChessGame::parse(text, &ChessLimits::default()).unwrap();
    let position = games[0].position(*games[0].main_line().last().unwrap());
    position.moves().iter().map(|m| position.san(m)).collect()
}

/// `NTS-006`, NJ2.1: the options are the moves that are allowed at the caret.
#[test]
fn nts006_options_are_the_allowed_moves() {
    let options = names(&ChessGame::suggest("1. ", 3, &english));
    // 16 moves of the pawns and 4 of the knights.
    assert_eq!(options.len(), 20, "{options:?}");
    assert!(options.contains("e4") && options.contains("Nf3"));
    for text in ["1. e4 ", "1. e4 e5 2. Nf3 ", "1. f3 e5 2. g4 Qh4# "] {
        let options = names(&ChessGame::suggest(text, text.len(), &english));
        assert_eq!(options, allowed(text.trim()), "{text}");
    }
    // What stands behind the caret does not count.
    let text = "1. e4 xx yy";
    assert_eq!(
        names(&ChessGame::suggest(text, 6, &english)),
        allowed("1. e4")
    );
    let text = "1. e4 e5 2. N";
    let options = fitting(text, ChessGame::suggest(text, text.len(), &english));
    let knights = ["Na3", "Nc3", "Ne2", "Nf3", "Nh3"].map(str::to_owned);
    assert_eq!(names(&options), BTreeSet::from(knights));
}

/// `NTS-006`: the move at the caret, for an application that shows it on the board.
#[test]
fn nts006_the_move_at_the_caret() {
    let text = "1. e4 e5 2. Nf3 Nc6";
    let limits = ChessLimits::default();
    let games = ChessGame::parse(text, &limits).unwrap();
    for san in ["e4", "e5", "Nf3", "Nc6"] {
        let caret = text.find(san).unwrap() + san.len();
        let place = ChessGame::place_at(text, caret, &limits).expect(san);
        assert_eq!(games[0].san(place), san);
    }
}

/// `NTS-007`: names of works and labels are offered; at most 300 labels.
#[test]
fn nts007_names_of_works_and_labels_are_offered() {
    let offers = |options: &[SourceOption], name: &str| {
        options
            .iter()
            .any(|o| o.label.contains(name) || o.insert.contains(name))
    };
    let text = "See [@";
    let options = works(3).suggest_citations(text, text.len(), &english);
    for key in ["knuth", "work1", "work2"] {
        assert!(offers(&options, key), "{key}");
    }
    let text = "> [!theorem] One {#thm:one}\n> It.\n\n## Two {#sec:two}\n\nSee @";
    let options = References::suggest(text, text.len(), &english);
    assert!(offers(&options, "thm:one") && offers(&options, "sec:two"));
    for (count, offered) in [(300, 300), (301, 300)] {
        let labels: String = (0..count).map(|i| format!("# H {{#s{i}}}\n\n")).collect();
        let text = format!("{labels}See @");
        let options = References::suggest(&text, text.len(), &english);
        let found = options.iter().filter(|o| o.insert.contains('s')).count();
        assert_eq!(found, offered, "{count} labels");
    }
}
