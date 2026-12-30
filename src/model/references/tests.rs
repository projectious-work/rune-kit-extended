use super::*;

fn words() -> ReferenceWords {
    let names = ReferenceKind::ALL.iter().map(|k| {
        let sign = k.sign();
        let name = format!("{}{}", sign[..1].to_uppercase(), &sign[1..]);
        [name.clone(), format!("{name}s")]
    });
    ReferenceWords {
        names: names.collect(),
        and: "and".into(),
        to: "to".into(),
        proof_of: "Proof of {what}".into(),
    }
}

fn said(references: &References, text: &str) -> Option<String> {
    let found = mentions(text);
    let parts = references.say(found.first()?, &words())?;
    let text: String = parts.into_iter().map(|p| p.text).collect();
    Some(text.replace('\u{a0}', " "))
}

fn labels(text: &str) -> Vec<String> {
    mentions(text).into_iter().flat_map(|m| m.labels).collect()
}

#[test]
fn xrf001_a_reference_ends_with_its_label() {
    let found = |text: &str| {
        mentions(text)
            .first()
            .map(|m| text[m.range.clone()].to_owned())
    };
    for (text, part) in [
        ("see @thm:a.", "@thm:a"),
        ("see @thm:a: it", "@thm:a"),
        ("(@thm:a_b-c)", "@thm:a_b-c"),
        ("see -@eq:x,", "-@eq:x"),
        ("[@thm:a; @thm:b] x", "[@thm:a; @thm:b]"),
        ("\\cref{thm:a, thm:b} x", "\\cref{thm:a, thm:b}"),
        ("\\eqref{eq:x}", "\\eqref{eq:x}"),
        ("Käse @thm:ä @thm:a", "@thm:a"),
    ] {
        assert_eq!(found(text).as_deref(), Some(part), "{text}");
    }
    for text in [
        "a@thm.de",
        "@",
        "@@a",
        "\\cref{}",
        "\\cref{a b}",
        "\\crefs{a}",
        "x@thm:a",
        "\\ref{a",
    ] {
        assert_eq!(labels(text), [""; 0], "{text}");
    }
}

#[test]
fn xrf002_labels_stand_at_the_end() {
    assert_eq!(tail_label("Title {#sec:a}"), Some((5..14, "sec:a")));
    assert_eq!(tail_label("{#fig:a width=50%} "), Some((0..19, "fig:a")));
    for text in ["{#a} b", "{#}", "{# a}", "{#a b}}", "{a}", "{#ä}", "}"] {
        assert_eq!(tail_label(text), None, "{text}");
    }
}

#[test]
fn xrf003_a_statement_begins_with_its_sign() {
    assert_eq!(
        theorem_sign("[!theorem] A"),
        Some((ReferenceKind::Theorem, 11))
    );
    assert_eq!(theorem_sign("[!Proof]"), Some((ReferenceKind::Proof, 8)));
    for text in [
        "[!note] A",
        "[!figure]",
        "[!theorem](a)",
        "[!theorem",
        " [!theorem]",
        "[!ä]",
    ] {
        assert_eq!(theorem_sign(text), None, "{text}");
    }
}

#[test]
fn xrf010_kinds_count_on_their_own_or_together() {
    let run = |rules: &ReferenceRules| {
        let mut n = Numbering::new(rules, [1, 2, 3, 2]);
        [
            n.heading(1, None, "Title"),
            n.count(ReferenceKind::Theorem, None, ""),
            n.heading(2, None, "One"),
            n.count(ReferenceKind::Theorem, None, ""),
            n.count(ReferenceKind::Lemma, None, ""),
            n.count(ReferenceKind::Proof, None, ""),
            n.heading(3, None, "In one"),
            n.count(ReferenceKind::Formula, None, ""),
            n.heading(2, None, "Two"),
            n.count(ReferenceKind::Theorem, None, ""),
        ]
        .join(" ")
    };
    let rules = ReferenceRules::new(words());
    assert_eq!(run(&rules), " 1  2 1   1  3");
    let rules = rules.headings(true).together(true);
    assert_eq!(run(&rules), " 1 1 2 3  1.1 1 2 4");
    let rules = rules.by_section(true);
    assert_eq!(run(&rules), " 0.1 1 1.1 1.2  1.1 1.1 2 2.1");
}

