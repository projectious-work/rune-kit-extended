//! What the tests of several contracts share. It knows names of the public interface only.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Debug;
use std::ops::Range;

use rune_kit_extended::model::base::{Id, SourceHint, SourceOption};
use rune_kit_extended::model::drawing::{
    Automaton, Chain, Circuit, CommutativeDiagram, Drawing, EntityDiagram, FeynmanDiagram, Figure,
    Logic, Mark, Mindmap, NotationError, Part, PetriNet, Picture, Proof, QuantumCircuit, Sets,
    Sketch, Spacing, Tikz, Type,
};
use rune_kit_extended::view::messages::DrawingMessages;

pub type Say<'a> = &'a dyn Fn(&str) -> String;

/// What `[model_drawing]` of `diagram-texts@v1` and `figure-texts@v1` gives each kind of drawing.
pub trait Notation: Picture + PartialEq + Debug + Sized {
    fn read(text: &str) -> Result<Self, NotationError>;
    fn text(&self) -> String;
    fn offers(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption>;
    fn help(say: Say<'_>) -> Vec<SourceHint>;
}

macro_rules! notations {
    ($($kind:ty),*) => {$(
        impl Notation for $kind {
            fn read(text: &str) -> Result<Self, NotationError> {
                Self::parse(text)
            }
            fn text(&self) -> String {
                self.write()
            }
            fn offers(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
                Self::suggest(text, caret, say)
            }
            fn help(say: Say<'_>) -> Vec<SourceHint> {
                Self::hints(say)
            }
        }
    )*};
}

notations!(
    Automaton,
    PetriNet,
    Mindmap,
    EntityDiagram,
    Chain,
    Proof,
    CommutativeDiagram,
    Circuit,
    Logic,
    FeynmanDiagram,
    QuantumCircuit,
    Figure,
    Sets
);

/// The code is its own text.
impl Notation for Tikz {
    fn read(text: &str) -> Result<Self, NotationError> {
        Self::parse(text)
    }
    fn text(&self) -> String {
        Self::text(self).to_owned()
    }
    fn offers(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        Self::suggest(text, caret, say)
    }
    fn help(say: Say<'_>) -> Vec<SourceHint> {
        Self::hints(say)
    }
}

pub fn id(name: &str) -> Id {
    Id::new(name)
}

pub fn english(words: &str) -> String {
    words.to_owned()
}

/// The drawing with letters that are 7 points wide and 16 points high.
pub fn draw(picture: &impl Picture) -> Drawing {
    let width = |words: &str| f32::from(u16::try_from(words.chars().count()).unwrap()) * 7.0;
    let measure = |words: &str, _: Type| [width(words), 16.0];
    let formula = |words: &str, _: Type| [width(words), 12.0, 4.0];
    let number = |value: f64, decimals: usize| format!("{value:.decimals$}");
    let mut pen = Sketch::new(&measure, &number, Spacing::default()).formulas(&formula);
    picture.sketch(&mut pen);
    pen.finish()
}

/// Two pictures are the same drawing if all that is drawn and said is the same.
pub fn assert_same(one: &impl Picture, other: &impl Picture, why: &str) {
    let (one, other) = (draw(one), draw(other));
    assert!(!one.parts().is_empty(), "nothing is drawn: {why}");
    assert_eq!(one.parts(), other.parts(), "{why}");
    assert_eq!(one.marks(), other.marks(), "{why}");
    assert_eq!(one.summary(), other.summary(), "{why}");
}

/// The text of a picture is read as the same drawing again.
pub fn assert_written_again<N: Notation>(picture: &N) -> String {
    let text = picture.text();
    let again = N::read(&text).unwrap_or_else(|e| panic!("{e:?} in\n{text}"));
    assert_same(picture, &again, &text);
    text
}

pub fn read<N: Notation>(text: &str) -> N {
    N::read(text).unwrap_or_else(|e| panic!("{e:?} in\n{text}"))
}

/// The text is refused, with words, at a place that touches `wrong`, which stands in it once.
pub fn assert_refused_at<N: Notation>(text: &str, wrong: &str) {
    let error = N::read(text).expect_err(text);
    assert_eq!(text.matches(wrong).count(), 1, "{wrong} in {text}");
    let start = text.find(wrong).unwrap();
    let end = start + wrong.len();
    assert!(
        error.at.start <= end && error.at.end >= start,
        "{error:?} is not at {wrong:?} ({start}..{end}) in\n{text}"
    );
    assert!(!error.words.trim().is_empty(), "{text}");
}

pub fn part<'a>(drawing: &'a Drawing, name: &str) -> &'a Part {
    let all = drawing.parts();
    let found = all.iter().find(|p| p.id.as_str() == name);
    found
        .or_else(|| all.iter().find(|p| p.name == name))
        .unwrap_or_else(|| panic!("{name} in {all:#?}"))
}

