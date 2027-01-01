//! A family as text: a line for each person, each couple and each pair of twins (`notation-source`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::ops::Range;

use super::{Affection, NotationError, Pedigree, Person, Sex, Twins, Union};
use crate::model::base::aid::{Aid, Entry, Say, hints, short};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

/// The most bytes of the text of a family.
const TEXT: usize = 200_000;
/// The most names that are offered at once.
const MOST: usize = 200;

const PERSON: [Entry; 9] = [
    ("female", "a circle", "female"),
    ("male", "a square", "male"),
    ("unknown", "a diamond, as nothing is said", "unknown"),
    ("affected", "has the condition", "affected"),
    ("carrier", "can pass the condition on", "carrier"),
    (
        "unclear",
        "nobody knows whether the condition is there",
        "unclear",
    ),
    ("deceased", "has died", "deceased"),
    ("proband", "the study began with this person", "proband"),
    ("note", "a second line, such as a year", "note \"‸\""),
];

/// Why the text of a family cannot be read. The text itself is not part of the error.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{words} (at byte {})", at.start)]
pub struct FamilyError {
    /// The bytes that it is about. An empty range is a place where something is missing.
    pub at: Range<usize>,
    /// What is wrong, in English.
    pub words: &'static str,
}

impl FamilyError {
    fn new(at: &Range<usize>, words: &'static str) -> FamilyError {
        FamilyError {
            at: at.clone(),
            words,
        }
    }

    /// The error for an editor. `say` gives the words in the language of the user.
    pub fn mistake(&self, say: Say<'_>) -> SourceMistake {
        SourceMistake::new(self.at.clone(), say(self.words))
    }
}

/// A word of a line, without its quotes.
#[derive(Clone, Debug, PartialEq)]
struct Word {
    text: String,
    quoted: bool,
    at: Range<usize>,
}

impl Word {
    fn is(&self, sign: &str) -> bool {
        !self.quoted && self.text == sign
    }
}

/// Whether a letter ends a word without quotes.
fn ends(c: char) -> bool {
    c.is_whitespace() || matches!(c, '"' | '+' | ':' | ',' | '#')
}

/// The words of a line that begins at the byte `from`.
fn words(line: &str, from: usize) -> Result<Vec<Word>, FamilyError> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = line[at..].chars().next() {
        let begin = at;
        let mut text = String::new();
        match c {
            c if c.is_whitespace() => {
                at += c.len_utf8();
                continue;
            }
            '#' => break,
            '"' => {
                let mut letters = line[at + 1..].char_indices();
                let end = loop {
                    match letters.next() {
                        Some((end, '"')) => break Some(end),
                        Some((_, '\\')) => {
                            let sign = letters.next().map(|(_, c)| c);
                            text.extend(sign.map(|c| if c == 'n' { '\n' } else { c }));
                        }
                        Some((_, c)) => text.push(c),
                        None => break None,
                    }
                };
                let open = from + begin..from + line.trim_end().len();
                let end = end.ok_or(FamilyError::new(&open, "Nothing closes this quote."))?;
                at += end + 2;
            }
            '+' | ':' | ',' => {
                at += 1;
                text.push(c);
            }
            _ => {
                at += line[at..].find(ends).unwrap_or(line.len() - at);
                line[begin..at].clone_into(&mut text);
            }
        }
        out.push(Word {
            text,
            quoted: c == '"',
            at: from + begin..from + at,
        });
    }
    Ok(out)
}

/// A name as it is written.
fn written(name: &str) -> String {
    let sign = PERSON.iter().any(|(word, ..)| *word == name) || name == "twins";
    if !name.is_empty() && !name.contains(ends) && !sign {
        return name.to_owned();
    }
    quotes(name)
}

/// A text in quotes, which stands in one line.
fn quotes(text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", text.replace('\n', "\\n"))
}

