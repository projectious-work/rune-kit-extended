//! `log-view@v1`, the part without a view: keeping, cleaning, filtering and searching lines.

use rune_kit_extended::model::log::{Log, LogEntry, LogFilter, LogLevel, LogLimits, matches};

fn limits(lines: usize, bytes: usize, entry_bytes: usize) -> LogLimits {
    LogLimits {
        lines,
        bytes,
        entry_bytes,
    }
}

fn small(lines: usize) -> Log {
    Log::new(limits(lines, 1_000_000, 100_000))
}

fn info(text: &str) -> LogEntry {
    LogEntry::new(LogLevel::Info, text)
}

fn kept(log: &Log) -> Vec<u64> {
    log.lines().map(|line| line.number()).collect()
}

fn shown(log: &Log) -> Vec<u64> {
    log.shown().iter().copied().collect()
}

fn found(log: &Log) -> Vec<u64> {
    log.found().iter().copied().collect()
}

/// The text that the log makes of this one.
fn clean(text: &str) -> String {
    let mut log = small(1);
    log.push(&info(text));
    log.line(1).unwrap().text().to_owned()
}

fn query(words: &str) -> LogFilter {
    LogFilter {
        query: words.to_owned(),
        ..LogFilter::default()
    }
}

/// `LOG-001`, J1.1: numbers rise by one from 1 and are not used again, also after `clear`.
#[test]
fn log001_numbers_rise_and_are_never_used_again() {
    let mut log = small(2);
    for expected in 1..=3 {
        assert_eq!(log.push(&info("words")), expected);
    }
    assert_eq!(kept(&log), [2, 3]);
    assert!(log.line(1).is_none());
    assert_eq!(log.line(3).unwrap().number(), 3);
    log.clear();
    assert!(kept(&log).is_empty() && shown(&log).is_empty());
    assert_eq!(log.push(&info("words")), 4);
    assert_eq!(kept(&log), [4]);
}

/// `LOG-002`, J1.1: the oldest lines go when there are more than the limit, and the counts of the
/// levels fit.
#[test]
fn log002_the_oldest_lines_go_above_the_number_of_lines() {
    let mut log = small(3);
    for level in [LogLevel::Error, LogLevel::Info, LogLevel::Error] {
        log.push(&LogEntry::new(level, "words"));
    }
    assert_eq!(kept(&log), [1, 2, 3]);
    assert_eq!(log.count(LogLevel::Error), 2);
    log.push(&LogEntry::new(LogLevel::Trace, "words"));
    assert_eq!(kept(&log), [2, 3, 4]);
    let counts = LogLevel::ALL.map(|level| log.count(level));
    // Trace, Debug, Info, Warning, Error.
    assert_eq!(counts, [1, 0, 1, 0, 1]);
}

/// `LOG-002`: the same above the number of bytes. The contract does not say what counts: this takes
/// the bytes of time, source and text. The newest line stays in any case.
#[test]
fn log002_the_oldest_lines_go_above_the_bytes() {
    let mut log = Log::new(limits(100, 30, 1_000));
    for _ in 0..3 {
        log.push(&info("0123456789"));
    }
    assert_eq!(kept(&log), [1, 2, 3], "30 bytes are allowed");
    log.push(&info("x"));
    assert_eq!(kept(&log), [2, 3, 4], "31 bytes are not");
    log.push(&info(&"y".repeat(200)));
    assert_eq!(kept(&log), [5]);
    assert_eq!(log.line(5).unwrap().text().len(), 200);
}

/// `LOG-002`: the supplied limits.
#[test]
fn log002_the_supplied_limits_are_those_of_the_catalog() {
    let supplied = LogLimits::default();
    assert_eq!(
        (supplied.lines, supplied.bytes, supplied.entry_bytes),
        (20_000, 16_777_216, 16_384)
    );
}

fn mixed() -> Vec<LogEntry> {
    vec![
        LogEntry::new(LogLevel::Trace, "door opens").source("house"),
        LogEntry::new(LogLevel::Warning, "door squeaks").source("house"),
        LogEntry::new(LogLevel::Error, "window breaks").source("garden"),
        LogEntry::new(LogLevel::Error, "roof leaks").source("doormat"),
        LogEntry::new(LogLevel::Info, "first\nthe door again").source("garden"),
    ]
}