/// The middle of a part.
pub fn middle(drawing: &Drawing, name: &str) -> [f32; 2] {
    let [x, y, w, h] = part(drawing, name).area.bounds();
    [x + w / 2.0, y + h / 2.0]
}

pub fn near(one: f32, other: f32) -> bool {
    (one - other).abs() < 0.5
}

pub fn formulas(drawing: &Drawing) -> Vec<&str> {
    let all = drawing.marks().iter();
    all.filter_map(|mark| match mark {
        Mark::Formula { words, .. } => Some(words.as_str()),
        _ => None,
    })
    .collect()
}

pub fn texts(drawing: &Drawing) -> Vec<&str> {
    let all = drawing.marks().iter();
    all.filter_map(|mark| match mark {
        Mark::Text { words, .. } => Some(words.as_str()),
        _ => None,
    })
    .collect()
}

/// The text after a change, which has to keep to the borders of letters.
pub fn changed(text: &str, change: &(Range<usize>, String)) -> String {
    let mut out = text.to_owned();
    out.replace_range(change.0.clone(), &change.1);
    out
}

/// The lines that are not in both texts, of the first and of the second one.
pub fn other_lines<'a>(before: &'a str, after: &'a str) -> [Vec<&'a str>; 2] {
    let not_in = |one: &'a str, other: &str| {
        let other: Vec<&str> = other.lines().collect();
        one.lines().filter(|line| !other.contains(line)).collect()
    };
    [not_in(before, after), not_in(after, before)]
}

// --- Options and help ---

/// What is offered at the end of `text`.
pub fn offered<N: Notation>(text: &str) -> Vec<SourceOption> {
    N::offers(text, text.len(), &english)
}

/// The first word of what an option puts in, or of its name.
pub fn is_for(option: &SourceOption, word: &str) -> bool {
    let first = |text: &str| {
        let text = text.trim_start();
        let rest = text.strip_prefix(word)?;
        let next = rest.chars().next();
        next.is_none_or(|sign| !sign.is_alphanumeric() && sign != '_' && sign != '-')
            .then_some(())
    };
    first(&option.insert).is_some() || first(&option.label).is_some()
}

#[track_caller]
pub fn assert_offers<N: Notation>(text: &str, words: &[&str], not: &[&str]) {
    let all = offered::<N>(text);
    for word in words {
        assert!(
            all.iter().any(|o| is_for(o, word)),
            "{word} at the end of\n{text}\nin {all:#?}"
        );
    }
    for word in not {
        assert!(
            !all.iter().any(|o| is_for(o, word)),
            "{word} at the end of\n{text}\nin {all:#?}"
        );
    }
}

/// Takes each option at each place of the text. None may be a mistake itself.
pub fn assert_options_can_stand<N: Notation>(text: &str) {
    N::read(text).unwrap_or_else(|e| panic!("{e:?} in\n{text}"));
    let places = text.char_indices().map(|(at, _)| at).chain([text.len()]);
    let mut taken = 0;
    for caret in places {
        for option in N::offers(text, caret, &english) {
            let with = changed(text, &(option.replace.clone(), option.insert.clone()));
            let word = option.replace.start..option.replace.start + option.insert.trim_end().len();
            if let Err(error) = N::read(&with) {
                let missing = error.at.is_empty() || with[error.at.clone()].trim().len() <= 1;
                let apart = error.at.end <= word.start || error.at.start >= word.end;
                assert!(
                    missing || apart,
                    "{error:?} in {option:?} at {caret} of\n{with}"
                );
            }
            taken += 1;
        }
    }
    assert!(taken > 0, "nothing is offered in\n{text}");
}

/// Reads an example. Names that it takes from other lines are given with a line of `gives`, where
/// `@` is the name; a line of `around`, where `@` is its first word, can stand with it.
pub fn is_readable<N: Notation>(example: &str, gives: &[&str], around: &[&str]) -> bool {
    fn with<N: Notation>(text: &str, gives: &[&str], deep: usize) -> bool {
        let Err(error) = N::read(text) else {
            return true;
        };
        let name = text.get(error.at).unwrap_or("");
        let name = name.trim().trim_start_matches('!');
        let name = name.split([',', ' ', ':']).next().unwrap_or("");
        if deep == 0 || name.is_empty() {
            return false;
        }
        let mut lines = gives.iter().map(|line| line.replace('@', name));
        lines.any(|line| {
            !text.lines().any(|l| l == line)
                && with::<N>(&format!("{line}\n{text}"), gives, deep - 1)
        })
    }
    let first = example.split([' ', '\n']).next().unwrap_or("");
    let around = around.iter().map(|line| line.replace('@', first));
    let mut all = around.map(|lines| format!("{lines}\n{example}"));
    with::<N>(example, gives, 4) || all.any(|text| with::<N>(&text, gives, 4))
}

