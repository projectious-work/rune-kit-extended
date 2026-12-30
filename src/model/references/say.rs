//! How numbers and references read.

use super::{Mention, MentionForm, ReferenceKind, ReferenceTarget, References, mentions};

/// The words of a language for numbers and references.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceWords {
    /// For each kind of [`ReferenceKind::ALL`] its name, for one and for several.
    pub names: Vec<[String; 2]>,
    /// Between the last two of several.
    pub and: String,
    /// Between the ends of a range.
    pub to: String,
    /// The start of a proof that says of what, with `{what}`.
    pub proof_of: String,
}

impl ReferenceWords {
    /// The name of a kind.
    pub fn name(&self, kind: ReferenceKind, several: bool) -> &str {
        let at = ReferenceKind::ALL.iter().position(|k| *k == kind);
        let names = at.and_then(|at| self.names.get(at));
        names.map_or(kind.sign(), |names| &names[usize::from(several)])
    }
}

/// How the parts of a document are numbered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceRules {
    /// The words.
    pub words: ReferenceWords,
    /// Whether headings get numbers, such as 2.1.
    pub headings: bool,
    /// Whether the numbers of everything else begin again with each highest heading and hold its number, as in
    /// Theorem 2.3.
    pub by_section: bool,
    /// Whether theorems, lemmas, definitions and so on share one count.
    pub together: bool,
}

impl ReferenceRules {
    /// Everything is counted by its kind through the whole document; headings have no numbers.
    pub fn new(words: ReferenceWords) -> ReferenceRules {
        ReferenceRules {
            words,
            headings: false,
            by_section: false,
            together: false,
        }
    }

    /// The same with numbers for headings.
    #[must_use]
    pub fn headings(mut self, on: bool) -> ReferenceRules {
        self.headings = on;
        self
    }

    /// The same with counts that begin again with each highest heading.
    #[must_use]
    pub fn by_section(mut self, on: bool) -> ReferenceRules {
        self.by_section = on;
        self
    }

    /// The same with one count for all statements.
    #[must_use]
    pub fn together(mut self, on: bool) -> ReferenceRules {
        self.together = on;
        self
    }
}

/// A piece of what a reference reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferencePart {
    /// The words.
    pub text: String,
    /// The label that they lead to.
    pub label: Option<String>,
}

impl ReferencePart {
    fn words(text: impl Into<String>) -> ReferencePart {
        ReferencePart {
            text: text.into(),
            label: None,
        }
    }
}

/// The number as it stands in a sentence.
fn number(target: &ReferenceTarget, form: MentionForm) -> String {
    let bracketed = form == MentionForm::Bracketed
        || (form == MentionForm::Named && target.kind == ReferenceKind::Formula);
    if bracketed {
        format!("({})", target.number)
    } else {
        target.number.clone()
    }
}

/// Whether the second number is the next one after the first, as 2.4 is after 2.3.
fn follows(a: &str, b: &str) -> bool {
    let split = |number: &str| -> Option<(String, usize)> {
        let (before, last) = number.rsplit_once('.').unwrap_or(("", number));
        Some((before.to_owned(), last.parse().ok()?))
    };
    match (split(a), split(b)) {
        (Some((a, m)), Some((b, n))) => a == b && m.checked_add(1) == Some(n),
        _ => false,
    }
}

/// The numbers in the order of a document, so that 10 stands after 9.
fn order(number: &str) -> Vec<(usize, &str)> {
    let parts = number.split('.');
    parts
        .map(|part| (part.parse().unwrap_or(usize::MAX), part))
        .collect()
}

/// What stands at the end of a proof.
pub(crate) const PROOF_END: &str = "\u{a0}□";

/// What stands around the title in the head of a theorem or proof.
pub(crate) fn head_words(
    kind: ReferenceKind,
    number: &str,
    title: &str,
    rules: &ReferenceRules,
) -> (String, &'static str) {
    let word = rules.words.name(kind, false);
    if kind != ReferenceKind::Proof {
        let word = format!("{word}\u{a0}{number}");
        return if title.is_empty() {
            (word, ".")
        } else {
            (word + " (", ").")
        };
    }
    // A proof whose title is a reference says of what.
    let whole = mentions(title)
        .first()
        .is_some_and(|m| m.range == (0..title.len()));
    match rules.words.proof_of.split_once("{what}") {
        Some((before, "")) if whole => (before.to_owned(), "."),
        _ if title.is_empty() => (word.to_owned(), "."),
        _ => (format!("{word} ("), ")."),
    }
}

