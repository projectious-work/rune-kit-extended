//! `cross-references@v1`: labels, numbers and references without a view.

use std::collections::BTreeSet;

use rune_kit_extended::model::references::{
    MentionForm, Numbering, ReferenceFault, ReferenceKind, ReferenceRules, ReferenceWords,
    References, mentions, theorem_sign,
};
use rune_kit_extended::view::messages::ReferenceMessages;

use crate::common::in_order;

fn words() -> ReferenceWords {
    ReferenceMessages::default().words()
}

fn rules() -> ReferenceRules {
    ReferenceRules::new(words())
}

/// Theorems thm:1 to thm:9, lemmas lem:1 and lem:2, and a section without a number.
fn some() -> References {
    let rules = rules();
    let mut count = Numbering::new(&rules, [1, 1]);
    let _ = count.heading(1, Some("sec:a"), "Where it begins");
    for i in 1..=9 {
        let label = format!("thm:{i}");
        assert_eq!(
            count.count(ReferenceKind::Theorem, Some(&label), ""),
            i.to_string()
        );
    }
    let _ = count.count(ReferenceKind::Lemma, Some("lem:1"), "");
    let _ = count.count(ReferenceKind::Lemma, Some("lem:2"), "");
    let _ = count.count(ReferenceKind::Formula, Some("eq:1"), "");
    count.finish()
}

/// What the first reference in a text reads as.
fn said(text: &str, all: &References) -> Option<String> {
    let found = mentions(text);
    let first = found
        .first()
        .unwrap_or_else(|| panic!("no reference in {text}"));
    let parts = all.say(first, &words())?;
    Some(parts.into_iter().map(|p| p.text).collect())
}

/// `XRF-001`: a reference ends with its label; the signs of the sentence after it are text.
#[test]
fn xrf001_a_reference_ends_where_its_label_ends() {
    for (text, label, written) in [
        ("see @thm:a.", "thm:a", "@thm:a"),
        ("(see @thm:a)", "thm:a", "@thm:a"),
        ("see @thm:a: it", "thm:a", "@thm:a"),
        ("see @a-b_c.d:e2, and", "a-b_c.d:e2", "@a-b_c.d:e2"),
        ("see @7a; so", "7a", "@7a"),
        ("see @thm:aö", "thm:a", "@thm:a"),
    ] {
        let found = mentions(text);
        assert_eq!(found.len(), 1, "{text}");
        assert_eq!(found[0].labels, [label], "{text}");
        assert_eq!(&text[found[0].range.clone()], written, "{text}");
    }
    assert!(mentions("a @ b and @: and @- only").is_empty());
}

/// `XRF-003`: each word of a statement is its sign, in large and small letters.
#[test]
fn xrf003_signs_of_statements() {
    let signs = [
        "theorem",
        "lemma",
        "proposition",
        "corollary",
        "conjecture",
        "claim",
        "axiom",
        "assumption",
        "definition",
        "example",
        "exercise",
        "remark",
        "proof",
    ];
    for sign in signs {
        for written in [sign.to_owned(), sign.to_uppercase()] {
            let text = format!("[!{written}] Title");
            let (kind, _) = theorem_sign(&text).unwrap_or_else(|| panic!("{text}"));
            assert!(kind.is_statement() && kind.sign() == sign, "{text}");
        }
    }
    let all = ReferenceKind::ALL.iter();
    assert_eq!(all.filter(|k| k.is_statement()).count(), signs.len());
    // 13 statements and formula, figure, table, listing, section.
    assert_eq!(ReferenceKind::ALL.len(), 18);
    for text in [
        "[!note] Title",
        "theorem",
        "[theorem] Title",
        "say [!theorem]",
    ] {
        assert!(theorem_sign(text).is_none(), "{text}");
    }
}

