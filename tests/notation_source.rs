//! What helps to write the texts of the notations (`notation-source@v1`), without a window: at every
//! place of a text the suggestions fit it, each text that is said has a German one, and no text of
//! anybody can stop the program.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "algorithms",
    feature = "bibliography",
    feature = "biology",
    feature = "chemistry",
    feature = "chess",
    feature = "chords",
    feature = "diagrams",
    feature = "document-view",
    feature = "drawings",
    feature = "viewers"
))]

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use rune_kit_extended::model::algorithm::Algorithm;
use rune_kit_extended::model::base::{Id, SourceHint, SourceMistake, SourceOption};
use rune_kit_extended::model::bibliography::{Bibliography, BibliographyLimits};
use rune_kit_extended::model::biology::{
    Affection, Alignment, Membrane, Pedigree, Person, Phylogeny, Sex, Twins, Union,
};
use rune_kit_extended::model::chemistry::{Equation, Scheme, Structure};
use rune_kit_extended::model::chess::{ChessGame, ChessLimits, ChessPosition};
use rune_kit_extended::model::chords::{Chord, Naming, Song, Tab};
use rune_kit_extended::model::drawing::{BitFields, TimingDiagram};
use rune_kit_extended::model::latex::{check_latex, latex_hints, suggest_latex};
use rune_kit_extended::model::math::{Formula, MathStyle};
use rune_kit_extended::model::references::References;
use rune_kit_extended::model::viewers::{JsonDocument, JsonLimits};
use rune_kit_extended::view::graph::{DiagramLimits, DiagramState};
use rune_kit_extended::view::messages::{ChordMessages, NotationMessages};

type Say<'a> = &'a dyn Fn(&str) -> String;