/// `LOG-003`, J1.2: level, source and query select the same lines, whether they are set before or
/// after the lines arrive.
#[test]
fn log003_a_filter_applies_to_all_kept_lines() {
    let base = LogFilter::default;
    let cases = [
        (base(), vec![1, 2, 3, 4, 5]),
        (
            LogFilter {
                least: LogLevel::Warning,
                ..base()
            },
            vec![2, 3, 4],
        ),
        (
            LogFilter {
                source: Some("garden".to_owned()),
                ..base()
            },
            vec![3, 5],
        ),
        (
            LogFilter {
                least: LogLevel::Error,
                source: Some("garden".to_owned()),
                ..base()
            },
            vec![3],
        ),
        (
            LogFilter {
                only_matches: true,
                ..query("door")
            },
            vec![1, 2, 4, 5],
        ),
        (query("door"), vec![1, 2, 3, 4, 5]),
        // Without a query there is nothing to match.
        (
            LogFilter {
                only_matches: true,
                ..base()
            },
            vec![1, 2, 3, 4, 5],
        ),
    ];
    for (filter, expected) in cases {
        let mut before = small(100);
        before.set_filter(filter.clone());
        let mut after = small(100);
        for entry in mixed() {
            before.push(&entry);
            after.push(&entry);
        }
        after.set_filter(filter.clone());
        assert_eq!(shown(&before), expected, "{filter:?}");
        assert_eq!(shown(&after), expected, "{filter:?}");
        assert_eq!(after.filter(), &filter);
        assert_eq!(found(&before), found(&after));
    }
}

/// `LOG-003`: of full logs the dropped lines are shown no more.
#[test]
fn log003_dropped_lines_are_shown_no_more() {
    let mut log = small(3);
    log.set_filter(query("door"));
    for entry in mixed() {
        log.push(&entry);
    }
    assert_eq!(shown(&log), [3, 4, 5]);
    assert_eq!(found(&log), [4, 5]);
}

/// `LOG-004`: the search looks in the source and in the whole text, whatever the case.
#[test]
fn log004_the_search_looks_in_source_and_text() {
    let mut log = small(100);
    for entry in mixed() {
        log.push(&entry);
    }
    for (words, expected) in [
        ("door", vec![1, 2, 4, 5]),
        ("DOOR", vec![1, 2, 4, 5]),
        ("  door\t", vec![1, 2, 4, 5]),
        ("the door", vec![5]),
        ("garden", vec![3, 5]),
        ("nowhere", vec![]),
        ("", vec![]),
        ("   ", vec![]),
    ] {
        log.set_filter(query(words));
        assert_eq!(found(&log), expected, "{words:?}");
    }
    log.push(&info("Der ÄRGER mit der Tür"));
    log.set_filter(query("ärger"));
    assert_eq!(found(&log), [6]);
}

/// `LOG-004`: letters after the 200th one of a query do not count.
#[test]
fn log004_only_200_letters_of_a_query_count() {
    let mut log = small(10);
    log.push(&info(&"ä".repeat(200)));
    log.push(&info(&"ä".repeat(199)));
    log.set_filter(query(&format!("{}zzz", "ä".repeat(200))));
    assert_eq!(found(&log), [1]);
}

/// `LOG-004`: matches are ranges of the text that do not overlap, and no more than asked for.
#[test]
fn log004_matches_are_ranges_of_the_text() {
    let text = "Aäaä und AÄAÄAÄ";
    let all = matches(text, "aäaä", 100);
    let parts: Vec<_> = all.iter().map(|range| &text[range.clone()]).collect();
    assert_eq!(parts, ["Aäaä", "AÄAÄ"]);
    assert!(all.windows(2).all(|pair| pair[0].end <= pair[1].start));
    assert_eq!(matches(text, "aäaä", 1).len(), 1);
    assert!(matches(text, "", 100).is_empty());
    assert!(matches(text, "b", 100).is_empty());
    assert_eq!(matches("aaaaa", "aa", 100), [0..2, 2..4]);
}

/// `LOG-004`: a text that looks like the start of the query everywhere is searched to its end.
#[test]
#[allow(clippy::single_range_in_vec_init)]
fn log004_a_text_like_the_query_is_searched_to_its_end() {
    let words = format!("{}b", "a".repeat(199));
    let text = format!("{}b", "a".repeat(100_000));
    assert_eq!(matches(&text, &words, 10), [99_801..100_001]);
    assert!(matches(&"a".repeat(100_000), &words, 10).is_empty());
}

/// `LOG-010`, J1.3: control sequences go; those with words leave the sign for hidden words.
#[test]
fn log010_control_sequences_are_taken_out() {
    for (text, expected) in [
        ("\u{1b}[31mred\u{1b}[0m and \u{1b}[1;4mbold", "red and bold"),
        ("\u{9b}31mred", "red"),
        ("a\u{1b}[2Jb\u{1b}[10;20Hc", "abc"),
        ("\u{1b}]0;a title\u{7}words", "‹…›words"),
        ("\u{1b}]0;a title\u{1b}\\words", "‹…›words"),
        (
            "see \u{1b}]8;;http://x.example\u{1b}\\here\u{1b}]8;;\u{1b}\\.",
            "see ‹…›here.",
        ),
        ("\u{1b}Psecret\u{1b}\\words", "‹…›words"),
    ] {
        assert_eq!(clean(text), expected, "{text:?}");
    }
}