/// Names with a comma between them.
fn list(words: &[Word], end: &Range<usize>) -> Result<Vec<Word>, FamilyError> {
    let mut out = Vec::new();
    for (at, word) in words.iter().enumerate() {
        if word.is(",") == (at % 2 == 0) || word.is(":") || word.is("+") {
            return Err(FamilyError::new(
                &word.at,
                "Write names with a comma between them.",
            ));
        }
        if at % 2 == 0 {
            out.push(word.clone());
        }
    }
    if words.len().is_multiple_of(2) {
        return Err(FamilyError::new(end, "A name is missing here."));
    }
    Ok(out)
}

/// What the lines say, with the place of each name that is used.
#[derive(Default)]
struct Family {
    persons: Vec<Person>,
    places: BTreeMap<String, Range<usize>>,
    unions: Vec<Union>,
    twins: Vec<Twins>,
    used: Vec<Word>,
    children: BTreeSet<String>,
    /// The line of each pair of twins.
    pairs: Vec<Range<usize>>,
}

impl Family {
    fn line(&mut self, words: &[Word], whole: &Range<usize>) -> Result<(), FamilyError> {
        let end = whole.end..whole.end;
        if words[0].is("twins") {
            let identical = words.get(1).is_some_and(|w| w.is("identical"));
            let from = 1 + usize::from(identical);
            colon(words.get(from), &end)?;
            let names = list(&words[from + 1..], &end)?;
            let ids = names.iter().map(|w| w.text.clone());
            self.twins.push(Twins::new(ids, identical));
            self.pairs.push(whole.clone());
            self.used.extend(names);
            return Ok(());
        }
        if words.get(1).is_some_and(|w| w.is("+")) {
            let other = words.get(2);
            let other = other.ok_or(FamilyError::new(&end, "A name is missing here."))?;
            if other.text == words[0].text {
                let words = "A couple has two different persons.";
                return Err(FamilyError::new(&other.at, words));
            }
            let mut couple = Union::new(words[0].text.clone(), other.text.clone());
            let mut from = 3;
            if words.get(3).is_some_and(|w| w.is("related")) {
                couple = couple.related();
                from = 4;
            }
            if words.len() > from {
                colon(words.get(from), &end)?;
                let names = list(&words[from + 1..], &end)?;
                for name in &names {
                    if !self.children.insert(name.text.clone()) {
                        let words = "This person has parents already.";
                        return Err(FamilyError::new(&name.at, words));
                    }
                }
                couple = couple.children(names.iter().map(|w| w.text.clone()));
                self.used.extend(names);
            }
            self.used.extend([words[0].clone(), other.clone()]);
            self.unions.push(couple);
            return Ok(());
        }
        self.person(words, &end)
    }

    fn person(&mut self, words: &[Word], end: &Range<usize>) -> Result<(), FamilyError> {
        let own = &words[0];
        if !own.quoted && matches!(own.text.as_str(), "+" | ":" | ",") {
            return Err(FamilyError::new(&own.at, "A name is missing here."));
        }
        let mut person = Person::new(own.text.clone(), Sex::Unknown);
        let mut rest = words[1..].iter();
        while let Some(word) = rest.next() {
            if word.quoted {
                person = person.named(&word.text);
                continue;
            }
            person = match word.text.as_str() {
                "female" => person.with_sex(Sex::Female),
                "male" => person.with_sex(Sex::Male),
                "unknown" => person.with_sex(Sex::Unknown),
                "affected" => person.affection(Affection::Affected),
                "carrier" => person.affection(Affection::Carrier),
                "unclear" => person.affection(Affection::Unknown),
                "deceased" => person.deceased(),
                "proband" => person.proband(),
                "note" => {
                    let note = rest.next().filter(|w| w.quoted);
                    let missing = FamilyError::new(end, "Write the note in quotes.");
                    person.note(&note.ok_or(missing)?.text)
                }
                _ => {
                    let words = "This word is not known here.";
                    return Err(FamilyError::new(&word.at, words));
                }
            };
        }
        if self
            .places
            .insert(own.text.clone(), own.at.clone())
            .is_some()
        {
            return Err(FamilyError::new(&own.at, "This name is there already."));
        }
        self.persons.push(person);
        Ok(())
    }