impl References {
    /// A reference as plain words; `None` if something in it has no target.
    pub(crate) fn words(&self, mention: &Mention, rules: &ReferenceRules) -> Option<String> {
        let parts = self.say(mention, &rules.words)?;
        Some(parts.into_iter().map(|part| part.text).collect())
    }

    /// How a reference reads; `None` if something in it has no target.
    ///
    /// Several of one kind stand together in their order, and three or more in a row as a range:
    /// "Theorems 1 to 3 and 5".
    pub fn say(&self, mention: &Mention, words: &ReferenceWords) -> Option<Vec<ReferencePart>> {
        let targets = mention.labels.iter().map(|label| self.get(label));
        let targets = targets.collect::<Option<Vec<_>>>()?;
        let mut groups: Vec<(ReferenceKind, Vec<&ReferenceTarget>)> = Vec::new();
        for target in targets {
            let same = |(kind, group): &&mut (ReferenceKind, Vec<&ReferenceTarget>)| {
                // Without a number each stands by itself with its title.
                *kind == target.kind && !target.number.is_empty() && !group[0].number.is_empty()
            };
            match groups.iter_mut().find(same) {
                Some((_, group)) if group.iter().any(|t| t.label == target.label) => {}
                Some((_, group)) => group.push(target),
                None => groups.push((target.kind, vec![target])),
            }
        }
        let count = groups.len();
        let mut out = Vec::new();
        for (at, (_, mut group)) in groups.into_iter().enumerate() {
            if at > 0 {
                out.push(join(at + 1 == count, words));
            }
            group.sort_by_cached_key(|t| {
                let order = order(&t.number);
                order
                    .into_iter()
                    .map(|(n, s)| (n, s.to_owned()))
                    .collect::<Vec<_>>()
            });
            say_group(&group, mention.form, words, &mut out);
        }
        Some(out)
    }
}

fn join(last: bool, words: &ReferenceWords) -> ReferencePart {
    ReferencePart::words(if last {
        format!(" {} ", words.and)
    } else {
        ", ".to_owned()
    })
}

fn say_group(
    group: &[&ReferenceTarget],
    form: MentionForm,
    words: &ReferenceWords,
    out: &mut Vec<ReferencePart>,
) {
    let link = |target: &ReferenceTarget, text: String| ReferencePart {
        text,
        label: Some(target.label.clone()),
    };
    if let [target] = group {
        let name = words.name(target.kind, false);
        let text = match (&*target.number, form) {
            // A heading without a number is known by its title.
            ("", _) if !target.title.is_empty() => target.title.clone(),
            ("", _) => name.to_owned(),
            // The number stays on the line of the word.
            (_, MentionForm::Named) => format!("{name}\u{a0}{}", number(target, form)),
            _ => number(target, form),
        };
        out.push(link(target, text));
        return;
    }
    if form == MentionForm::Named {
        let name = words.name(group[0].kind, true);
        out.push(ReferencePart::words(format!("{name}\u{a0}")));
    }
    // Runs of numbers that follow each other: first and last.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for at in 0..group.len() {
        match runs.last_mut() {
            Some((_, last)) if follows(&group[at - 1].number, &group[at].number) => *last = at,
            _ => runs.push((at, at)),
        }
    }
    let mut items = Vec::new();
    for (first, last) in runs {
        if last - first >= 2 {
            items.push(vec![first, last]);
        } else {
            items.extend((first..=last).map(|at| vec![at]));
        }
    }
    let count = items.len();
    for (at, item) in items.into_iter().enumerate() {
        if at > 0 {
            out.push(join(at + 1 == count, words));
        }
        for (n, at) in item.into_iter().enumerate() {
            if n > 0 {
                out.push(ReferencePart::words(format!(" {} ", words.to)));
            }
            out.push(link(group[at], number(group[at], form)));
        }
    }
}
