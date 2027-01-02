//! `bibliography@v1`: reading works, citations, the list and writing.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::bibliography::{
    Bibliography, BibliographyFault, BibliographyLimits, BibliographyProblem, CitationLabel,
    CitationStyle, CitationWords, Cited, Entry, EntryDate, EntryKind, Person, ReferenceOrder,
};

fn read(source: &str) -> (Bibliography, Vec<BibliographyFault>) {
    let reading = Bibliography::read(source, &BibliographyLimits::default()).unwrap();
    (reading.bibliography, reading.faults)
}

/// Reads a file that has no mistake.
fn works(source: &str) -> Bibliography {
    let (works, faults) = read(source);
    assert!(faults.is_empty(), "{faults:?}");
    works
}

fn person(given: &str, particle: &str, family: &str, suffix: &str) -> [String; 4] {
    [given, particle, family, suffix].map(str::to_owned)
}

fn parts(p: &Person) -> [String; 4] {
    [&p.given, &p.particle, &p.family, &p.suffix].map(Clone::clone)
}

/// `BIB-001`: values in braces, in quotes, as numbers and as words, joined by `#`.
#[test]
fn bib001_all_forms_of_values_are_read() {
    let all = works(
        r#"@string{acm = "ACM Press"}
@comment{not an entry}
@article{knuth84,
  author = {Donald E. Knuth},
  title = "Literate " # {Programming},
  journal = {The Computer Journal},
  year = 1984, month = may, volume = 27,
  publisher = acm # { and others}
}
@BOOK{second, title = {Small}, year = "2001"}"#,
    );
    let keys: Vec<&str> = all.entries().iter().map(Entry::key).collect();
    assert_eq!(keys, ["knuth84", "second"]);
    let entry = all.get("knuth84").unwrap();
    assert_eq!(entry.kind(), EntryKind::Article);
    assert_eq!(entry.field("title"), Some("Literate Programming"));
    assert_eq!(entry.field("volume"), Some("27"));
    assert_eq!(entry.field("publisher"), Some("ACM Press and others"));
    let date = entry.issued();
    assert_eq!(
        (date.year, date.month, date.day),
        (Some(1984), Some(5), None)
    );
    assert_eq!(all.get("second").unwrap().issued().year, Some(2001));
    assert!(all.get("nobody").is_none());
}

/// `BIB-001`: the names of types, and those of fields in BibLaTeX, mean the same as in BibTeX.
#[test]
fn bib001_names_of_types_and_fields_of_both_are_taken() {
    for (name, kind) in [
        ("article", EntryKind::Article),
        ("book", EntryKind::Book),
        ("incollection", EntryKind::Chapter),
        ("inproceedings", EntryKind::Paper),
        ("proceedings", EntryKind::Collection),
        ("phdthesis", EntryKind::Thesis),
        ("thesis", EntryKind::Thesis),
        ("techreport", EntryKind::Report),
        ("report", EntryKind::Report),
        ("online", EntryKind::Online),
        ("dataset", EntryKind::Dataset),
        ("software", EntryKind::Software),
        ("misc", EntryKind::Other),
    ] {
        let all = works(&format!("@{name}{{a, title = {{T}}}}"));
        assert_eq!(all.entries()[0].kind(), kind, "@{name}");
    }
    let old = works("@article{a, author={A B}, title={T}, journal={Jot}, year=1999, month=3}");
    let new = works("@article{a, author={A B}, title={T}, journaltitle={Jot}, date={1999-03}}");
    let list = |w: &Bibliography| cite("[@a]", w, &CitationStyle::numbers()).list();
    assert_eq!(list(&old), list(&new));
    assert!(list(&new).contains("Jot"));
}

/// `BIB-001`: a work takes the fields that it lacks from the one of its `crossref`.
#[test]
fn bib001_a_work_takes_missing_fields_from_its_crossref() {
    let all = works(
        "@inproceedings{p, author={A B}, title={Paper}, crossref={c}}
@proceedings{c, title={Conference}, publisher={Press}, year=1999}",
    );
    let paper = all.get("p").unwrap();
    assert_eq!(all.container(paper).map(Entry::key), Some("c"));
    assert_eq!(all.field(paper, "publisher"), Some("Press"));
    assert_eq!(all.field(paper, "title"), Some("Paper"), "the own one wins");
    assert_eq!(all.field(paper, "volume"), None);
    let list = cite("[@p]", &all, &CitationStyle::numbers()).list();
    for part in ["Paper", "Conference", "Press", "1999"] {
        assert!(list.contains(part), "{part} is not in {list}");
    }
}