    fn done(self) -> Result<Pedigree, FamilyError> {
        let unknown = self
            .used
            .iter()
            .find(|w| !self.places.contains_key(&w.text));
        if let Some(word) = unknown {
            let words = "Nobody has this name. Give the person a line of their own.";
            return Err(FamilyError::new(&word.at, words));
        }
        let ids: Vec<String> = self.persons.iter().map(|p| p.id().to_owned()).collect();
        let pairs = self.pairs;
        Pedigree::new(self.persons, self.unions, self.twins).map_err(|error| {
            let none = 0..0;
            let (at, words) = match error {
                NotationError::Empty => (&none, "Write a person, such as: Alma female"),
                NotationError::Cycle { index } => {
                    let at = ids.get(index).and_then(|id| self.places.get(id));
                    (
                        at.unwrap_or(&none),
                        "This person would be their own ancestor.",
                    )
                }
                // The names, the couples and the children were checked before.
                NotationError::Duplicate { index } => (
                    pairs.get(index).unwrap_or(&none),
                    "Somebody is a twin twice.",
                ),
                NotationError::Unknown { index } => (
                    pairs.get(index).unwrap_or(&none),
                    "Twins are two or more children of one couple.",
                ),
                _ => (&none, "This is too much to draw."),
            };
            FamilyError::new(at, words)
        })
    }
}

fn colon(word: Option<&Word>, end: &Range<usize>) -> Result<(), FamilyError> {
    match word {
        Some(word) if word.is(":") => Ok(()),
        word => {
            let at = word.map_or(end, |w| &w.at);
            Err(FamilyError::new(at, "A colon is missing before the names."))
        }
    }
}

/// Who is there already, apart from the line of the caret.
#[derive(Default)]
struct Others {
    people: Vec<String>,
    /// The parents of each child.
    parents: BTreeMap<String, [String; 2]>,
}

impl Others {
    /// Reads the lines of `text` but the one that begins at `own`; lines with a mistake are left out.
    fn read(text: &str, own: usize) -> Others {
        let mut others = Others::default();
        let mut seen = BTreeSet::new();
        let mut start = 0;
        for line in text.split_inclusive('\n') {
            let words = words(line, start).unwrap_or_default();
            let here = start == own;
            start += line.len();
            let Some(first) = words.first().filter(|w| !here && !w.is("twins")) else {
                continue;
            };
            if !words.get(1).is_some_and(|w| w.is("+")) {
                if seen.insert(first.text.clone()) {
                    others.people.push(first.text.clone());
                }
                continue;
            }
            let Some(other) = words.get(2) else { continue };
            for child in words.iter().skip_while(|w| !w.is(":")).skip(1) {
                if !child.is(",") {
                    let parents = [first.text.clone(), other.text.clone()];
                    others.parents.insert(child.text.clone(), parents);
                }
            }
        }
        others
    }

