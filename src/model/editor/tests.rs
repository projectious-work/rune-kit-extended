use super::MarkdownFormat as F;
use super::*;

/// The text with its selection: `|` is the caret, `[` and `]` stand around a selection.
fn read(marked: &str) -> (String, std::ops::Range<usize>) {
    if let Some(at) = marked.find('‸') {
        return (marked.replace('‸', ""), at..at);
    }
    let from = marked.find('⟦').unwrap();
    let to = marked.find('⟧').unwrap() - '⟦'.len_utf8();
    (marked.replace(['⟦', '⟧'], ""), from..to)
}

fn show(text: &str, change: &TextChange) -> String {
    let mut out = change.apply(text);
    let select = &change.select;
    if select.is_empty() {
        out.insert(select.start, '‸');
    } else {
        out.insert(select.end, '⟧');
        out.insert(select.start, '⟦');
    }
    out
}

fn format(marked: &str, format: F) -> String {
    let (text, select) = read(marked);
    show(&text, &apply_format(&text, select, format).unwrap())
}

#[test]
fn mde010_words_get_a_format_and_lose_it() {
    for (before, with, after) in [
        ("a ⟦word⟧ b", F::Bold, "a **⟦word⟧** b"),
        ("a **⟦word⟧** b", F::Bold, "a ⟦word⟧ b"),
        ("a ⟦**word**⟧ b", F::Bold, "a ⟦word⟧ b"),
        ("a ⟦word⟧ b", F::Italic, "a *⟦word⟧* b"),
        ("a **⟦word⟧** b", F::Italic, "a ***⟦word⟧*** b"),
        ("a ***⟦word⟧*** b", F::Bold, "a *⟦word⟧* b"),
        ("a ***⟦word⟧*** b", F::Italic, "a **⟦word⟧** b"),
        ("a _⟦word⟧_ b", F::Italic, "a ⟦word⟧ b"),
        ("⟦word⟧", F::Strikethrough, "~~⟦word⟧~~"),
        ("a **⟦word⟧** b", F::Code, "a **`⟦word⟧`** b"),
        ("a `⟦word⟧` b", F::Bold, "a **`⟦word⟧`** b"),
        ("a ⟦b`c⟧", F::Code, "a ``⟦b`c⟧``"),
        // Spaces at the edges stay outside, or it would not be bold.
        ("a⟦ word ⟧b", F::Bold, "a⟦ **word** ⟧b"),
        // Without a selection it is the word at the caret.
        ("a wo‸rd b", F::Bold, "a **wo‸rd** b"),
        ("a **wo‸rd** b", F::Bold, "a wo‸rd b"),
        ("a ‸ b", F::Bold, "a **‸** b"),
        ("Gr⟦üß⟧e", F::Bold, "Gr**⟦üß⟧**e"),
        // Words within a longer part have its format and can leave it.
        ("on **1‸2 May** at", F::Bold, "on 1‸2 **May** at"),
        ("**foo ⟦bar⟧ baz**", F::Bold, "**foo** ⟦bar⟧ **baz**"),
        ("_foo ⟦bar⟧_", F::Italic, "*foo* ⟦bar⟧"),
        ("**foo ⟦*bar*⟧ baz**", F::Bold, "**foo** ⟦*bar*⟧ **baz**"),
        ("**fo⟦o b⟧ar**", F::Italic, "**fo*⟦o b⟧*ar**"),
        ("**a ‸ b**", F::Bold, "**a** ‸ **b**"),
        // A sign beside a bracket would be a letter, so all of the words lose it.
        ("**foo (⟦bar⟧) baz**", F::Bold, "foo (⟦bar⟧) baz"),
        // Code has no signs in it, and what is partly bold becomes one part.
        ("`⟦foo⟧ bar`", F::Bold, "**`⟦foo⟧ bar`**"),
        ("`foo ⟦bar⟧`", F::Code, "`foo` ⟦bar⟧"),
        ("⟦a **b** c⟧", F::Code, "`⟦a b c⟧`"),
        ("⟦**foo** bar⟧", F::Bold, "**⟦foo bar⟧**"),
        ("**foo**⟦bar⟧", F::Bold, "**foo⟦bar⟧**"),
        ("*foo ⟦bar* baz⟧", F::Bold, "***foo ⟦bar* baz⟧**"),
        // Signs that are letters say nothing.
        ("2 * 3 * ⟦x⟧", F::Italic, "2 * 3 * *⟦x⟧*"),
        ("\\*⟦a⟧\\*", F::Italic, "\\**⟦a⟧*\\*"),
    ] {
        assert_eq!(format(before, with), after, "{before} {with:?}");
    }
}