#[test]
fn xrf011_no_heading_has_the_number_of_another() {
    let rules = ReferenceRules::new(words()).headings(true);
    let levels = [2, 4, 3, 3, 1, 3, 2, 2, 6, 5, 1];
    let mut n = Numbering::new(&rules, levels);
    let all: Vec<_> = levels.iter().map(|l| n.heading(*l, None, "")).collect();
    let mut once = all.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), all.len(), "{all:?}");
}

#[test]
fn xrf020_references_read_as_in_a_paper() {
    let rules = ReferenceRules::new(words());
    let mut n = Numbering::new(&rules, []);
    for at in 1..=12 {
        n.count(ReferenceKind::Theorem, Some(&format!("t{at}")), "");
    }
    n.count(ReferenceKind::Formula, Some("e"), "");
    n.tagged(Some("star"), "A");
    n.heading(1, Some("s"), "The  end");
    n.count(ReferenceKind::Theorem, Some("t1"), "");
    let mut all = n.finish();
    for (text, reads) in [
        ("@t2", "Theorem 2"),
        ("-@t2", "2"),
        ("[@t3; @t1]", "Theorems 1 and 3"),
        ("[@t10; @t9; @t8; @t2]", "Theorems 2 and 8 to 10"),
        ("[@t1; @t2; @t4; @t4]", "Theorems 1, 2 and 4"),
        ("[@t1; @e]", "Theorem 1 and Formula (1)"),
        ("[@t1; @e; @s]", "Theorem 1, Formula (1) and The end"),
        ("\\eqref{star}", "(A)"),
        ("\\ref{e}", "1"),
        ("@s", "The end"),
    ] {
        assert_eq!(said(&all, text).as_deref(), Some(reads), "{text}");
    }
    assert_eq!(said(&all, "[@t1; @no]"), None);
    all.miss(&["no".into(), "thm:x".into()], false);
    let faults = [
        ReferenceFault::Twice("t1".into()),
        ReferenceFault::Unknown("thm:x".into()),
    ];
    assert_eq!(all.faults(), faults);
}

#[test]
fn xrf030_the_signs_of_a_formula_are_taken_out() {
    let bare = |tex: &str| bare_tex(tex);
    assert_eq!(bare("x \\label{eq:a}"), Some(("x".into(), None)));
    assert_eq!(bare("x \\tag{3}"), Some(("x".into(), Some("(3)".into()))));
    assert_eq!(
        bare("x \\tag*{A} \\label{a}"),
        Some(("x".into(), Some("A".into())))
    );
    assert_eq!(bare("x \\notag"), Some(("x".into(), None)));
    for tex in [
        "x",
        "\\\\label{a}",
        "\\tag{\\frac12}",
        "\\tag{",
        "\\labels{a}",
        "\\label{ä}",
        "\\",
    ] {
        assert_eq!(bare(tex), None, "{tex}");
    }
}

#[test]
fn xrf040_no_text_stops_or_crashes_it() {
    let pieces = [
        "@", "[@", "a", "; ", "\\cref{", "}", "]", "{#", "ä", "\\", "-", ",", "\\tag{", "\u{a0}",
        "[!", "theorem", ":",
    ];
    let mut seed = 7_u64;
    for _ in 0..20_000 {
        let mut text = String::new();
        for _ in 0..12 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            text.push_str(pieces[usize::try_from(seed >> 40).unwrap_or(0) % pieces.len()]);
        }
        for mention in mentions(&text) {
            assert!(text.get(mention.range).is_some());
        }
        let _ = (tail_label(&text), theorem_sign(&text), bare_tex(&text));
    }
    for sign in ["[@", "\\cref{", "@", "{#", "\\tag{", "[@a;"] {
        let _ =
            mentions(&sign.repeat(200_000)).len() + tex_marks(&sign.repeat(200_000)).signs.len();
    }
}