/// `XRF-010`: each kind counts from 1, a proof has no number.
#[test]
fn xrf010_each_kind_is_counted() {
    use ReferenceKind::{Figure, Formula, Lemma, Proof, Table, Theorem};
    let run = |rules: &ReferenceRules| -> Vec<String> {
        let mut count = Numbering::new(rules, []);
        let order = [Theorem, Lemma, Theorem, Proof, Figure, Table, Lemma];
        let mut numbers: Vec<String> = order.map(|k| count.count(k, None, "")).into();
        numbers.push(count.count(Formula, Some("eq:a"), ""));
        numbers
    };
    assert_eq!(run(&rules()), ["1", "1", "2", "", "1", "1", "2", "1"]);
    // Theorem 1, lemma 2, theorem 3, and after figure and table lemma 4.
    let together = rules().together(true);
    assert_eq!(run(&together), ["1", "2", "3", "", "1", "1", "4", "1"]);
}

fn headings(levels: &[u8]) -> Vec<String> {
    let rules = rules().headings(true);
    let mut count = Numbering::new(&rules, levels.iter().copied());
    levels
        .iter()
        .map(|l| count.heading(*l, None, "H"))
        .collect()
}

/// `XRF-011`: numbers of headings, with and without a title of the document.
#[test]
fn xrf011_headings_are_numbered() {
    assert_eq!(headings(&[1, 2, 2, 1, 2]), ["1", "1.1", "1.2", "2", "2.1"]);
    assert_eq!(headings(&[1, 2, 3, 2]), ["", "1", "1.1", "2"]);
    let off = rules();
    let mut count = Numbering::new(&off, [1, 1]);
    assert_eq!(count.heading(1, None, "H"), "");
}

/// `XRF-011`, J2: whatever levels are left out, no number stands twice.
#[test]
fn xrf011_no_two_headings_have_the_same_number() {
    // All 4,096 orders of six headings with the levels 1 to 4.
    for code in 0..4_usize.pow(6) {
        let levels: Vec<u8> = (0..6)
            .map(|i| u8::try_from(code / 4_usize.pow(i) % 4).unwrap() + 1)
            .collect();
        let numbers = headings(&levels);
        let own: Vec<&String> = numbers.iter().filter(|n| !n.is_empty()).collect();
        let different: BTreeSet<&String> = own.iter().copied().collect();
        assert_eq!(own.len(), different.len(), "{levels:?}: {numbers:?}");
        let highest = levels.iter().min().unwrap();
        let title = levels[0] == *highest && levels[1..].iter().all(|l| l > highest);
        let without = numbers.iter().position(String::is_empty);
        assert_eq!(without, title.then_some(0), "{levels:?}: {numbers:?}");
    }
}

/// `XRF-011`: counts by section begin again and carry the number of the section.
#[test]
fn xrf011_counts_by_section() {
    let rules = rules().headings(true).by_section(true);
    let mut count = Numbering::new(&rules, [1, 2, 1]);
    let _ = count.heading(1, None, "One");
    assert_eq!(count.count(ReferenceKind::Theorem, None, ""), "1.1");
    let _ = count.heading(2, None, "Part");
    assert_eq!(count.count(ReferenceKind::Theorem, None, ""), "1.2");
    assert_eq!(count.count(ReferenceKind::Figure, None, ""), "1.1");
    let _ = count.heading(1, None, "Two");
    assert_eq!(count.count(ReferenceKind::Theorem, None, ""), "2.1");
}

/// `XRF-012`: a formula with a tag has the text of the tag and is not counted.
#[test]
fn xrf012_a_tag_stands_in_place_of_a_number() {
    let rules = rules();
    let mut count = Numbering::new(&rules, []);
    assert_eq!(count.count(ReferenceKind::Formula, Some("eq:a"), ""), "1");
    count.tagged(Some("eq:t"), "N");
    assert_eq!(count.count(ReferenceKind::Formula, Some("eq:b"), ""), "2");
    let all = count.finish();
    assert_eq!(all.get("eq:t").unwrap().number, "N");
    assert_eq!(all.get("eq:t").unwrap().kind, ReferenceKind::Formula);
    in_order(
        &said("@eq:t", &all).unwrap(),
        &[words().name(ReferenceKind::Formula, false), "N"],
    );
}