#[test]
fn mde010_a_format_keeps_links_and_pictures() {
    for (before, with, after) in [
        // Half a link is no link, so the signs go around all of it.
        (
            "the ⟦the [new⟧ plan](url) x",
            F::Bold,
            "the **⟦the [new⟧ plan](url)** x",
        ),
        ("[a ⟦new](url) b⟧", F::Italic, "*[a ⟦new](url) b⟧*"),
        (
            "[the ⟦new⟧ plan](url)",
            F::Bold,
            "[the **⟦new⟧** plan](url)",
        ),
        ("⟦[plan](url)⟧", F::Code, "⟦[`plan`](url)⟧"),
        ("[**a ⟦b⟧**](url)", F::Bold, "[**a** ⟦b⟧](url)"),
        ("**a [b ⟦c⟧](url) d**", F::Bold, "**a** [b ⟦c⟧](url) **d**"),
        ("*a [b* ⟦c⟧](url)", F::Italic, "*a [b* *⟦c⟧*](url)"),
        // An address stands for itself.
        (
            "see https://a.b/⟦c_d⟧, e",
            F::Bold,
            "see **https://a.b/⟦c_d⟧**, e",
        ),
        ("<https://⟦a⟧.b>", F::Italic, "*<https://⟦a⟧.b>*"),
        // This is no link.
        ("\\[a](⟦b⟧)", F::Bold, "\\[a](**⟦b⟧**)"),
        ("`[a](` ⟦b⟧)", F::Bold, "`[a](` **⟦b⟧**)"),
    ] {
        assert_eq!(format(before, with), after, "{before} {with:?}");
    }
    for (kept, with) in [
        ("[o](⟦x⟧)", F::Bold),
        ("[o](x‸y)", F::Bold),
        ("[o](a \"⟦b⟧\")", F::Code),
        ("a ⟦[o](x) b⟧", F::Code),
        ("![a ⟦b⟧](x)", F::Bold),
        ("⟦a ![b](x)⟧", F::Bold),
    ] {
        let (text, select) = read(kept);
        assert_eq!(apply_format(&text, select, with), None, "{kept}");
    }
}

#[test]
fn mde010_a_format_changes_no_word_and_can_be_taken_back() {
    let any = [
        "a", "bc", " ", "é", "**", "*", "_", "~~", "`", "(", ".", "\\", "[",
    ];
    let usual = [
        "a", "bc", " ", " é ", ". ", "**d e**", "*f*", " _g h_ ", "~~i~~", " `j` ",
    ];
    let mut random = Random(0xacce55);
    let words = |text: &str| -> String {
        let signs = |c: &char| !matches!(c, '*' | '_' | '~' | '`' | ' ');
        text.chars().filter(signs).collect()
    };
    let (mut given, mut kept) = (0, 0);
    for round in 0..30_000 {
        let parts = if round % 2 == 0 { &any[..] } else { &usual[..] };
        let text: String = (0..random.below(14))
            .map(|_| parts[random.below(parts.len())])
            .collect();
        let (a, b) = (random.below(text.len() + 1), random.below(text.len() + 1));
        let select = super::change::clean(&text, &(a..b));
        let letters = text[select.clone()].chars().any(char::is_alphanumeric);
        for with in [F::Bold, F::Italic, F::Strikethrough, F::Code] {
            let had = active_formats(&text, select.clone()).has(with);
            let Some(change) = apply_format(&text, select.clone(), with) else {
                // Rather no change than signs that are read as letters.
                kept += usize::from(letters && round % 2 == 1);
                continue;
            };
            let after = change.apply(&text);
            assert_eq!(words(&after), words(&text), "{text:?} {select:?} {with:?}");
            if letters {
                given += 1;
                let has = active_formats(&after, change.select.clone()).has(with);
                assert_ne!(has, had, "{text:?} {select:?} {with:?} {after:?}");
            }
        }
    }
    assert!(given > 40_000 && kept < given / 10, "{given} {kept}");
}