    /// The couple with all ancestors of both.
    fn ancestors<'a>(&'a self, couple: [&'a str; 2]) -> BTreeSet<&'a str> {
        let mut seen = BTreeSet::new();
        let mut open: Vec<&str> = couple.into();
        while let Some(one) = open.pop() {
            if seen.insert(one) {
                let parents = self.parents.get(one).into_iter().flatten();
                open.extend(parents.map(String::as_str));
            }
        }
        seen
    }

    /// Whether `name` can be a twin beside `twin`: a child of the same couple.
    fn is_twin(&self, name: &str, twin: Option<&Word>) -> bool {
        let Some(own) = self.parents.get(name) else {
            return false;
        };
        twin.is_none_or(|twin| self.parents.get(&twin.text) == Some(own))
    }
}

/// What can stand behind the first name of a line; `before` are the words up to the caret.
fn person(aid: &mut Aid<'_>, before: &[Word], typed: &Range<usize>, people: &[String]) {
    if people.contains(&before[0].text) {
        if before.len() == 1 {
            apart(aid, typed, "+", "a couple with", "+ ");
        }
        return;
    }
    let free = PERSON
        .iter()
        .filter(|(word, ..)| !before.iter().any(|w| w.is(word)));
    let free: Vec<Entry> = free.copied().collect();
    if before.last().is_some_and(|w| w.is("note")) {
        aid.all_apart(typed, &[("\"…\"", "the words of the note", "\"‸\"")]);
        return;
    }
    if before.len() == 1 && typed.is_empty() {
        apart(aid, typed, "+", "a couple with", "+ ");
    }
    aid.all_apart(typed, &free);
}

impl Pedigree {
    /// Reads a family from a text with one line for each person, couple and pair of twins:
    ///
    /// ```
    /// use rune_kit_extended::model::biology::Pedigree;
    ///
    /// let text = "\
    /// Alma female carrier deceased note \"1912 to 1990\"
    /// Bruno male
    /// Clara \"Clara M.\" female affected proband
    /// Dora female
    /// Bruno + Alma: Clara, Dora
    /// twins identical: Clara, Dora
    /// ";
    /// let family = Pedigree::read(text)?;
    /// assert_eq!(family.parents(2), Some([1, 0]));
    /// assert_eq!(Pedigree::read(&family.write())?, family);
    /// # Ok::<(), rune_kit_extended::model::biology::FamilyError>(())
    /// ```
    ///
    /// `#` begins a comment. A name with other letters than those of a word stands in quotes.
    ///
    /// # Errors
    ///
    /// A [`FamilyError`] with the place and the cause.
    pub fn read(text: &str) -> Result<Pedigree, FamilyError> {
        if text.len() > TEXT {
            let end = text.len()..text.len();
            return Err(FamilyError::new(&end, "This text is too long."));
        }
        let mut family = Family::default();
        let mut from = 0;
        for line in text.split_inclusive('\n') {
            let words = words(line, from)?;
            if !words.is_empty() {
                family.line(&words, &(from..from + line.trim_end().len()))?;
            }
            from += line.len();
        }
        family.done()
    }

    /// The family as a text for [`Pedigree::read`].
    pub fn write(&self) -> String {
        let mut out = String::new();
        let id = |at: usize| written(self.persons()[at].id());
        for person in self.persons() {
            out.push_str(&written(person.id()));
            if person.name() != super::name_of(person.id()) {
                let _ = write!(out, " {}", quotes(person.name()));
            }
            out.push_str(match person.sex() {
                Sex::Female => " female",
                Sex::Male => " male",
                Sex::Unknown => " unknown",
            });
            out.push_str(match person.condition() {
                Affection::Unaffected => "",
                Affection::Carrier => " carrier",
                Affection::Affected => " affected",
                Affection::Unknown => " unclear",
            });
            if person.is_deceased() {
                out.push_str(" deceased");
            }
            if person.is_proband() {
                out.push_str(" proband");
            }
            if let Some(note) = person.second_line() {
                let _ = write!(out, " note {}", quotes(note));
            }
            out.push('\n');
        }
        out.push('\n');
        let names = |ids: &[usize]| ids.iter().map(|at| id(*at)).collect::<Vec<_>>().join(", ");
        for ([one, other], children, related) in self.couples() {
            let _ = write!(out, "{} + {}", id(one), id(other));
            if related {
                out.push_str(" related");
            }
            if !children.is_empty() {
                let _ = write!(out, ": {}", names(children));
            }
            out.push('\n');
        }
        for (ids, identical) in self.twins() {
            out.push_str(if identical {
                "twins identical: "
            } else {
                "twins: "
            });
            out.push_str(&names(ids));
            out.push('\n');
        }
        out
    }