/// `XRF-020`: word and number in every notation; some give only the number.
#[test]
fn xrf020_word_and_number() {
    let all = some();
    for text in [
        "@thm:2",
        "[@thm:2]",
        r"\cref{thm:2}",
        r"\Cref{thm:2}",
        r"\autoref{thm:2}",
    ] {
        let said = said(text, &all).unwrap();
        assert_eq!(said.replace('\u{a0}', " "), "Theorem 2", "{text}");
    }
    for text in ["-@thm:2", r"\ref{thm:2}"] {
        assert_eq!(said(text, &all).unwrap(), "2", "{text}");
        assert_eq!(mentions(text)[0].form, MentionForm::Number);
    }
    assert_eq!(said(r"\eqref{eq:1}", &all).unwrap(), "(1)");
    let section = said("@sec:a", &all).unwrap();
    assert!(section.contains("Where it begins"), "{section}");
}

/// `XRF-020`: several are grouped by kind, sorted, and three in a row are a range.
#[test]
fn xrf020_several_are_grouped_and_sorted() {
    let (all, words) = (some(), words());
    let several = words.name(ReferenceKind::Theorem, true);
    let lemma = words.name(ReferenceKind::Lemma, false);
    let digits = |text: &str| -> String { text.chars().filter(char::is_ascii_digit).collect() };
    for (text, numbers) in [
        ("[@thm:4; @thm:2]", "24"),
        (r"\cref{thm:4,thm:2}", "24"),
        ("[@thm:3; @thm:1; @thm:2]", "13"),
        ("[@thm:1; @thm:2]", "12"),
        ("[@thm:9; @thm:5; @thm:2; @thm:3; @thm:4]", "259"),
        ("[@thm:3; @thm:1; @thm:2; @thm:5; @thm:6]", "1356"),
    ] {
        let said = said(text, &all).unwrap();
        assert_eq!(said.matches(several).count(), 1, "{said}");
        assert_eq!(digits(&said), numbers, "{text}: {said}");
    }
    let range = said("[@thm:3; @thm:1; @thm:2]", &all).unwrap();
    in_order(&range, &["1", words.to.trim(), "3"]);
    let pair = said("[@thm:1; @thm:2]", &all).unwrap();
    in_order(&pair, &["1", words.and.trim(), "2"]);

    let mixed = said("[@thm:4; @lem:1; @thm:2]", &all).unwrap();
    assert_eq!(mixed.matches(several).count(), 1, "{mixed}");
    assert_eq!(mixed.matches(lemma).count(), 1, "{mixed}");
    in_order(&mixed, &[several, "2", "4"]);
    in_order(&mixed, &[lemma, "1"]);
    let parts = all
        .say(&mentions("[@thm:4; @lem:1; @thm:2]")[0], &words)
        .unwrap();
    let led: BTreeSet<&str> = parts.iter().filter_map(|p| p.label.as_deref()).collect();
    assert_eq!(led, BTreeSet::from(["lem:1", "thm:2", "thm:4"]));
}

/// `XRF-021`, J2: every kind has its word, for one and for several, in English and German.
#[test]
fn xrf021_words_in_english_and_german() {
    let (english, german) = (words(), ReferenceMessages::german().words());
    let mut different = 0;
    for kind in ReferenceKind::ALL {
        for several in [false, true] {
            let (one, two) = (english.name(*kind, several), german.name(*kind, several));
            assert!(!one.is_empty() && !two.is_empty(), "{}", kind.sign());
            different += usize::from(one != two);
        }
    }
    assert!(different > 18, "only {different} words of 36 are German");
    assert_eq!(
        german.name(ReferenceKind::Theorem, false),
        ReferenceMessages::german().theorem
    );
    assert_ne!(english.and, german.and);
    let own = ReferenceMessages {
        lemma: "Helper".to_owned(),
        ..ReferenceMessages::default()
    };
    assert_eq!(own.words().name(ReferenceKind::Lemma, false), "Helper");
}

/// `XRF-022`: a label that stands twice leads to the first part and is a fault; an unknown one has no words.
#[test]
fn xrf022_unknown_and_double_labels() {
    let rules = rules();
    let mut count = Numbering::new(&rules, []);
    let _ = count.count(ReferenceKind::Theorem, Some("a"), "First");
    let _ = count.count(ReferenceKind::Theorem, Some("a"), "Second");
    let all = count.finish();
    assert_eq!(all.get("a").unwrap().number, "1");
    assert_eq!(all.get("a").unwrap().title, "First");
    assert_eq!(all.faults(), [ReferenceFault::Twice("a".to_owned())]);
    assert_eq!(said("@nix", &all), None);
}

