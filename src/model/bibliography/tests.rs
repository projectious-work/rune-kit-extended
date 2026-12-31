use super::latex::plain;
use super::scan::citations;
use super::*;

const FILE: &str = r#"
Everything outside of an entry is a remark, also mail@example.org.
@string{aw = "Addison-Wesley"}
@comment{jabref-meta: {a: b}}

@book{knuth84,
  author    = {Donald E. Knuth},
  title     = {The {\TeX}book},
  publisher = aw,
  address   = {Reading, Mass.},
  year      = 1984,
}
@Article{lamport78,
  author  = "Lamport, Leslie",
  title   = "Time, Clocks, and the Ordering of Events in a Distributed System",
  journal = "Communications of the {ACM}",
  volume  = 21, number = 7, pages = {558--565}, month = jul, year = 1978,
  doi     = {https://doi.org/10.1145/359545.359563}
}
@inproceedings(lamport82,
  author = {Lamport, Leslie and Shostak, Robert and Pease, Marshall},
  title = {The {B}yzantine Generals Problem},
  crossref = {acm82}, pages = {382-401}
)
@proceedings{acm82, title = {ACM Transactions}, editor = {van der Berg, Jan and M{\"u}ller, J.}, year = 1982,
  publisher = {ACM}}
@phdthesis{gödel29, author={G{\"o}del, Kurt}, title={{\"U}ber die Vollst{\"a}ndigkeit}, school={Universit{\"a}t Wien}, date={1929}}
@online{who, author = {{World Health Organization}}, title = {Data}, url = {https://www.who.int/data}, urldate = {2026-03-02}, date={2025-11}}
"#;

fn works() -> Bibliography {
    let read = Bibliography::read(FILE, &BibliographyLimits::default()).unwrap();
    assert_eq!(read.faults, []);
    read.bibliography
}

/// The words that show from Markdown.
fn shown(markdown: &str) -> String {
    let signs = [
        ("&#40;", "("),
        ("&#41;", ")"),
        ("&#91;", "["),
        ("&#93;", "]"),
        ("\\", ""),
    ];
    signs
        .iter()
        .fold(markdown.to_owned(), |text, (code, sign)| {
            text.replace(code, sign)
        })
}

fn cited(text: &str, style: CitationStyle) -> Cited {
    Cited::read(text, &works(), &style, &CitationWords::default()).unwrap()
}

/// The labels of a text without the signs of Markdown.
fn said(text: &str, style: CitationStyle) -> String {
    shown(cited(text, style).unlinked())
}

fn faults(file: &str) -> Vec<(BibliographyProblem, usize)> {
    let read = Bibliography::read(file, &BibliographyLimits::default()).unwrap();
    read.faults.iter().map(|f| (f.problem, f.line)).collect()
}

#[test]
fn bib001_a_file_gives_its_works() {
    let works = works();
    assert_eq!(works.entries().len(), 6);
    let book = works.get("knuth84").unwrap();
    assert_eq!(book.kind(), EntryKind::Book);
    assert_eq!(book.field("title"), Some("The TeXbook"));
    assert_eq!(book.field("publisher"), Some("Addison-Wesley"));
    assert_eq!(book.field("location"), Some("Reading, Mass."));
    assert_eq!(book.issued().year, Some(1984));
    let article = works.get("lamport78").unwrap();
    assert_eq!(article.authors()[0], Person::new("Leslie", "Lamport"));
    assert_eq!(article.issued().month, Some(7));
    assert_eq!(article.field("pages"), Some("558–565"));
    let paper = works.get("lamport82").unwrap();
    assert_eq!(paper.field("booktitle"), None);
    assert_eq!(works.field(paper, "booktitle"), Some("ACM Transactions"));
    assert_eq!(works.field(paper, "publisher"), Some("ACM"));
}

#[test]
fn bib002_names_have_their_parts() {
    let of = |name: &str| {
        let p = Person::written(name);
        [p.given, p.particle, p.family, p.suffix]
    };
    assert_eq!(of("Donald E. Knuth"), ["Donald E.", "", "Knuth", ""]);
    assert_eq!(
        of("Ludwig van Beethoven"),
        ["Ludwig", "van", "Beethoven", ""]
    );
    assert_eq!(
        of("van der Berg, Jan Piet"),
        ["Jan Piet", "van der", "Berg", ""]
    );
    assert_eq!(of("King, Jr., Martin L."), ["Martin L.", "", "King", "Jr."]);
    assert_eq!(
        of("{World Health Organization}"),
        ["", "", "World Health Organization", ""]
    );
    assert_eq!(of("Per Brinch Hansen"), ["Per Brinch", "", "Hansen", ""]);
    assert_eq!(of("de la Cruz"), ["", "de la", "Cruz", ""]);
    assert_eq!(of("Plato"), ["", "", "Plato", ""]);
    assert_eq!(Person::written("Jean-Paul Sartre").initials(), "J.-P.");
    let (all, others) = names::people("A B and {Barnes and Noble}  AND\n C, D and others", 100);
    assert_eq!((all.len(), others), (3, true));
    assert_eq!(all[1].family, "Barnes and Noble");
}

#[test]
fn bib003_commands_of_latex_become_letters() {
    for (value, want) in [
        (r#"G{\"o}del and Erd\H{o}s"#, "Gödel and Erdős"),
        (r"Gra{\ss}l, {\'E}. Fran\c{c}ois", "Graßl, É. François"),
        (r"{\v S}koda \o re \'\i", "Škoda øre í"),
        (r"pages 3--5 --- ``so''", "pages 3–5 — “so”"),
        (
            r"\emph{E. coli} \& \textbf{more} 50\,\%",
            "E. coli & more 50 %",
        ),
        (r"H$_2$O, $10^{-3}$, $\alpha$-decay", "H₂O, 10⁻³, α-decay"),
        (r"$\sqrt{x}$ costs $5", r"$\sqrt{x}$ costs $5"),
        (r"\enquote{Hi {there}} you", "“Hi there” you"),
        (r"\href{https://x.example}{Words}", "Words"),
        ("a\u{202e}b\n\t c ", "ab c"),
        (r"\d{q}\=x", "q\u{323}x\u{304}"),
        (r"\", ""),
    ] {
        assert_eq!(plain(value), want, "{value}");
    }
}

#[test]
fn bib004_a_mistake_leaves_the_others() {
    use BibliographyProblem as P;
    let file = "@book{a, title={A}}\n@book{b, title={B\n@book{c, title={C}}\n@book{, title={D}}\n\
        @book{a, title={E}}\n@book{f, title={F} year=2000}\n@book{g, title=foo, title={G}}\n@misc{h, x={y}, z}\n@misc{i}\n";
    let read = Bibliography::read(file, &BibliographyLimits::default()).unwrap();
    let keys: Vec<_> = read.bibliography.entries().iter().map(Entry::key).collect();
    assert_eq!(keys, ["a", "c", "f", "g", "h", "i"]);
    assert_eq!(
        faults(file),
        [
            (P::Open, 2),
            (P::NoKey, 4),
            (P::KeyTwice, 5),
            (P::Separator, 6),
            (P::UnknownWord, 7),
            (P::FieldTwice, 7),
            (P::Field, 8),
        ]
    );
    assert_eq!(read.faults[0].key.as_deref(), Some("b"));
    let f = read.bibliography.get("f").unwrap();
    assert_eq!(f.issued().year, Some(2000));
}

#[test]
fn bib004_an_entry_behind_an_open_one_is_read() {
    let file = "@book{d, title={Unclosed, year=1}\n@book{e, title={ok}}\n@book{f, title={G}, @book{g, title={H}}";
    let read = Bibliography::read(file, &BibliographyLimits::default()).unwrap();
    let keys: Vec<_> = read.bibliography.entries().iter().map(Entry::key).collect();
    assert_eq!(keys, ["d", "e", "f", "g"]);
    let faults: Vec<_> = read
        .faults
        .iter()
        .map(|f| (f.problem, f.key.as_deref()))
        .collect();
    let field = BibliographyProblem::Field;
    assert_eq!(faults, [(field, Some("d")), (field, Some("f"))]);
}

#[test]
fn bib001_a_key_can_have_round_brackets() {
    let file = "@book{smith(2001), title={A}}\n@book(b, title={B})\n@misc(c)";
    let read = Bibliography::read(file, &BibliographyLimits::default()).unwrap();
    assert_eq!(read.faults, []);
    let works = &read.bibliography;
    let keys: Vec<_> = works.entries().iter().map(Entry::key).collect();
    assert_eq!(keys, ["smith(2001)", "b", "c"]);
    let (style, words) = (CitationStyle::numbers(), CitationWords::default());
    let found = Cited::read(r"\cite{smith(2001)}", works, &style, &words).unwrap();
    assert_eq!(found.unlinked(), r"\[1\]");
}

#[test]
fn bib002_a_command_in_a_name_is_judged_by_its_letter() {
    let of = |name: &str| {
        let p = Person::written(name);
        [p.given, p.particle, p.family]
    };
    assert_eq!(of(r"\v{S}t\v{e}p\'an Nov\'ak"), ["Štěpán", "", "Novák"]);
    assert_eq!(of(r"\c{C}elik Yaman"), ["Çelik", "", "Yaman"]);
    assert_eq!(of(r"Ana \'a Costa"), ["Ana", "á", "Costa"]);
}

#[test]
fn bib010_a_work_twice_in_a_row_counts_once() {
    let style = CitationStyle::author_year;
    assert_eq!(said(r"\cite{knuth84,knuth84}", style()), "(Knuth 1984)");
    assert_eq!(
        said("[@knuth84, p. 1; @knuth84, p. 2]", style()),
        "(Knuth 1984, p. 1; Knuth 1984, p. 2)"
    );
}

#[test]
fn bib005_dates_are_read_as_far_as_they_go() {
    let read = |text| {
        let date = EntryDate::read(text);
        (date.year, date.month, date.day, date.shown)
    };
    assert_eq!(read("2019"), (Some(2019), None, None, "2019".into()));
    assert_eq!(
        read("2019-03-12"),
        (Some(2019), Some(3), Some(12), "2019".into())
    );
    assert_eq!(
        read("1984/1986"),
        (Some(1984), None, None, "1984–1986".into())
    );
    assert_eq!(read("in press"), (None, None, None, "in press".into()));
    assert_eq!(read("c. 1850"), (Some(1850), None, None, "c. 1850".into()));
    assert_eq!(read("2019-13"), (Some(2019), None, None, "2019-13".into()));
}

#[test]
fn bib010_numbers_follow_the_text() {
    let text = "A [@lamport78]. B [@knuth84, p. 12; see @who]. C [@lamport78; @knuth84; @who; @gödel29]. \
        @knuth84 says. @lamport78 [pp. 3-5] too.";
    assert_eq!(
        said(text, CitationStyle::numbers()),
        "A [1]. B [2, p. 12; see 3]. C [1–4]. Knuth [2] says. Lamport [1, pp. 3–5] too."
    );
    let cited = cited(text, CitationStyle::numbers());
    let marks: Vec<_> = cited.references().iter().map(|r| r.key.as_str()).collect();
    assert_eq!(marks, ["lamport78", "knuth84", "who", "gödel29"]);
    assert_eq!(cited.references()[1].places, [1, 2, 3]);
    assert!(
        cited
            .markdown()
            .starts_with("A &#91;[1](#cite-0-0)&#93;. B")
    );
    assert_eq!(cited.target("cite-1-2"), Some((1, 2)));
    for no in ["cite-0-2", "cite-9-0", "cite-0", "cite-a-b", "part"] {
        assert_eq!(cited.target(no), None, "{no}");
    }
    for place in cited.places() {
        let words = &cited.markdown()[place.span.clone()];
        assert!(words.starts_with(['&', '[']), "{words}");
    }
}

#[test]
fn bib011_names_and_years() {
    let text = "[@knuth84; @lamport78; @lamport82] and [-@knuth84, 3] and @lamport82 and [@who]. \
        \\citeauthor{knuth84} in \\citeyear{knuth84}; \\citet[chap. 2]{knuth84}.";
    assert_eq!(
        said(text, CitationStyle::author_year()),
        "(Knuth 1984; Lamport 1978; Lamport et al. 1982) and (1984, p. 3) and Lamport et al. (1982) and \
        (World Health Organization 2025). Knuth in 1984; Knuth (1984, chap. 2)."
    );
}

#[test]
fn bib012_works_that_look_the_same_get_a_letter() {
    let mut works = Bibliography::new();
    for (key, given, family, year) in [
        ("b", "Ada", "Lind", "2020"),
        ("a", "Ada", "Lind", "2020"),
        ("c", "Bo", "Berg", "2020"),
        ("d", "Cy", "Berg", "2020"),
        ("e", "Eve", "Oh", ""),
        ("f", "Eve", "Oh", ""),
    ] {
        let entry = Entry::new(key, EntryKind::Book)
            .author(Person::new(given, family))
            .date(year)
            .with("title", format!("Title {key}"));
        works.add(entry).unwrap();
    }
    assert!(works.add(Entry::new("a", EntryKind::Book)).is_err());
    let say = |text: &str, style| {
        let cited = Cited::read(text, &works, &style, &CitationWords::default()).unwrap();
        shown(cited.unlinked())
    };
    assert_eq!(
        say("[@b; @a] [@c; @d] [@e; @f]", CitationStyle::author_year()),
        "(Lind 2020b, 2020a) (B. Berg 2020; C. Berg 2020) (Oh n.d.-a, n.d.-b)"
    );
    assert_eq!(
        say("[@b; @a] [@c]", CitationStyle::letters()),
        "[Lin20b; Lin20a] [Ber20]"
    );
    assert_eq!(compose::letter(27), "ab");
}

#[test]
fn bib013_only_citations_count() {
    for text in [
        "mail ada@example.org",
        "`[@knuth84]` and ``a ` [@knuth84]``",
        "```\n[@knuth84]\n```",
        "> ~~~\n> @knuth84\n> ~~~\n",
        "Text\n\n    [@knuth84]\n",
        r"\[@nobody\] and \@knuth84",
        "@anna said",
        "[a link](https://x.example/@knuth84)",
        "[@knuth84](https://x.example)",
        r"\cited{knuth84} \cite{} \cite knuth84",
        "[^note] and [ ]",
    ] {
        assert_eq!(cited(text, CitationStyle::numbers()).places(), [], "{text}");
    }
    for text in [
        "- item\n\n    [@knuth84]\n",
        "a ` b [@knuth84]\n\n` c",
        "([@knuth84])",
        "**@knuth84.**",
        "[@knuth84\n\nnext]",
        "@{knuth84}s",
        "[see\n@knuth84]",
        r"\cite{knuth84}",
    ] {
        let found = cited(text, CitationStyle::numbers());
        assert_eq!(found.references().len(), 1, "{text}");
    }
    assert_eq!(citations("[@a:b.c, x]")[0].items[0].key, "a:b.c");
}

#[test]
fn bib014_a_name_that_is_not_there_is_marked() {
    let found = cited(
        r"[@knuth84; @nobody] \cite{no_one} \nocite{gone} @anna",
        CitationStyle::numbers(),
    );
    assert_eq!(found.missing(), ["nobody", "no_one", "gone"]);
    assert_eq!(
        shown(found.unlinked()),
        "[1; **nobody?**] [**no_one?**]  @anna"
    );
    assert_eq!(found.places().len(), 2);
    assert!(found.places()[1].missing && found.places()[1].references.is_empty());
}

#[test]
fn bib014_places_of_the_document_stay() {
    let text = "[@fig:way] [@thm:a; @eq:b] [-@sec:c] @thm:a";
    let found = cited(text, CitationStyle::numbers());
    assert_eq!((found.markdown(), found.missing().len()), (text, 0));
    // With a work beside it, or a word that no place has, it is a citation.
    let found = cited(
        "[@fig:way; @knuth84] [@smith:2001]",
        CitationStyle::numbers(),
    );
    assert_eq!(found.missing(), ["fig:way", "smith:2001"]);
    let mut works = Bibliography::new();
    works.add(Entry::new("ex:a", EntryKind::Book)).unwrap();
    let words = CitationWords::default();
    let found = Cited::read("[@ex:a]", &works, &CitationStyle::numbers(), &words).unwrap();
    assert_eq!(found.references().len(), 1);
}

#[test]
fn bib015_nocite_fills_the_list() {
    let found = cited(r"[@who]\nocite{*}", CitationStyle::numbers());
    let keys: Vec<_> = found.references().iter().map(|r| r.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "who",
            "knuth84",
            "lamport78",
            "lamport82",
            "acm82",
            "gödel29"
        ]
    );
    assert!(found.references()[3].places.is_empty());
    let found = cited(r"\nocite{*}", CitationStyle::author_year());
    let keys: Vec<_> = found.references().iter().map(|r| r.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "acm82",
            "gödel29",
            "knuth84",
            "lamport78",
            "lamport82",
            "who"
        ]
    );
}

#[test]
fn bib020_the_list_says_what_is_known() {
    let found = cited(r"\nocite{*}", CitationStyle::numbers());
    let lines: Vec<_> = found.references().iter().map(Reference::plain).collect();
    assert_eq!(
        lines,
        [
            "Donald E. Knuth. The TeXbook. Reading, Mass.: Addison-Wesley, 1984.",
            "Leslie Lamport. “Time, Clocks, and the Ordering of Events in a Distributed System”. In: \
            Communications of the ACM 21.7 (1978), pp. 558–565. DOI: 10.1145/359545.359563.",
            "Leslie Lamport, Robert Shostak, and Marshall Pease. “The Byzantine Generals Problem”. In: ACM \
            Transactions. Ed. by Jan van der Berg and J. Müller. ACM, 1982, pp. 382–401.",
            "Jan van der Berg and J. Müller (eds.). ACM Transactions. ACM, 1982.",
            "Kurt Gödel. “Über die Vollständigkeit”. PhD thesis. Universität Wien, 1929.",
            "World Health Organization. Data. Nov 2025. https://www.who.int/data (visited on 2 Mar 2026).",
        ]
    );
    let years = cited(r"\nocite{knuth84,acm82}", CitationStyle::author_year());
    assert_eq!(
        years.list(),
        "van der Berg, Jan, and J. Müller (eds.) (1982). ACM Transactions. ACM.\n\
        Knuth, Donald E. (1984). The TeXbook. Reading, Mass.: Addison-Wesley."
    );
    assert!(found.references()[0].markdown().contains("*The TeXbook*"));
    let link = "[10.1145/359545.359563](<https://doi.org/10.1145/359545.359563>)";
    assert!(found.references()[1].markdown().contains(link));
}

#[test]
fn bib021_an_address_is_a_link_only_if_it_is_safe() {
    let link = |field: &str, text: &str| {
        let mut works = Bibliography::new();
        works
            .add(Entry::new("a", EntryKind::Online).with(field, text))
            .unwrap();
        let words = CitationWords::default();
        let found = Cited::read(r"\nocite{a}", &works, &CitationStyle::numbers(), &words).unwrap();
        found.references()[0]
            .pieces
            .iter()
            .find_map(|p| p.link.clone())
    };
    assert_eq!(
        link("url", "https://a.example/x_(y)").as_deref(),
        Some("https://a.example/x_(y)")
    );
    for bad in [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "https://a.example/ b",
        "https://a.example/\u{202e}x",
        "https://a.example/<b>",
        "www.a.example",
    ] {
        assert_eq!(link("url", bad), None, "{bad}");
    }
    assert_eq!(
        link("doi", "10.1002/(SICI)1097<1::AID>3").as_deref(),
        Some("https://doi.org/10.1002/(SICI)1097%3C1::AID%3E3")
    );
    assert_eq!(link("doi", "https://evil.example/10.1/x"), None);
    assert_eq!(
        link("eprint", "2101.00001").as_deref(),
        Some("https://arxiv.org/abs/2101.00001")
    );
}

#[test]
fn bib022_words_can_be_of_another_language() {
    let words = CitationWords {
        and: "und".into(),
        page: "S.".into(),
        pages: "S.".into(),
        ordinals: ".".into(),
        edition: "{number} Aufl.".into(),
        ..CitationWords::default()
    };
    let mut works = Bibliography::new();
    let entry = Entry::new("a", EntryKind::Book)
        .author(Person::new("A.", "B"))
        .author(Person::new("C.", "D"))
        .with("title", "T")
        .with("edition", "2");
    works.add(entry).unwrap();
    let found = Cited::read("[@a, S. 3]", &works, &CitationStyle::numbers(), &words).unwrap();
    assert_eq!(shown(found.unlinked()), "[1, S. 3]");
    assert_eq!(found.references()[0].plain(), "A. B und C. D. T. 2. Aufl.");
    let english = CitationWords::default();
    let all = [1, 2, 3, 4, 11, 12, 21, 113].map(|n| english.ordinal(n));
    assert_eq!(
        all,
        ["1st", "2nd", "3rd", "4th", "11th", "12th", "21st", "113th"]
    );
}

#[test]
fn bib030_what_is_written_reads_the_same() {
    let limits = BibliographyLimits::default();
    let first = works();
    let file = first.to_bibtex();
    let again = Bibliography::read(&file, &limits).unwrap();
    assert_eq!(again.faults, []);
    // The containing work moves behind its parts.
    for entry in first.entries() {
        let other = again.bibliography.get(entry.key()).unwrap();
        assert_eq!(entry.authors(), other.authors());
        assert_eq!(entry.issued(), other.issued());
        assert_eq!(entry.field("title"), other.field("title"));
    }
    let odd = r#"50% {of} $5 & _x_ #1 \cmd ~ ^ a--b `` '' "q""#;
    let mut works = Bibliography::new();
    let entry = Entry::new("o", EntryKind::Report)
        .author(Person::new("A and B", "O'Neil, Sons"))
        .author(Person::organization("Barnes and Noble"))
        .date("2019-03-12")
        .with("title", odd)
        .with("url", "https://a.example/%7Bx_y");
    works.add(entry.clone()).unwrap();
    let again = Bibliography::read(&works.to_bibtex(), &limits).unwrap();
    assert_eq!(again.faults, []);
    let other = again.bibliography.get("o").unwrap();
    assert_eq!(other.field("title"), Some(odd));
    assert_eq!(other.field("url"), entry.field("url"));
    assert_eq!(other.authors(), entry.authors());
    assert_eq!(other.issued(), entry.issued());
    let one = first.bibtex_of(["lamport82"]);
    assert!(
        one.find("@inproceedings") < one.find("@proceedings"),
        "{one}"
    );
    assert!(!one.contains("knuth84"));
}