pub fn assert_help_is_readable<N: Notation>(least: usize, gives: &[&str], around: &[&str]) {
    let help = N::help(&english);
    assert!(help.len() >= least, "{help:#?}");
    for line in help {
        let example = line.insert.as_deref().unwrap_or(&line.write);
        assert!(!line.means.trim().is_empty(), "{line:?}");
        assert!(
            is_readable::<N>(example, gives, around),
            "{line:?}: {:?}",
            N::read(example)
        );
    }
}

/// Whether a line of the help shows this word.
pub fn help_shows<N: Notation>(word: &str) -> bool {
    let shows = |text: &str| {
        text.split(|sign: char| !sign.is_alphanumeric() && sign != '-')
            .any(|part| part == word)
            || (!word.chars().all(char::is_alphanumeric) && text.contains(word))
    };
    let all = N::help(&english);
    all.iter()
        .any(|line| shows(&line.write) || line.insert.as_deref().is_some_and(shows))
}

/// Every word that goes through the function of the application is there in German.
pub fn assert_german(use_all: impl FnOnce(Say<'_>)) {
    let german = DrawingMessages::german();
    let known: BTreeSet<&str> = german.texts().map(|(english, _)| english).collect();
    let seen = RefCell::new(BTreeSet::new());
    use_all(&|words| {
        seen.borrow_mut().insert(words.to_owned());
        format!("<{words}>")
    });
    let seen = seen.into_inner();
    assert!(!seen.is_empty());
    let missing: Vec<&String> = seen
        .iter()
        .filter(|w| !known.contains(w.as_str()))
        .collect();
    assert!(missing.is_empty(), "no German for {missing:#?}");
}

/// Options, help and mistakes of a kind: their words go through the function, and are all there in German.
pub fn assert_all_german<N: Notation>(good: &str, wrong: &[&str]) {
    assert_german(|say| {
        for caret in good.char_indices().map(|(at, _)| at).chain([good.len()]) {
            for option in N::offers(good, caret, say) {
                let detail = &option.detail;
                assert!(detail.is_empty() || detail.contains('<'), "{option:?}");
            }
        }
        for line in N::help(say) {
            assert!(line.means.contains('<'), "{line:?}");
        }
        for text in wrong {
            let error = N::read(text).expect_err(text);
            let mistake = error.mistake(say);
            assert!(mistake.words.contains('<'), "{mistake:?}");
        }
    });
}

/// Nothing is offered above `MOST_AIDED`, and something up to it. The text stands behind a long remark.
pub fn assert_aid_ends<N: Notation>(text: &str) {
    use rune_kit_extended::model::base::MOST_AIDED;
    let with = |length: usize| {
        let remark = "x".repeat(length - text.len() - 3);
        format!("# {remark}\n{text}")
    };
    let most = with(MOST_AIDED);
    assert_eq!(most.len(), MOST_AIDED);
    assert!(!offered::<N>(&most).is_empty());
    assert!(offered::<N>(&with(MOST_AIDED + 1)).is_empty());
}

/// A text as long as `MOST_NOTATION_BYTES` is read, one byte more is refused.
pub fn assert_length_ends<N: Notation>(text: &str) {
    use rune_kit_extended::model::drawing::MOST_NOTATION_BYTES;
    assert_eq!(MOST_NOTATION_BYTES, 200_000);
    let with = |length: usize| format!("# {}\n{text}", "x".repeat(length - text.len() - 3));
    read::<N>(&with(MOST_NOTATION_BYTES));
    assert!(N::read(&with(MOST_NOTATION_BYTES + 1)).is_err());
}

/// Broken forms of a text. None may stop the program, whatever is offered or refused.
pub fn assert_survives<N: Notation>(text: &str) {
    let signs = [
        "\"",
        "\\",
        "{",
        "}",
        "$",
        "->",
        ",",
        "\u{0}",
        "é",
        "#",
        ":",
        "-",
        "9".repeat(40).as_str(),
    ]
    .map(str::to_owned);
    for (at, _) in text.char_indices() {
        let mut all = vec![text[..at].to_owned(), text[at..].to_owned()];
        all.extend(
            signs
                .iter()
                .map(|sign| format!("{}{sign}{}", &text[..at], &text[at..])),
        );
        for broken in all {
            if let Err(error) = N::read(&broken) {
                assert!(
                    broken.get(error.at.clone()).is_some(),
                    "{error:?} in\n{broken}"
                );
                assert!(!error.words.is_empty());
            }
            let _ = N::offers(&broken, at.min(broken.len()), &english);
        }
    }
}