#[test]
fn mde010_a_format_over_lines_is_given_to_each_line() {
    assert_eq!(
        format("- ⟦one\n- two\n\nthree⟧", F::Bold),
        "- **⟦one**\n- **two**\n\n**three⟧**"
    );
    assert_eq!(
        format("⟦**one**\ntwo⟧", F::Bold),
        "⟦**one**\n**two⟧**",
        "what has it keeps it"
    );
}

#[test]
fn mde011_lines_get_a_sign_change_it_and_lose_it() {
    for (before, with, after) in [
        ("Tit‸le", F::Heading(2), "## Tit‸le"),
        ("## Tit‸le", F::Heading(2), "Tit‸le"),
        ("## Tit‸le", F::Heading(1), "# Tit‸le"),
        ("‸", F::BulletList, "- ‸"),
        ("> Tit‸le", F::BulletList, "> - Tit‸le"),
        ("- [x] do‸ne", F::BulletList, "- do‸ne"),
        ("  * in‸ner", F::TaskList, "  - [ ] in‸ner"),
        ("⟦one\n\ntwo⟧", F::NumberedList, "1. ⟦one\n\n2. two⟧"),
        ("⟦- one\n- two⟧", F::NumberedList, "⟦1. one\n2. two⟧"),
        ("⟦one\n\ntwo⟧", F::Quote, "> ⟦one\n> \n> two⟧"),
        ("⟦> one\n> \n> > two⟧", F::Quote, "⟦one\n\n> two⟧"),
    ] {
        assert_eq!(format(before, with), after, "{before} {with:?}");
    }
}

#[test]
fn mde011_code_blocks_take_no_other_format() {
    assert_eq!(
        format("⟦let a;\nlet b;⟧", F::CodeBlock),
        "```\n⟦let a;\nlet b;⟧\n```"
    );
    assert_eq!(format("```rs\nlet ‸a;\n```", F::CodeBlock), "let ‸a;");
    assert_eq!(format("a\n```\nlet ‸a;", F::CodeBlock), "a\nlet ‸a;");
    assert_eq!(format("⟦```⟧", F::CodeBlock), "‸", "an empty open block");
    assert_eq!(
        format("a ```` ⟦b⟧", F::CodeBlock),
        "`````\na ```` ⟦b⟧\n`````"
    );
    let text = "```\nlet a;\n```\nafter";
    for with in [F::Bold, F::Heading(1), F::Quote] {
        assert_eq!(apply_format(text, 6..6, with), None);
        assert!(apply_format(text, 19..19, with).is_some());
    }
    assert!(insert_link(text, 6..6, "x").is_none());
    assert!(insert_image(text, 6..6, "x", "x").is_none());
}

#[test]
fn mde016_the_formats_of_a_selection_are_known() {
    let active = |marked: &str| {
        let (text, select) = read(marked);
        active_formats(&text, select)
    };
    let at = active("## **Ti‸tle**");
    assert!(at.has(F::Bold) && !at.has(F::Italic));
    assert_eq!(at.heading(), Some(2));
    assert!(active("> - [ ] a‸").has(F::Quote));
    assert!(active("> - [ ] a‸").has(F::TaskList));
    assert!(!active("⟦- a\nb⟧").has(F::BulletList));
    assert!(active("```\na‸").has(F::CodeBlock));
    assert_eq!(active("snake_ca‸se_name"), ActiveFormats::default());
    assert_eq!(active("‸"), ActiveFormats::default());
}