    /// What can stand at the byte `caret` of a text for [`Pedigree::read`], which may have mistakes
    /// elsewhere. `say` gives the details in the language of the user.
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let from = aid.before.len() - aid.line().len();
        // Within quotes there is free text.
        let Ok(mut before) = words(aid.line(), from) else {
            return Vec::new();
        };
        let last = before.last().map_or(from, |w| w.at.end);
        if aid.before[last..].contains('#') {
            return Vec::new();
        }
        let typed = before.pop_if(|w| {
            !w.quoted && w.at.end == caret && !matches!(w.text.as_str(), "+" | ":" | ",")
        });
        let typed = typed.map_or(aid.here(), |w| w.at);
        let others = Others::read(text, from);
        let people = &others.people;
        let begun = aid.before[typed.clone()].to_lowercase();
        let begun = |name: &&String| short(name).to_lowercase().contains(&begun);
        let Some(first) = before.first() else {
            if typed.is_empty() {
                aid.add(&typed, "name female", "a new person", "‸ female");
            } else {
                aid.add(&aid.here(), "female", "a new person", " female");
                aid.add(&aid.here(), "male", "a new person", " male");
            }
            if people.len() > 1 {
                for name in people.iter().filter(begun).take(MOST) {
                    let insert = format!("{} + ", written(name));
                    let label = format!("{} +", short(name));
                    aid.add(&typed, &label, "a couple", &insert);
                }
                aid.add(&typed, "twins", "children born together", "twins: ");
                aid.add(
                    &typed,
                    "twins identical",
                    "twins from one cell",
                    "twins identical: ",
                );
            }
            return aid.done();
        };
        let twins = first.is("twins");
        let couple = before.get(1).is_some_and(|w| w.is("+"));
        if !twins && !couple {
            person(&mut aid, &before, &typed, people);
            return aid.done();
        }
        let last = before.last();
        let wants = last.is_none_or(|w| w.is("+") || w.is(":") || w.is(","));
        let names = before.iter().skip_while(|w| !w.is(":")).nth(1);
        let children = before.iter().any(|w| w.is(":"));
        if wants {
            let used: BTreeSet<&str> = before.iter().map(|w| w.text.as_str()).collect();
            // A child has no parents yet and is no ancestor of the couple.
            let older = before.get(2).filter(|_| children && !twins);
            let older = older.map(|other| others.ancestors([&first.text, &other.text]));
            let fits = |name: &&String| {
                let name = name.as_str();
                let child = older.as_ref().is_none_or(|older| {
                    !older.contains(name) && !others.parents.contains_key(name)
                });
                !used.contains(name) && child && (!twins || others.is_twin(name, names))
            };
            for name in people.iter().filter(fits).filter(begun).take(MOST) {
                apart(&mut aid, &typed, &short(name), "a person", &written(name));
            }
            return aid.done();
        }
        let here = aid.here();
        if children {
            aid.add(&here, ",", "a further child", ", ");
        } else {
            aid.add(&here, ":", "their children", ": ");
            if twins {
                apart(
                    &mut aid,
                    &typed,
                    "identical",
                    "twins from one cell",
                    "identical: ",
                );
            } else {
                apart(
                    &mut aid,
                    &typed,
                    "related",
                    "both have the same ancestors",
                    "related: ",
                );
            }
        }
        aid.done()
    }

    /// How a text for [`Pedigree::read`] is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 6] = [
            ("Alma female", "a person; or male, or unknown"),
            (
                "Lina female affected proband",
                "has the condition, and the study began here; or carrier, or unclear",
            ),
            (
                "Bruno male deceased note \"1908 to 1981\"",
                "has died, with a second line",
            ),
            (
                "Bruno + Alma: Clara, Emil",
                "a couple and its children, the oldest first",
            ),
            (
                "Hugo + Jana related: Lina",
                "partners who have the same ancestors",
            ),
            (
                "twins identical: Nele, Nora",
                "children born together; without identical from two cells",
            ),
        ];
        hints(&LINES, say)
    }
}

/// An option that a space sets apart from what stands before it.
fn apart(aid: &mut Aid<'_>, typed: &Range<usize>, label: &str, means: &str, insert: &str) {
    let last = aid.before[..typed.start].chars().next_back();
    let gap = if last.is_some_and(|c| !c.is_whitespace()) {
        " "
    } else {
        ""
    };
    aid.add(typed, label, means, &format!("{gap}{insert}"));
}