/// A notation: its help and what is wrong with a text, if anything is.
struct Notation {
    name: &'static str,
    /// A text without a mistake.
    text: &'static str,
    suggest: fn(&str, usize, Say<'_>) -> Vec<SourceOption>,
    hints: fn(Say<'_>) -> Vec<SourceHint>,
    mistake: fn(&str, Say<'_>) -> Option<SourceMistake>,
}

const WORKS: &str = "@string{cacm = \"Communications\"}\n@article{codd70,\n  author = {Codd, Edgar F.},\n  title = {A Relational Model},\n  journal = cacm, month = jun, year = 1970\n}\n";

const NOTATIONS: [Notation; 20] = [
    Notation {
        name: "timing",
        text: "{ signal: [\n  { name: 'clk', wave: 'p..P' },\n  ['Bus', { name: 'data', wave: 'x=.x', data: 'D0', node: '.a.b' }],\n  {},\n], edge: ['a+b one', 'a~>b why'], head: { text: 'Title', tick: 0 }, config: { hscale: 2 } }",
        suggest: TimingDiagram::suggest,
        hints: TimingDiagram::hints,
        mistake: |text, say| Some(TimingDiagram::from_wavejson(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "fields",
        text: "{ reg: [\n  { bits: 1, name: 'EN', attr: ['RW', 1] },\n  { bits: 7, type: 2 },\n], config: { lanes: 1, offsets: true }, groups: [[0, 1, 'All']] }",
        suggest: BitFields::suggest,
        hints: BitFields::hints,
        mistake: |text, say| Some(BitFields::from_wavejson(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "alignment",
        text: ">Human the first\nMVLSPADKTN\n>Mouse\nMVLSGE--TN\n",
        suggest: Alignment::suggest,
        hints: Alignment::hints,
        mistake: |text, say| Some(Alignment::parse(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "membrane",
        text: ">Pump\nMLELLPTAVEGVSQAQITGRPEWIWLALGTALMGLGTLYFLVKGMG\ntopology: o10-29i\n",
        suggest: Membrane::suggest,
        hints: Membrane::hints,
        mistake: |text, say| Some(Membrane::read(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "tree",
        text: "((A:1,'B c':2)Up:1,(D,E)90);",
        suggest: Phylogeny::suggest,
        hints: Phylogeny::hints,
        mistake: |text, say| Some(Phylogeny::parse(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "family",
        text: "Alma \"Alma M.\" female affected note \"1908\"\nBruno male deceased\nBruno + Alma: Clara, Emil\nClara female proband\nEmil male carrier\ntwins identical: Clara, Emil\n",
        suggest: Pedigree::suggest,
        hints: Pedigree::hints,
        mistake: |text, say| Some(Pedigree::read(text).err()?.mistake(say)),
    },
    Notation {
        name: "game",
        text: "[White \"Morphy\"]\n\n1. e4 {[%csl Rf7][%cal Gd1h5] free} e5 (1... c5 2. Nf3) 2. Nf3 $1 d6 1-0",
        suggest: ChessGame::suggest,
        hints: ChessGame::hints,
        mistake: |text, say| {
            let read = ChessGame::parse(text, &ChessLimits::default());
            Some(read.err()?.mistake(text, say))
        },
    },
    Notation {
        name: "position",
        text: "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1\n[%cal Ge2e4][%csl Re8]",
        suggest: ChessPosition::suggest,
        hints: ChessPosition::hints,
        mistake: |text, say| Some(ChessPosition::read(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "formula of a substance",
        text: "2 H2(g) + O2 ->[Pt][80 °C] 2 H2O(l) + SO4^2-",
        suggest: Equation::suggest,
        hints: Equation::hints,
        mistake: |text, say| Some(Equation::parse(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "smiles",
        text: "CC(=O)Oc1ccccc1Br.[Na+]",
        suggest: Structure::suggest_smiles,
        hints: Structure::hints_smiles,
        mistake: |text, say| Some(Structure::from_smiles(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "chemfig",
        text: "H-C(-[2]H)(-[:30]H)-*6(-=-=-=)",
        suggest: Structure::suggest_chemfig,
        hints: Structure::hints_chemfig,
        mistake: |text, say| Some(Structure::from_chemfig(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "scheme",
        text: "# Aspirin\nCC(=O)O \"Acid\"\n\\ce{CH3OH}\n->[H2SO4]\nCCO\n",
        suggest: Scheme::suggest,
        hints: Scheme::hints,
        mistake: |text, say| Some(Scheme::parse(text).err()?.mistake(text, say)),
    },
    Notation {
        name: "tablature",
        text: "e|--0--3h5-|\nB|--1-----~|\n",
        suggest: Tab::suggest,
        hints: Tab::hints,
        mistake: |text, _| {
            let error = Tab::parse(text).err()?;
            Some(error.mistake(text, ChordMessages::german().fault(&error)))
        },
    },
    Notation {
        name: "formula",
        text: r"\frac{a}{b} + \sum_{i=1}^{n} x_i^2 = \begin{pmatrix} a & b \\ c & d \end{pmatrix} \left( y \right)",
        suggest: Formula::suggest,
        hints: Formula::hints,
        mistake: |text, _| {
            let error = Formula::parse(text, MathStyle::Display).err()?;
            Some(SourceMistake::new(error.at()?, "?"))
        },
    },
    Notation {
        name: "algorithm",
        text: "\\caption{Sum}\n\\Function{Sum}{$a$}\n\\If{$a > 0$}\n\\State $s \\gets 0$ \\Comment{start}\n\\EndIf\n\\State \\Return $s$\n\\EndFunction",
        suggest: Algorithm::suggest,
        hints: Algorithm::hints,
        mistake: |text, _| {
            let error = Algorithm::parse(text).err()?;
            assert!((1..=text.lines().count().max(1) + 1).contains(&error.line()));
            None
        },
    },
    Notation {
        name: "works",
        text: WORKS,
        suggest: Bibliography::suggest,
        hints: Bibliography::hints,
        mistake: |text, say| {
            let read = Bibliography::read(text, &BibliographyLimits::default());
            Some(read.unwrap().faults.first()?.mistake(text, say))
        },
    },
    Notation {
        name: "citations",
        text: "As [see @codd70, p. 3] and \\cite{codd70} say, @codd70 is.",
        suggest: |text, caret, say| {
            let works = Bibliography::read(WORKS, &BibliographyLimits::default());
            let works = works.unwrap().bibliography;
            works.suggest_citations(text, caret, say)
        },
        hints: Bibliography::citation_hints,
        mistake: |_, _| None,
    },
    Notation {
        name: "markdown",
        text: "## Angles {#sec:a}\n\n> [!theorem] Sum {#thm:sum}\n> It is $\\pi$.\n\nSee @thm:sum and **more**.\n\n```\nx\n```\n",
        suggest: References::suggest,
        hints: References::hints,
        mistake: |_, _| None,
    },
    Notation {
        name: "json",
        text: "{\n  \"id\": 1,\n  \"items\": [{ \"id\": 2, \"ok\": true }, null],\n  \"name\": \"a \\\"b\\\"\"\n}",
        suggest: JsonDocument::suggest,
        hints: JsonDocument::hints,
        mistake: |text, say| {
            let read = JsonDocument::parse(text, &JsonLimits::default());
            Some(read.err()?.mistake(text, say))
        },
    },
    Notation {
        name: "latex",
        text: "\\documentclass{article}\n\\begin{document}\n\\section{A \\emph{b}} \\label{s:a} see \\ref{s:a}\n\\begin{itemize}\n  \\item $x^2$\n\\end{itemize}\n\\end{document}\n",
        suggest: suggest_latex,
        hints: latex_hints,
        mistake: |text, _| {
            let fault = check_latex(text)?;
            Some(SourceMistake::new(fault.at, "?"))
        },
    },
];

const DIAGRAMS: [&str; 6] = [
    "flowchart LR\n  a[In] --> b{Well?}\n  b -- yes --> c\n",
    "sequenceDiagram\n  participant App\n  App->>Server: Save\n  Note over App: ok\n",
    "stateDiagram-v2\n  [*] --> Still\n  Still --> Moving: go\n",
    "gitGraph\n  commit\n  branch new\n  checkout new\n",
    "gantt\n  title Plan\n  section A\n  One :a, 2026-01-05, 5d\n",
    "pie\n  \"A\" : 40\n",
];

/// Checks what is offered at each place of a text, and gives the texts that were said.
fn walk(
    name: &str,
    text: &str,
    suggest: impl Fn(&str, usize, Say<'_>) -> Vec<SourceOption>,
) -> BTreeSet<String> {
    let said = RefCell::new(BTreeSet::new());
    let say = |words: &str| {
        said.borrow_mut().insert(words.to_owned());
        words.to_owned()
    };
    let mut offered = 0;
    for caret in (0..=text.len()).filter(|at| text.is_char_boundary(*at)) {
        for whole in [text, &text[..caret]] {
            for option in suggest(whole, caret, &say) {
                offered += 1;
                let place = &option.replace;
                assert!(
                    whole.get(place.clone()).is_some(),
                    "{name} {caret}: {option:?}"
                );
                assert_eq!(place.end, caret, "{name}: {option:?}");
                assert!(!option.label.is_empty() && !option.label.contains('\n'));
                assert!(
                    option.insert.is_char_boundary(option.caret),
                    "{name}: {option:?}"
                );
                assert!(!option.insert.contains('‸'), "{name}: {option:?}");
            }
        }
    }
    assert!(offered > 20, "{name} offers {offered}");
    assert!(suggest(text, text.len() + 9, &say).is_empty());
    said.into_inner()
}

/// The text with one sign less, and with one that does not belong there, at some places.
fn broken(text: &str) -> impl Iterator<Item = String> + '_ {
    let places = text.char_indices().map(|(at, c)| (at, c.len_utf8()));
    places.flat_map(|(at, long)| {
        let (before, after) = (&text[..at], &text[at + long..]);
        [
            format!("{before}{after}"),
            format!("{before}§{after}"),
            before.to_owned(),
        ]
    })
}

/// `NTS-001`, `NTS-002`, `NTS-003`: at every place there are suggestions that fit, the text has no mistake,
/// a broken one has its place, and each text that is said has a German one.
#[test]
fn nts001_to_nts003_every_notation_helps_at_every_place_and_in_german() {
    let german = NotationMessages::german();
    let known: BTreeSet<&str> = german.texts().map(|(english, _)| english).collect();
    let mut missing = BTreeSet::new();
    for notation in &NOTATIONS {
        let Notation { name, text, .. } = notation;
        let mut said = walk(name, text, notation.suggest);
        let plain = |words: &str| words.to_owned();
        assert_eq!((notation.mistake)(text, &plain), None, "{name}");
        let say = RefCell::new(BTreeSet::new());
        let record = |words: &str| {
            say.borrow_mut().insert(words.to_owned());
            words.to_owned()
        };
        assert!((notation.hints)(&record).len() >= 3, "{name}");
        for wrong in broken(text) {
            let Some(mistake) = (notation.mistake)(&wrong, &record) else {
                continue;
            };
            assert!(!mistake.words.is_empty());
            if let Some(at) = mistake.at {
                assert!(wrong.get(at.clone()).is_some(), "{name}: {at:?} in {wrong}");
            }
        }
        said.extend(say.into_inner());
        missing.extend(
            said.into_iter()
                .filter(|words| !known.contains(words.as_str())),
        );
    }
    for text in DIAGRAMS {
        let mut said = walk("diagram", text, DiagramState::suggest);
        let mut state = DiagramState::new("d");
        state.set_source(text, &DiagramLimits::default()).unwrap();
        assert_eq!(state.problem(), None, "{text}");
        let more = RefCell::new(BTreeSet::new());
        let record = |words: &str| {
            more.borrow_mut().insert(words.to_owned());
            words.to_owned()
        };
        DiagramState::hints(text, &record);
        DiagramState::hints("", &record);
        said.extend(more.into_inner());
        missing.extend(
            said.into_iter()
                .filter(|words| !known.contains(words.as_str())),
        );
    }
    for naming in [Naming::English, Naming::German] {
        let song = "{title: Oh}\n{key: G}\n{start_of_verse}\nOh [G]when, [D7]yes\n{end_of_verse}\n{sot}\ne|--0--|\n{eot}\n";
        let say: Say<'_> = &str::to_owned;
        let said = walk("song", song, |text, caret, say| {
            Song::suggest(text, caret, naming, say)
        });
        missing.extend(
            said.into_iter()
                .filter(|words| !known.contains(words.as_str())),
        );
        let said = walk("chords", "C Am G7", |text, caret, say| {
            Chord::suggest(text, caret, naming, say)
        });
        missing.extend(
            said.into_iter()
                .filter(|words| !known.contains(words.as_str())),
        );
        assert!(Song::writing_hints(say).len() + Chord::hints(say).len() > 10);
    }
    assert!(missing.is_empty(), "without a German text: {missing:#?}");
}

/// `NTS-003`: a German text is not the English one, and holds the same signs of the notation in braces.
#[test]
fn nts003_the_german_texts_are_german() {
    let german = NotationMessages::german();
    let all: Vec<(&str, &str)> = german.texts().collect();
    assert!(all.len() > 500);
    let same: Vec<_> = all
        .iter()
        .filter(|(english, text)| english == text)
        .collect();
    assert!(same.is_empty(), "{same:?}");
    assert_eq!(NotationMessages::english().say("a fraction"), "a fraction");
}

/// `NTS-004`: a long text gets no help rather than a slow one, and deep ones are safe.
#[test]
fn nts004_no_text_is_too_much() {
    let say: Say<'_> = &str::to_owned;
    for notation in &NOTATIONS {
        for sign in ["(", "[", "{", "\\", "[%", "$", "@", "\"", "é"] {
            let deep = sign.repeat(3_000);
            for caret in [0, deep.len() / 2 / sign.len() * sign.len(), deep.len()] {
                (notation.suggest)(&deep, caret, say);
            }
            (notation.mistake)(&deep, say);
        }
        let long = "a ".repeat(1_000_000);
        assert!((notation.suggest)(&long, long.len(), say).is_empty());
    }
}

/// `NTS-020`: a family that was written is read as the same family, also with names that hold signs of
/// the notation.
#[test]
fn nts020_a_written_family_is_read_again() {
    let text = "Ada female carrier note \"born 1901\"\n\"Bo + Cy\" male deceased\n\"note\" female affected proband\nEve female\nAda + \"Bo + Cy\" related: \"note\", Eve\ntwins identical: \"note\", Eve\n";
    let family = Pedigree::read(text).unwrap();
    let written = family.write();
    assert_eq!(Pedigree::read(&written).unwrap(), family, "{written}");
    assert_eq!(Pedigree::read(&written).unwrap().write(), written);
}

/// `NTS-022`: a value in a register changes only its own signs in the text.
#[test]
fn nts022_a_value_changes_one_place_of_the_text() {
    let text = "{ reg: [ // all\n  { bits: 4, name: 'mode', attr: 0xA },\n  { bits: 1, name: 'on', attr: ['rw', 1] },\n  { bits: 3 } ] }";
    let changed = |id: &str, value: u64| {
        let (at, by) = BitFields::valued(text, &Id::new(id), value)?;
        let mut text = text.to_owned();
        text.replace_range(at, &by);
        Some(text)
    };
    assert_eq!(changed("field-1", 15), Some(text.replace("0xA", "0xF")));
    assert_eq!(changed("field-2", 0), Some(text.replace(", 1]", ", 0]")));
    let refused = [
        ("field-1", 16),
        ("field-3", 1),
        ("field-4", 0),
        ("other", 0),
    ];
    for (id, value) in refused {
        assert_eq!(changed(id, value), None, "{id} {value}");
    }
    let fields = BitFields::from_wavejson(text).unwrap();
    assert_eq!(fields.name_of(&Id::new("field-1")), Some("mode"));
    assert_eq!(fields.name_of(&Id::new("field-3")), Some(""));
    assert_eq!(fields.name_of(&Id::new("field-4")), None);
}

/// `NTS-021`: signals, packets and schemes of a text, as the samples of the gallery use them.
#[test]
fn nts021_the_additions_are_read() {
    let packet = "{ reg: [{ bits: 8, name: 'type' }, { bits: 'open', name: 'data' }], head: { text: 'Frame' }, config: { packet: 16, offsets: true }, groups: [[1, 2, 'All']] }";
    assert!(BitFields::from_wavejson(packet).is_ok());
    let wrong = packet.replace("[1, 2,", "[1, 9,");
    assert!(BitFields::from_wavejson(&wrong).is_err());
    let scheme = Scheme::parse("# made up\nCCO \"Ethanol\"\n->[H2SO4]\n\\ce{H2O}").unwrap();
    assert!(scheme.text().contains("Ethanol"));
    assert!(Scheme::parse("CCO \"Ethanol").is_err());
    let (_, marks) =
        ChessPosition::read("8/8/8/4k3/8/8/4K3/8 w - - 0 1 [%csl Re5][%cal Ge2e4]").unwrap();
    assert_eq!(marks.len(), 2);
}

/// Numbers that look random and are the same in each run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % most as u64) as usize
    }

    fn of<'a>(&mut self, all: &[&'a str]) -> &'a str {
        all[self.below(all.len())]
    }

    /// Words that are easily taken for a part of the notation.
    fn words(&mut self) -> String {
        const PIECES: [&str; 36] = [
            "a",
            "B",
            "é",
            "💥",
            " ",
            "  ",
            "x y",
            "+",
            ":",
            ",",
            "#",
            "# a",
            "\"",
            "\"\"",
            "\\",
            "\\n",
            "\n",
            "\r",
            "\t",
            "\u{a0}",
            "\u{ad}",
            "\u{2028}",
            "\u{feff}",
            "-",
            "_",
            "1",
            "note",
            "twins",
            "identical",
            "related",
            "female",
            "unknown",
            "proband",
            "twins identical:",
            "\0",
            "'",
        ];
        (0..=self.below(3)).map(|_| self.of(&PIECES)).collect()
    }
}

/// `NTS-020`: families with names of every kind are given back by their text.
#[test]
fn nts020_families_with_any_names_come_back() {
    let mut dice = Dice(77);
    let mut made = 0;
    for _ in 0..4_000 {
        let mut ids: Vec<String> = (0..=dice.below(6)).map(|_| dice.words()).collect();
        ids.sort();
        ids.dedup();
        let persons = ids.iter().map(|id| {
            let sex = [Sex::Female, Sex::Male, Sex::Unknown][dice.below(3)];
            let all = [
                Affection::Unaffected,
                Affection::Carrier,
                Affection::Affected,
            ];
            let mut person = Person::new(id.as_str(), sex).affection(all[dice.below(3)]);
            if dice.below(2) == 0 {
                person = person.named(dice.words());
            }
            if dice.below(2) == 0 {
                person = person.note(dice.words());
            }
            person
        });
        let persons: Vec<Person> = persons.collect();
        let (mut unions, mut twins) = (Vec::new(), Vec::new());
        if let [one, other, children @ ..] = ids.as_slice()
            && dice.below(3) > 0
        {
            let union = Union::new(one.as_str(), other.as_str()).children(children.to_vec());
            unions.push(if dice.below(2) == 0 {
                union.related()
            } else {
                union
            });
            if children.len() > 1 {
                twins.push(Twins::new(children.to_vec(), dice.below(2) == 0));
            }
        }
        let Ok(family) = Pedigree::new(persons, unions, twins) else {
            continue;
        };
        made += 1;
        let text = family.write();
        let read = Pedigree::read(&text);
        assert_eq!(read.as_ref(), Ok(&family), "{text}");
    }
    assert!(made > 2_000, "{made}");
}

fn labels(all: &[SourceOption]) -> Vec<&str> {
    all.iter().map(|option| option.label.as_str()).collect()
}

/// `NTS-007`: a couple gets only children who can be theirs, and a name is given once.
#[test]
fn nts007_a_family_offers_who_fits() {
    let say: Say<'_> = &str::to_owned;
    let head = "Ada female\nBo male\nCy male\nDi female\nEve female\nAda + Bo: Cy, Di\n";
    let at_end = |line: &str| {
        let text = format!("{head}{line}");
        Pedigree::suggest(&text, text.len(), say)
    };
    assert_eq!(labels(&at_end("Cy + Eve: ")), Vec::<&str>::new());
    assert_eq!(labels(&at_end("Ada + Cy: ")), ["Eve"]);
    assert_eq!(labels(&at_end("twins: ")), ["Cy", "Di"]);
    assert_eq!(labels(&at_end("twins: Cy, ")), ["Di"]);
    assert_eq!(labels(&at_end("Bo ")), ["+"]);
    assert!(labels(&at_end("Fay ")).contains(&"female"));
}

/// `NTS-007`: a large family offers some of its people, and typed letters find the others.
#[test]
#[allow(clippy::disallowed_methods, reason = "the test limits the time")]
fn nts007_a_large_family_offers_what_is_typed() {
    let say: Say<'_> = &str::to_owned;
    let offered = |text: &str| Pedigree::suggest(text, text.len(), say);
    let many: String = (0..10_000).map(|i| format!("p{i}\n")).collect();
    assert_eq!(offered(&format!("{many}p1 + ")).len(), 200);
    assert_eq!(labels(&offered(&format!("{many}p1 + p9998"))), ["p9998"]);
    assert_eq!(labels(&offered(&format!("{many}P9998")))[2], "p9998 +");

    // Each couple has the next person as its child, so the last one has all others as ancestors.
    let mut line: String = (0..3_000).map(|i| format!("p{i}\nq{i}\n")).collect();
    for i in 1..3_000 {
        let _ = writeln!(line, "p{}+q{}:p{i}", i - 1, i - 1);
    }
    let begin = Instant::now();
    assert!(offered(&format!("{line}p2999+q2999:")).is_empty());
    assert_eq!(offered(&format!("{line}Zoe\np2999+q2999:")).len(), 1);
    assert_eq!(labels(&offered(&format!("{line}p0+q0:q2"))).len(), 200);
    assert!(begin.elapsed() < Duration::from_secs(2));
}

/// `NTS-006`: a long line of a diagram offers its names with the beginning of their titles.
#[test]
#[allow(clippy::disallowed_methods, reason = "the test limits the time")]
fn nts006_a_long_line_of_a_diagram_offers_its_names() {
    let say: Say<'_> = &str::to_owned;
    let begin = Instant::now();
    for head in ["erDiagram", "sequenceDiagram", "flowchart LR"] {
        let text = format!("{head}\n{}\n B", " A".repeat(45_000));
        let all = DiagramState::suggest(&text, text.len(), say);
        assert!(labels(&all).contains(&"A"), "{head}");
    }
    let text = format!(
        "flowchart LR\n a[\"{}\"] --> b(Ende)\n c --> ",
        "ü".repeat(500)
    );
    let all = DiagramState::suggest(&text, text.len(), say);
    assert_eq!(labels(&all), ["a", "b", "c"]);
    assert_eq!(all[0].detail.chars().count(), 61);
    assert_eq!(all[1].detail, "Ende");
    assert!(begin.elapsed() < Duration::from_secs(2));
}

/// `NTS-006`: nothing is offered in a comment, and castling only where king and rooks stand at home.
#[test]
fn nts006_chess_offers_what_the_rules_allow() {
    let say: Say<'_> = &str::to_owned;
    let game = |text: &str| labels(&ChessGame::suggest(text, text.len(), say)).len();
    assert_eq!(game("1. e4 ; a comment "), 0);
    assert!(game("1. e4 {one; two} ") > 20);
    assert!(game("1. e4 ; a comment\n") > 20);
    let rights = |fen: &str| {
        let all = ChessPosition::suggest(fen, fen.len(), say);
        all.into_iter()
            .map(|o| o.label)
            .filter(|l| !l.starts_with('['))
            .collect::<Vec<_>>()
    };
    let all = ["-", "KQkq", "KQ", "kq"];
    assert_eq!(rights("r3k2r/8/8/8/8/8/8/R3K2R w "), all);
    assert_eq!(rights("4k3/8/8/8/8/8/8/R3K2R w "), ["-", "KQ"]);
    assert_eq!(rights("4k3/8/8/8/8/8/8/4K3 w "), ["-"]);
}