#[test]
fn mde013_return_goes_on_with_a_list_or_ends_it() {
    let enter = |marked: &str| {
        let (text, select) = read(marked);
        continue_line(&text, select).map(|c| show(&text, &c))
    };
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(enter("- one‸"), some("- one\n- ‸"));
    assert_eq!(enter("  * o‸ne"), some("  * o\n  * ‸ne"));
    assert_eq!(enter("9) one‸"), some("9) one\n10) ‸"));
    assert_eq!(enter("- [x] one‸"), some("- [x] one\n- [ ] ‸"));
    assert_eq!(enter("> - one‸"), some("> - one\n> - ‸"));
    assert_eq!(enter("a\n- ‸"), some("a\n‸"));
    assert_eq!(enter("> - ‸"), some("> ‸"));
    assert_eq!(enter("> ‸"), some("‸"));
    assert_eq!(enter("one‸"), None);
    assert_eq!(enter("‸- one"), None);
    assert_eq!(enter("```\n- one‸"), None);
}

#[test]
fn mde014_tab_moves_list_items_only() {
    let tab = |marked: &str, out| {
        let (text, select) = read(marked);
        indent_lines(&text, select, out).map(|c| show(&text, &c))
    };
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(tab("- a\n- b‸", false), some("- a\n  - b‸"));
    assert_eq!(tab("1. a\n2. b‸", false), some("1. a\n   2. b‸"));
    assert_eq!(tab("- a\n  - b‸", true), some("- a\n- b‸"));
    assert_eq!(
        tab("- a\n- ⟦b\n  - c⟧", false),
        some("- a\n  - ⟦b\n    - c⟧")
    );
    // Nothing to belong to, or no list: the key moves the focus.
    assert_eq!(tab("- a‸", false), None);
    assert_eq!(tab("- a\n  - b‸", false), None);
    assert_eq!(tab("- a‸", true), None);
    assert_eq!(tab("words‸", false), None);
}

#[test]
fn mde015_links_pictures_and_blocks_come_in_where_they_can_be_read() {
    let link = |marked: &str, to: &str| {
        let (text, select) = read(marked);
        show(&text, &insert_link(&text, select, to).unwrap())
    };
    assert_eq!(
        link("a ⟦b⟧", "https://a.example"),
        "a [⟦b⟧](https://a.example)"
    );
    assert_eq!(link("‸", "a b(c).md"), "[⟦a b(c).md⟧](<a b(c).md>)");
    assert_eq!(link("⟦a\nb⟧", "x>y\n"), "[⟦a b⟧](<x%3Ey>)");
    // A bracket without a partner would end the link, and a sign at the end would keep it open.
    for (words, written) in [
        ("a]b", "a\\]b"),
        ("[a", "\\[a"),
        ("[a]]", "[a]\\]"),
        ("a\\]", "a\\]"),
        ("a\\", "a\\\\"),
        ("`a]b`", "`a]b`"),
    ] {
        assert_eq!(
            link(&format!("⟦{words}⟧"), "x"),
            format!("[⟦{written}⟧](x)")
        );
    }
    for several in ["a\n\nb", "a\n- b", "# a\n# b"] {
        assert_eq!(insert_link(several, 0..several.len(), "x"), None);
    }
    // What a reader takes for a letter would make another address of it.
    assert_eq!(link("⟦a⟧", "j&#97;v&b=1&c"), "[⟦a⟧](j&amp;#97;v&b=1&c)");
    assert_eq!(link("⟦a⟧", "j\\:x"), "[⟦a⟧](j\\\\:x)");
    let image = insert_image("", 0..0, "A [cat]", "cat.png").unwrap();
    assert_eq!(image.insert, "![A \\[cat\\]](cat.png)");
    let block = |marked: &str| {
        let (text, select) = read(marked);
        show(&text, &insert_block(&text, select.start, "---"))
    };
    assert_eq!(block("‸"), "---‸");
    assert_eq!(block("o‸ne\ntwo"), "one\n\n---‸\n\ntwo");
    assert_eq!(block("one\n\n‸\n\ntwo"), "one\n\n---‸\n\ntwo");
    assert_eq!(block("one\n‸\ntwo"), "one\n\n---‸\n\ntwo");
    assert_eq!(block("```\na‸b\n```"), "```\nab\n```\n\n---‸");
    let columns = ["A|1".to_owned(), "B".to_owned()];
    let table = insert_table("x", 1, &columns, 1);
    assert_eq!(
        show("x", &table),
        "x\n\n| ⟦A\\|1⟧ | B |\n| --- | --- |\n|   |   |"
    );
}