/// `XRF-023`: no reference with a backslash before it, in a mail address or without a label.
#[test]
fn xrf023_signs_that_are_no_reference() {
    for text in [
        r"\@thm:a",
        "me@example.org",
        "@",
        r"\cref{}",
        r"\cref",
        "[@]",
    ] {
        assert!(mentions(text).is_empty(), "{text}");
    }
}

/// `XRF-040`: the limits of a list of labels and of a label, exactly at them and one above.
#[test]
fn xrf040_limits_of_a_reference() {
    let all = some();
    let list = |n: usize| format!(r"\cref{{{}}}", vec!["thm:1"; n].join(","));
    assert_eq!(mentions(&list(50))[0].labels.len(), 50);
    assert!(said(&list(50), &all).is_some());
    let over = list(51);
    assert!(
        mentions(&over)
            .iter()
            .all(|m| all.say(m, &words()).is_none())
    );

    let rules = rules();
    for (length, known) in [(100, true), (101, false)] {
        let label = "x".repeat(length);
        let mut count = Numbering::new(&rules, []);
        let _ = count.count(ReferenceKind::Theorem, Some(&label), "");
        let all = count.finish();
        let text = format!("@{label}");
        let says = mentions(&text)
            .iter()
            .any(|m| all.say(m, &words()).is_some());
        assert_eq!(says, known, "{length}");
    }
}

/// `XRF-040`: the 20,001st target has a number and no references; the title in a list has 80 letters.
#[test]
fn xrf040_limits_of_targets() {
    let rules = rules();
    let mut count = Numbering::new(&rules, []);
    for i in 1..=20_001 {
        let number = count.count(ReferenceKind::Theorem, Some(&format!("t{i}")), "");
        assert_eq!(number, i.to_string());
    }
    let all = count.finish();
    assert_eq!(all.targets().len(), 20_000);
    assert!(all.get("t20000").is_some() && all.get("t20001").is_none());

    let mut count = Numbering::new(&rules, []);
    let _ = count.count(ReferenceKind::Theorem, Some("fits"), &"ä".repeat(80));
    let _ = count.count(ReferenceKind::Theorem, Some("over"), &"ä".repeat(81));
    let all = count.finish();
    assert_eq!(all.get("fits").unwrap().title, "ä".repeat(80));
    let cut = all
        .get("over")
        .unwrap()
        .title
        .chars()
        .filter(|c| *c == 'ä')
        .count();
    assert!(cut <= 80, "{cut}");
}

/// `XRF-040`, `XRF-041`: at most 100 faults, which hold labels only.
#[test]
fn xrf040_at_most_a_hundred_faults() {
    let rules = rules();
    for (twice, faults) in [(100, 100), (101, 100)] {
        let mut count = Numbering::new(&rules, []);
        for i in 0..twice {
            for _ in 0..2 {
                let _ = count.count(ReferenceKind::Lemma, Some(&format!("l{i}")), "Secret");
            }
        }
        let all = count.finish();
        assert_eq!(all.faults().len(), faults);
        assert_eq!(all.faults()[0], ReferenceFault::Twice("l0".to_owned()));
        assert!(!format!("{:?}", all.faults()).contains("Secret"));
    }
}

/// `XRF-023`: in a formula only `\ref` and `\eqref` are references.
#[test]
fn xrf023_references_in_a_formula() {
    for text in [r"so $x = @thm:a$ here", r"so $x = \cref{thm:a}$ here"] {
        assert!(mentions(text).is_empty(), "{text}");
    }
    for text in [r"so $x = \ref{thm:a}$ here", r"so $x = \eqref{thm:a}$ here"] {
        let found = mentions(text);
        assert_eq!(found.len(), 1, "{text}");
        assert_eq!(found[0].labels, ["thm:a"], "{text}");
    }
}