/// `LOG-010`, J1.3: of an unfinished sequence only the start goes, so that no word is hidden.
#[test]
fn log010_an_unfinished_sequence_hides_no_words() {
    for text in [
        "before \u{1b}]0;after the start",
        "before \u{1b}Pafter the start",
        "before \u{1b}]8;;after the start",
    ] {
        let found = clean(text);
        assert!(found.starts_with("before "), "{found:?}");
        assert!(found.ends_with("after the start"), "{found:?}");
        assert!(!found.contains('\u{1b}'), "{found:?}");
        assert!(!found.contains("‹…›"), "{found:?}");
    }
    assert_eq!(clean("before\u{1b}["), "before");
}

/// `LOG-010`: time and source are cleaned too, each from its first 200 bytes.
#[test]
fn log010_time_and_source_are_cleaned_and_short() {
    let mut log = small(10);
    let entry = info("words")
        .time("\u{1b}[31m12:00\u{1b}[0m")
        .source("\u{1b}]0;title\u{7}house");
    log.push(&entry);
    let line = log.line(1).unwrap();
    assert_eq!((line.time(), line.source()), ("12:00", "‹…›house"));
    log.push(&info("words").time("t".repeat(200)).source("s".repeat(201)));
    let line = log.line(2).unwrap();
    assert_eq!(line.time(), "t".repeat(200));
    assert_eq!(line.source(), "s".repeat(200));
}

/// `LOG-011`: hidden signs show their code; spaces at the start stay, those at the end go; time
/// and source become one line.
#[test]
fn log011_hidden_signs_and_spaces() {
    for (text, expected) in [
        ("pay\u{202E}100", "pay‹U+202E›100"),
        ("a\u{0}b", "a‹U+0000›b"),
        ("x ‹U+202E›", "x ‹U+2039›U+202E›"),
        ("    four", "    four"),
        ("end \t \n\n", "end"),
        ("a\tb", "a\tb"),
        ("one\n  two", "one\n  two"),
    ] {
        assert_eq!(clean(text), expected, "{text:?}");
    }
    let mut log = small(10);
    log.push(&info("words").time("12:00\n13:00").source("big\nhouse"));
    let line = log.line(1).unwrap();
    for text in [line.time(), line.source()] {
        assert!(!text.contains('\n'), "{text:?}");
    }
    assert!(line.time().contains("12:00") && line.time().contains("13:00"));
    assert!(line.source().contains("big") && line.source().contains("house"));
}

/// `LOG-012`, J1.3: a text above `entry_bytes` is cut at a character, and the missing bytes are
/// counted.
#[test]
fn log012_a_long_text_is_cut_and_counted() {
    let cut = |entry_bytes: usize, text: &str| {
        let mut log = Log::new(limits(10, 1_000_000, entry_bytes));
        log.push(&info(text));
        let line = log.line(1).unwrap();
        (line.text().to_owned(), line.cut())
    };
    // Seven letters of two bytes each.
    let text = "ä".repeat(7);
    assert_eq!(cut(14, &text), (text.clone(), 0));
    assert_eq!(cut(13, &text), ("ä".repeat(6), 2));
    assert_eq!(cut(12, &text), ("ä".repeat(6), 2));
    assert_eq!(cut(9, &text), ("ä".repeat(4), 6));
    let mut log = Log::new(LogLimits::default());
    log.push(&info(&"x".repeat(60_000)));
    let line = log.line(1).unwrap();
    assert_eq!((line.text().len(), line.cut()), (16_384, 60_000 - 16_384));
}

/// `LOG-020`: a line knows its first line and how many follow.
#[test]
fn log020_a_line_knows_how_many_lines_follow() {
    let mut log = small(10);
    log.push(&info("one\ntwo\nthree"));
    log.push(&info("alone"));
    let line = log.line(1).unwrap();
    assert_eq!((line.first(), line.more()), ("one", 2));
    let line = log.line(2).unwrap();
    assert_eq!((line.first(), line.more()), ("alone", 0));
}

/// `LOG-050`: no debug output holds a text of an entry or a line.
#[test]
fn log050_debug_output_holds_no_text() {
    let entry = info("xyzzy").time("plugh").source("frotz");
    let mut log = small(1);
    log.push(&entry);
    let all = format!("{entry:?} {:?}", log.line(1).unwrap());
    for word in ["xyzzy", "plugh", "frotz"] {
        assert!(!all.contains(word), "{all}");
    }
}