#[test]
fn mde060_the_source_shows_its_signs() {
    let text = "# T\n> - a `b` c\n```\n# no\n```\n1. x";
    let signs: Vec<_> = source_signs(text)
        .into_iter()
        .map(|m| (&text[m.range], m.sign))
        .collect();
    use SourceSign::{Code, Heading, Marker};
    assert_eq!(
        signs,
        [
            ("# T", Heading),
            (">", Marker),
            ("- ", Marker),
            ("`b`", Code),
            ("```", Code),
            ("# no", Code),
            ("```", Code),
            ("1. ", Marker),
        ]
    );
}

#[test]
fn mde063_words_and_characters_are_counted() {
    let counts = count_text("# One two\n\n- three's – 4\n");
    assert_eq!((counts.words, counts.characters), (4, 22));
    assert_eq!(count_text(""), TextCounts::default());
}

#[test]
fn a_change_between_two_texts_leads_from_one_to_the_other() {
    for (before, after) in [
        ("", "a"),
        ("abc", "abXc"),
        ("aaa", "aa"),
        ("aé", "aè"),
        ("é", "è"),
        ("xéy", "xy"),
        ("ab", "ba"),
        ("€", "₭"),
    ] {
        let change = TextChange::between(before, after).unwrap();
        assert_eq!(change.apply(before), after, "{before} {after}");
    }
    assert_eq!(TextChange::between("a", "a"), None);
}

#[test]
fn a_place_moves_with_the_text() {
    let change = TextChange {
        range: 2..4,
        insert: "xyz".into(),
        select: 5..5,
    };
    let moved = |at| (change.map(at, false), change.map(at, true));
    assert_eq!(moved(1), (1, 1));
    assert_eq!(moved(2), (2, 5));
    assert_eq!(moved(3), (2, 5));
    assert_eq!(moved(4), (2, 5));
    assert_eq!(moved(5), (6, 6));
}

/// A small generator, so that the runs are the same everywhere.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % n as u64).unwrap()
    }
}

#[test]
fn mde050_no_text_and_no_selection_stops_the_editor() {
    let signs = [
        "a", "é ", "**", "*", "_", "`", "```", "\n", "- ", "> ", "1. ", "# ", "[ ] ", "~~", " ",
        "|", "[", "![", "](", "(", ")", "<h:", "www.b", "\\", "\t", "😀", "\r\n", "~~~",
    ];
    let mut random = Random(0x5eed);
    for _ in 0..6_000 {
        let text: String = (0..random.below(12))
            .map(|_| signs[random.below(signs.len())])
            .collect();
        let (a, b) = (random.below(text.len() + 3), random.below(text.len() + 3));
        #[allow(clippy::reversed_empty_ranges)]
        let select = a..b;
        let check = |change: Option<TextChange>| {
            let Some(change) = change else { return };
            let after = change.apply(&text);
            let (from, to) = (change.select.start, change.select.end);
            assert!(from <= to, "{text:?} {select:?} {change:?}");
            assert!(
                after.is_char_boundary(from) && after.is_char_boundary(to),
                "{text:?} {select:?} {change:?} {after:?}"
            );
        };
        for with in [
            F::Bold,
            F::Italic,
            F::Strikethrough,
            F::Code,
            F::Heading(3),
            F::BulletList,
            F::NumberedList,
            F::TaskList,
            F::Quote,
            F::CodeBlock,
        ] {
            check(apply_format(&text, select.clone(), with));
        }
        check(continue_line(&text, select.clone()));
        check(indent_lines(&text, select.clone(), false));
        check(indent_lines(&text, select.clone(), true));
        check(insert_link(&text, select.clone(), "a b"));
        check(insert_image(&text, select.clone(), "a", "b"));
        check(Some(insert_block(&text, a, "---")));
        check(Some(insert_table(&text, a, &["A".into()], 2)));
        let _ = active_formats(&text, select.clone());
        let mut last = 0;
        for mark in source_signs(&text) {
            assert!(mark.range.start >= last && !text[mark.range.clone()].is_empty());
            last = mark.range.end;
        }
    }
}