/// `BIB-002`: the four parts of a name, as BibTeX splits them.
#[test]
fn bib002_names_are_split_as_bibtex_does() {
    for (written, expected) in [
        ("Donald E. Knuth", person("Donald E.", "", "Knuth", "")),
        ("Knuth, Donald E.", person("Donald E.", "", "Knuth", "")),
        (
            "Ludwig van Beethoven",
            person("Ludwig", "van", "Beethoven", ""),
        ),
        (
            "van Beethoven, Ludwig",
            person("Ludwig", "van", "Beethoven", ""),
        ),
        (
            "King, Jr., Martin Luther",
            person("Martin Luther", "", "King", "Jr."),
        ),
        (
            "Charles Louis Xavier Joseph de la Vallee Poussin",
            person("Charles Louis Xavier Joseph", "de la", "Vallee Poussin", ""),
        ),
        ("Aristotle", person("", "", "Aristotle", "")),
    ] {
        let all = works(&format!(
            "@book{{a, author = {{{written}}}, title = {{T}}}}"
        ));
        assert_eq!(parts(&all.entries()[0].authors()[0]), expected, "{written}");
        assert_eq!(parts(&Person::written(written)), expected, "{written}");
    }
}

/// `BIB-002`: several names, and the name of an organization in braces.
#[test]
fn bib002_a_name_in_braces_is_an_organization() {
    let all = works(
        "@book{a, author = {{Barnes and Noble} and Ann Lee}, editor = {Bob Ray}, title = {T}}",
    );
    let entry = &all.entries()[0];
    let firm = Person::organization("Barnes and Noble");
    assert_eq!(entry.authors().len(), 2);
    assert_eq!(parts(&entry.authors()[0]), parts(&firm));
    assert!(firm.short().contains("Barnes and Noble"));
    assert_eq!(parts(&entry.authors()[1]), person("Ann", "", "Lee", ""));
    assert_eq!(parts(&entry.editors()[0]), person("Bob", "", "Ray", ""));
    let initials = Person::new("Donald E.", "Knuth").initials();
    assert_eq!(initials.replace(' ', ""), "D.E.");
}

/// `BIB-003`: accents, letters, dashes and quotes of LaTeX, and commands that are not known.
#[test]
fn bib003_commands_of_latex_become_their_signs() {
    for (written, expected) in [
        (r#"{\"o}"#, "ö"),
        (r#"\"{O}"#, "Ö"),
        (r"\'e\`{a}\^i", "éàî"),
        (r"\~n\c{c}\v{s}\=o", "ñçšō"),
        (r"stra{\ss}e", "straße"),
        (r"{\o}{\aa}{\ae}", "øåæ"),
        ("1--2", "1–2"),
        ("a---b", "a—b"),
        ("``word''", "“word”"),
        (r"A \& B", "A & B"),
        ("{B}ig {DNA}", "Big DNA"),
        (r"a \foobar{kept} b", "a kept b"),
    ] {
        let all = works(&format!("@book{{a, title = {{{written}}}}}"));
        assert_eq!(all.entries()[0].field("title"), Some(expected), "{written}");
    }
}

fn is(fault: &BibliographyFault, problem: &BibliographyProblem) -> bool {
    std::mem::discriminant(&fault.problem) == std::mem::discriminant(problem)
}

/// `BIB-004`, BJ4: a mistake has its kind and line, and the entries after it are read.
#[test]
fn bib004_mistakes_have_a_line_and_later_entries_are_read() {
    use BibliographyProblem::{FieldTwice, KeyTwice, NoKey, Open, Separator, UnknownWord};
    for (entry, problem) in [
        ("@book{, title = {X}}", NoKey),
        ("@book{first, title = {X}}", KeyTwice),
        ("@book{x, title = {X} year = 2000}", Separator),
        ("@book{x, title = {X}, month = nomonth}", UnknownWord),
        ("@book{x, title = {X}, title = {Y}}", FieldTwice),
    ] {
        let source =
            format!("@book{{first, title = {{F}}}}\n\n{entry}\n@book{{last, title = {{L}}}}");
        let (all, faults) = read(&source);
        let found = faults.iter().find(|f| is(f, &problem));
        let found = found.unwrap_or_else(|| panic!("{entry}: {faults:?}"));
        assert_eq!(found.line, 3, "{entry}");
        assert!(
            all.get("first").is_some() && all.get("last").is_some(),
            "{entry}"
        );
    }
    let (all, faults) = read("@book{first, title = {F}}\n@book{x, title = {never closed");
    assert!(
        faults.iter().any(|f| is(f, &Open) && f.line == 2),
        "{faults:?}"
    );
    assert!(all.get("first").is_some());
    let (all, faults) = read("@book{x, title = {X}\n\n@book{last, title = {L}}");
    assert!(
        !faults.is_empty() && all.get("last").is_some(),
        "{faults:?}"
    );
}

/// `BIB-005`: a date is read as far as it goes.
#[test]
fn bib005_dates_are_read_as_far_as_they_go() {
    for (text, month, day) in [
        ("1984", None, None),
        ("1984-05", Some(5), None),
        ("1984-05-12", Some(5), Some(12)),
        ("1984/1990", None, None),
        ("1984/", None, None),
    ] {
        let date = EntryDate::read(text);
        assert_eq!(
            (date.year, date.month, date.day),
            (Some(1984), month, day),
            "{text}"
        );
        assert!(
            !date.is_empty() && date.shown.contains("1984"),
            "{}",
            date.shown
        );
    }
    assert!(EntryDate::read("1984/1990").shown.contains("1990"));
    assert_ne!(
        EntryDate::read("1984/").shown,
        EntryDate::read("1984").shown
    );
    assert!(EntryDate::read("").is_empty());
}

fn cite(text: &str, all: &Bibliography, style: &CitationStyle) -> Cited {
    Cited::read(text, all, style, &CitationWords::default()).unwrap()
}

/// The text with its labels, without the backslashes that Markdown may need.
fn shown(cited: &Cited) -> String {
    cited.unlinked().replace('\\', "")
}

/// Works named a to e by authors whose names run the other way.
fn five() -> Bibliography {
    let mut all = Bibliography::new();
    for (key, family) in [
        ("a", "Evers"),
        ("b", "Dunn"),
        ("c", "Cole"),
        ("d", "Bach"),
        ("e", "Ames"),
    ] {
        all.add(by(&[("Ann", family)], key, "2001")).unwrap();
    }
    all
}

fn by(names: &[(&str, &str)], key: &str, year: &str) -> Entry {
    let mut entry = Entry::new(key, EntryKind::Book);
    for (given, family) in names {
        entry = entry.author(Person::new(*given, *family));
    }
    entry.date(year).with("title", format!("Title {key}"))
}

fn marks(cited: &Cited) -> Vec<(&str, &str)> {
    let all = cited.references().iter();
    all.map(|r| (r.key.as_str(), r.mark.as_str())).collect()
}

fn counted(order: ReferenceOrder) -> CitationStyle {
    let mut style = CitationStyle::numbers();
    style.order = order;
    style
}

/// `BIB-010`, BJ3: the numbers follow the order of the text or of the names.
#[test]
fn bib010_numbers_follow_the_text_or_the_names() {
    let all = five();
    let text = "One [@b], two [@a], again [@b].";
    let cited = cite(text, &all, &counted(ReferenceOrder::Cited));
    assert_eq!(marks(&cited), [("b", "1"), ("a", "2")]);
    assert_eq!(shown(&cited), "One [1], two [2], again [1].");
    // Dunn (b) comes before Evers (a), although a is cited first.
    let cited = cite("One [@a], two [@b].", &all, &counted(ReferenceOrder::Name));
    assert_eq!(marks(&cited), [("b", "1"), ("a", "2")]);
    assert_eq!(shown(&cited), "One [2], two [1].");
}

/// `BIB-010`: three or more numbers in a row are joined, two are not.
#[test]
fn bib010_three_numbers_in_a_row_are_joined() {
    let all = five();
    let style = counted(ReferenceOrder::Cited);
    let digits = |text: &str| -> String {
        let text = format!("[@a] [@b] [@c] [@d] [@e] now {text}");
        let whole = shown(&cite(&text, &all, &style));
        let label = whole.split_once(" now ").unwrap().1;
        label.chars().filter(char::is_ascii_digit).collect()
    };
    assert_eq!(digits("[@a; @b; @c]"), "13");
    assert_eq!(digits("[@a; @b; @c; @d]"), "14");
    assert_eq!(digits("[@a; @b]"), "12");
    assert_eq!(digits("[@a; @b; @c; @e]"), "135");
}

/// `BIB-011`, BJ3: in a sentence only the year stands in brackets; too many authors are shortened.
#[test]
fn bib011_authors_and_years() {
    let mut all = Bibliography::new();
    all.add(by(&[("Donald", "Knuth")], "k", "1984")).unwrap();
    all.add(by(
        &[("A", "One"), ("B", "Two"), ("C", "Three")],
        "m",
        "1999",
    ))
    .unwrap();
    let mut style = CitationStyle::author_year();
    style.names_in_text = 2;
    assert_eq!(
        shown(&cite("As @k says", &all, &style)),
        "As Knuth (1984) says"
    );
    let aside = shown(&cite("It is so [@k].", &all, &style));
    let inside = aside.split(['(', ')']).nth(1).expect("brackets");
    assert!(
        inside.contains("Knuth") && inside.contains("1984"),
        "{aside}"
    );
    let many = shown(&cite("As @m say", &all, &style));
    assert!(many.contains("One") && !many.contains("Three"), "{many}");
    assert!(many.contains(&CitationWords::default().others), "{many}");
    style.names_in_text = 3;
    assert!(shown(&cite("As @m say", &all, &style)).contains("Three"));
    let year = shown(&cite("He says so [-@k].", &all, &style));
    assert!(year.contains("1984") && !year.contains("Knuth"), "{year}");
}

/// `BIB-012`: equal labels get a letter, equal family names the initial.
#[test]
fn bib012_equal_labels_are_told_apart() {
    let mut all = Bibliography::new();
    all.add(by(&[("Ann", "Smith")], "x", "2000")).unwrap();
    all.add(by(&[("Ann", "Smith")], "y", "2000")).unwrap();
    let text = shown(&cite("[@x] and [@y]", &all, &CitationStyle::author_year()));
    assert!(text.contains("2000a") && text.contains("2000b"), "{text}");
    let letters = cite("[@x] and [@y]", &all, &CitationStyle::letters());
    let marks = marks(&letters);
    assert_ne!(marks[0].1, marks[1].1);

    let mut all = Bibliography::new();
    all.add(by(&[("Ann", "Smith")], "x", "2000")).unwrap();
    all.add(by(&[("Bob", "Smith")], "y", "2000")).unwrap();
    let text = shown(&cite("[@x] and [@y]", &all, &CitationStyle::author_year()));
    assert!(
        text.contains("A. Smith") && text.contains("B. Smith"),
        "{text}"
    );
}

/// `BIB-013`: every notation of Pandoc and LaTeX counts, with the words and pages in it.
#[test]
fn bib013_all_notations_are_citations() {
    let all = five();
    for text in [
        "[@a]",
        "[see @a, p. 12; @b]",
        "[-@a]",
        "so @a says",
        "so @a [p. 12] says",
        "so @{a} says",
        r"\cite{a}",
        r"\citep{a}",
        r"\parencite{a}",
        r"\autocite{a}",
        r"\citet{a}",
        r"\textcite{a}",
        r"\citeauthor{a}",
        r"\citeyear{a}",
        r"\cite[p. 12]{a}",
        r"\cite[see][p. 12]{a, b}",
    ] {
        for style in [CitationStyle::numbers(), CitationStyle::author_year()] {
            let cited = cite(text, &all, &style);
            let label = shown(&cited);
            assert_eq!(cited.places().len(), 1, "{text}");
            let works = if text.contains('b') { 2 } else { 1 };
            assert_eq!(cited.references().len(), works, "{text}");
            assert!(cited.references().iter().any(|r| r.key == "a"), "{text}");
            assert!(!label.contains('@') && !label.contains("cite"), "{label}");
            for word in ["12", "see"] {
                assert!(
                    !text.contains(word) || label.contains(word),
                    "{text}: {label}"
                );
            }
        }
    }
    assert_eq!(CitationStyle::numbers().label, CitationLabel::Number);
}

/// `BIB-013`: code, addresses of mail, words of links and signs behind a backslash stay as they are.
#[test]
fn bib013_other_signs_stay_as_they_are() {
    let all = five();
    for text in [
        "`[@a]` in code",
        "```\n[@a] \\cite{a}\n```",
        "write to me@a and me@a.org",
        "[words @a](https://example.org)",
        r"a \@a sign",
    ] {
        let cited = cite(text, &all, &CitationStyle::numbers());
        assert_eq!(cited.markdown(), text);
        assert_eq!(cited.unlinked(), text);
        assert!(
            cited.places().is_empty() && cited.references().is_empty(),
            "{text}"
        );
    }
}

/// `BIB-014`, BJ4: an unknown work has a question mark and is listed as missing; other names stay.
#[test]
fn bib014_unknown_works_are_named() {
    let all = five();
    for text in ["see [@a; @nix]", r"see \cite{nix}", r"see \cite{a,nix}"] {
        let cited = cite(text, &all, &CitationStyle::numbers());
        assert_eq!(cited.missing(), ["nix"], "{text}");
        assert!(shown(&cited).contains("nix?"), "{}", shown(&cited));
        assert!(cited.places()[0].missing);
    }
    for text in [
        "ask @nix about it",
        "in [@fig:way] you see",
        "both [@fig:way; @fig:other]",
    ] {
        let cited = cite(text, &all, &CitationStyle::numbers());
        assert_eq!(cited.markdown(), text);
        assert!(
            cited.missing().is_empty() && cited.places().is_empty(),
            "{text}"
        );
    }
}

/// `BIB-015`: `\nocite` puts works into the list without a label.
#[test]
fn bib015_nocite_has_no_label() {
    let all = five();
    let cited = cite(
        r"Text \nocite{b} ends [@a].",
        &all,
        &CitationStyle::numbers(),
    );
    let keys: Vec<&str> = cited.references().iter().map(|r| r.key.as_str()).collect();
    assert!(
        keys.len() == 2 && keys.contains(&"a") && keys.contains(&"b"),
        "{keys:?}"
    );
    assert!(!shown(&cited).contains("nocite"));
    let every = cite(r"All \nocite{*}", &all, &CitationStyle::numbers());
    assert_eq!(every.references().len(), 5);
    assert_eq!(shown(&every).trim(), "All");
}

/// `BIB-020`: each work once, with what its entry knows; a missing part leaves no sign.
#[test]
fn bib020_the_list_holds_each_work_once() {
    let all = works(
        "@article{full, author={Ann Lee and Bob Ray}, title={A Title}, journal={The Journal}, year=1999, volume=7, number=3, pages={10--20}}
@misc{bare, title={Only a title}}
@misc{none, author={Zed Zorn}}",
    );
    let cited = cite(
        "[@full] [@bare] [@full] [@none]",
        &all,
        &CitationStyle::numbers(),
    );
    let list = cited.references();
    assert_eq!(list.len(), 3);
    assert_eq!(list[0].places, [0, 2]);
    let full = list[0].plain();
    for part in [
        "Lee",
        "Ray",
        "A Title",
        "The Journal",
        "1999",
        "7",
        "3",
        "10–20",
    ] {
        assert!(full.contains(part), "{part} is missing in {full}");
    }
    assert!(list[1].plain().contains("Only a title"));
    for reference in list {
        let plain = reference.plain();
        for left in [
            ", ,", ",,", "()", "( )", "..", ". .", ",.", " ,", " .", "“”", ": .",
        ] {
            assert!(!plain.contains(left), "{left:?} in {plain:?}");
        }
        assert!(!plain.starts_with([',', '.', ' ']) && !plain.ends_with([',', ' ']));
        assert_eq!(cited.list().matches(&plain).count(), 1, "{}", cited.list());
    }
}

/// `BIB-021`: a number and an address are links only with a scheme for documents.
#[test]
fn bib021_only_safe_addresses_are_links() {
    let links = |name: &str, value: &str| -> Vec<String> {
        let mut all = Bibliography::new();
        let entry = Entry::new("a", EntryKind::Online)
            .with("title", "T")
            .with(name, value);
        all.add(entry).unwrap();
        let cited = cite("[@a]", &all, &CitationStyle::numbers());
        let pieces = cited.references()[0].pieces.iter();
        pieces.filter_map(|p| p.link.clone()).collect()
    };
    assert_eq!(
        links("url", "https://example.org/a"),
        ["https://example.org/a"]
    );
    let doi = links("doi", "10.1000/182");
    assert!(
        doi.len() == 1 && doi[0].starts_with("https://") && doi[0].ends_with("10.1000/182"),
        "{doi:?}"
    );
    for wrong in [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "data:text/html,x",
        "JaVaScRiPt:x",
    ] {
        assert!(links("url", wrong).is_empty(), "{wrong} is a link");
    }
}

/// `BIB-022`: the words of labels and lists come from `CitationWords`.
#[test]
fn bib022_words_come_from_citation_words() {
    let all = works(
        "@incollection{a, author={Ann Lee and Bob Ray}, title={T}, booktitle={B}, pages={10--20}, year=1999}",
    );
    for words in [CitationWords::default(), CitationWords::german()] {
        let cited = Cited::read("As @a say", &all, &CitationStyle::author_year(), &words).unwrap();
        let between = format!("Lee {} Ray", words.and);
        assert!(shown(&cited).contains(&between), "{}", shown(&cited));
        let plain = cited.references()[0].plain();
        for word in [&words.pages, &words.inside] {
            assert!(plain.contains(word.trim()), "{word} is not in {plain}");
        }
    }
    let (english, german) = (CitationWords::default(), CitationWords::german());
    assert_ne!(english.and, german.and);
    assert_ne!(english.pages, german.pages);
}

/// `BIB-023`: an entry stays text, whatever signs of Markdown are in it.
#[test]
fn bib023_an_entry_is_text() {
    let title = "# *Head* ![a](http://e.org/x.png) $x$ [go](http://evil.org) <b>";
    let mut all = Bibliography::new();
    all.add(Entry::new("a", EntryKind::Book).with("title", title))
        .unwrap();
    let cited = cite("[@a]", &all, &CitationStyle::numbers());
    let reference = &cited.references()[0];
    assert!(reference.plain().contains(title), "{}", reference.plain());
    assert!(reference.pieces.iter().all(|p| p.link.is_none()));
    let markdown = reference.markdown();
    for open in ["![a](", "[go](", "$x$", "*Head*"] {
        assert!(
            !markdown.contains(open),
            "{open} is not escaped: {markdown}"
        );
    }
}

/// `BIB-030`: what is written reads as the same works again.
#[test]
fn bib030_written_works_read_as_the_same() {
    let source = r#"@article{a, author = {Ludwig van Beethoven and {Barnes and Noble} and King, Jr., Martin Luther},
  title = {100 \% of \"Uber {DNA} \& more --- ``really''}, journal = {J}, date = {1984-05-12}, url = {https://example.org/a_b}}
@inproceedings{p, title = {Paper}, crossref = {c}, editor = {Ann Lee}}
@proceedings{c, title = {Conf}, date = {1999/2001}}"#;
    let mut first = works(source);
    let odd = Entry::new("odd", EntryKind::Software)
        .author(Person::organization("A, B and C"))
        .with("title", r"a { b } \ c # d $ e ~ f ^ g _ h % i");
    first.add(odd).unwrap();
    let again = works(&first.to_bibtex());
    assert_eq!(again.entries().len(), first.entries().len());
    for (one, two) in first.entries().iter().zip(again.entries()) {
        assert_eq!((one.key(), one.kind()), (two.key(), two.kind()));
        let names = |all: &[Person]| all.iter().map(parts).collect::<Vec<_>>();
        assert_eq!(names(one.authors()), names(two.authors()));
        assert_eq!(names(one.editors()), names(two.editors()));
        assert_eq!(one.issued().shown, two.issued().shown);
        for field in ["title", "journal", "journaltitle", "url", "crossref"] {
            assert_eq!(one.field(field), two.field(field), "{} {field}", one.key());
        }
    }
    assert_eq!(works(&first.bibtex_of(["odd"])).entries().len(), 1);
}

/// How many works are read, and how many faults there are; or the name of the limit.
fn limited(source: &str, limits: &BibliographyLimits) -> Result<(usize, usize), String> {
    match Bibliography::read(source, limits) {
        Ok(r) => Ok((r.bibliography.entries().len(), r.faults.len())),
        Err(ModelError::LimitExceeded { limit }) => Err(limit.to_owned()),
        Err(other) => panic!("{other:?}"),
    }
}

/// `BIB-040`: each limit at its value passes, one above is refused by name or leaves the entry out with a fault.
#[test]
fn bib040_limits_of_a_file() {
    let d = BibliographyLimits::default();
    assert_eq!(
        (d.bibliography_bytes, d.entries, d.fields, d.field_bytes),
        (8_388_608, 20_000, 200, 65_536)
    );
    let two = "@book{a, title={A}}\n@book{b, title={B}}";
    let mut limits = BibliographyLimits::default();
    let bytes: fn(&mut BibliographyLimits, usize) = |l, n| l.bibliography_bytes = n;
    bytes(&mut limits, two.len());
    assert_eq!(limited(two, &limits), Ok((2, 0)));
    let over = limited(&format!("{two} "), &limits);
    assert_eq!(over, Err("bibliography_bytes".to_owned()));

    type Set = fn(&mut BibliographyLimits, usize);
    let cases: [(&str, Set, usize, usize, &str); 3] = [
        (two, |l, n| l.entries = n, 2, 2, "entries"),
        (
            "@book{a, title={A}, note={B}, url={C}}",
            |l, n| l.fields = n,
            3,
            1,
            "fields",
        ),
        (
            "@book{a, title={12345678901}}",
            |l, n| l.field_bytes = n,
            11,
            1,
            "field_bytes",
        ),
    ];
    for (source, set, fits, entries, name) in cases {
        let mut limits = BibliographyLimits::default();
        set(&mut limits, fits);
        assert_eq!(limited(source, &limits), Ok((entries, 0)), "{name}");
        set(&mut limits, fits - 1);
        match limited(source, &limits) {
            Err(limit) => assert_eq!(limit, name),
            Ok((left, faults)) => assert!(left < entries && faults > 0, "{name}"),
        }
    }
}

/// `BIB-040`: deep and broken files end in works or faults.
#[test]
fn bib040_deep_and_broken_files_are_read() {
    for source in [
        format!(
            "@book{{a, title={{{}{}}}}}",
            "{".repeat(30_000),
            "}".repeat(30_000)
        ),
        "@book{a, title={".repeat(20_000),
        "@".repeat(100_000),
        "{".repeat(100_000),
        format!("@book{{a, title={{{}}}}}", r"\'".repeat(30_000)),
        "@string{a=a}@book{b, title=a}".to_owned(),
        "@book{a, crossref={a}, title={T}}".to_owned(),
        "@book{a, crossref={b}}@book{b, crossref={a}}".to_owned(),
    ] {
        let (all, faults) = read(&source);
        assert!(faults.len() <= 1000, "{} faults", faults.len());
        for entry in all.entries() {
            // A circle of `crossref` ends and gives nothing.
            assert_eq!(all.field(entry, "publisher"), None);
        }
    }
}

/// `BIB-041`: 5,000 works and 50,000 citations pass, one more is refused by name.
#[test]
fn bib041_limits_of_a_text() {
    let many = |n: usize| {
        let all: String = (0..n)
            .map(|i| format!("@book{{k{i}, title={{T}}}}\n"))
            .collect();
        works(&all)
    };
    let read = |text: &str, all: &Bibliography| {
        Cited::read(
            text,
            all,
            &CitationStyle::numbers(),
            &CitationWords::default(),
        )
    };
    let limit = |read: Result<Cited, ModelError>| match read {
        Err(ModelError::LimitExceeded { limit }) => limit,
        _ => panic!("it was not refused"),
    };
    assert_eq!(
        read(r"\nocite{*}", &many(5000)).unwrap().references().len(),
        5000
    );
    assert_eq!(limit(read(r"\nocite{*}", &many(5001))), "references");
    let one = many(1);
    assert!(read(&"[@k0] ".repeat(50_000), &one).is_ok());
    assert_eq!(limit(read(&"[@k0] ".repeat(50_001), &one)), "citations");
}

/// `BIB-004`, `BIB-040`: too many fields are named as such, with the line of the entry, and the next one is read.
#[test]
fn bib004_too_many_fields_are_named() {
    let limits = BibliographyLimits {
        fields: 2,
        ..BibliographyLimits::default()
    };
    let source = "@book{a, title={A}}\n@book{b, title={B}, note={B}, url={C}}\n@book{c, title={C}}";
    let reading = Bibliography::read(source, &limits).unwrap();
    let many = BibliographyProblem::TooManyFields;
    assert!(
        reading.faults.iter().any(|f| is(f, &many) && f.line == 2),
        "{:?}",
        reading.faults
    );
    assert!(reading.bibliography.get("a").is_some() && reading.bibliography.get("c").is_some());
}
