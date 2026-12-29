//! The log without a window.

#![allow(clippy::unwrap_used)]

use super::*;

fn log(limits: LogLimits) -> Log {
    let mut log = Log::new(limits);
    for (level, source, text) in [
        (LogLevel::Info, "api", "Started"),
        (LogLevel::Debug, "api", "Connection to Cache opened"),
        (LogLevel::Warning, "mail", "Slow answer"),
        (
            LogLevel::Error,
            "api",
            "No connection\n  at send\n  at main",
        ),
    ] {
        log.push(&LogEntry::new(level, text).source(source));
    }
    log
}

fn text(source: &str) -> String {
    let mut log = Log::default();
    let number = log.push(&LogEntry::new(LogLevel::Info, source));
    log.line(number).unwrap().text().to_owned()
}

#[test]
fn log001_lines_keep_their_number_and_order() {
    let log = log(LogLimits::default());
    assert_eq!(log.shown(), &[1, 2, 3, 4]);
    let last = log.line(4).unwrap();
    assert_eq!((last.first(), last.more()), ("No connection", 2));
    assert_eq!((last.number(), last.source(), last.cut()), (4, "api", 0));
    assert!(log.line(0).is_none() && log.line(5).is_none());
    assert_eq!(log.count(LogLevel::Error), 1);
}

#[test]
fn log002_the_oldest_lines_make_room() {
    let few = LogLimits {
        lines: 2,
        ..LogLimits::default()
    };
    let mut all = log(few);
    assert_eq!(all.shown(), &[3, 4]);
    assert!(all.line(2).is_none());
    assert_eq!(all.count(LogLevel::Info), 0);
    all.clear();
    assert_eq!((all.lines().len(), all.arrived()), (0, 4));
    assert_eq!(all.push(&LogEntry::new(LogLevel::Info, "again")), 5);
    assert_eq!(all.line(5).unwrap().text(), "again");
    let small = LogLimits {
        bytes: 20,
        ..LogLimits::default()
    };
    // The last line alone is above the limit and stays.
    assert_eq!(log(small).shown(), &[4]);
}

#[test]
fn log012_a_long_entry_is_cut_and_says_so() {
    let limits = LogLimits {
        entry_bytes: 5,
        ..LogLimits::default()
    };
    let mut log = Log::new(limits);
    let number = log.push(&LogEntry::new(LogLevel::Info, "abcdé and more"));
    let line = log.line(number).unwrap();
    assert_eq!((line.text(), line.cut()), ("abcd", 11));
}

#[test]
fn log010_nothing_steers_and_nothing_hides() {
    for (from, to) in [
        ("\u{1b}[1;31mred\u{1b}[0m plain", "red plain"),
        (
            "\u{1b}]8;;https://evil.example\u{1b}\\link\u{1b}]8;;\u{7}!",
            "‹…›link!",
        ),
        // What is not finished hides nothing.
        ("\u{1b}[12\nnext", "12\nnext"),
        ("\u{1b}[10.0.0.1m", "10.0.0.1m"),
        ("user \u{1b}]evil from 10.0.0.1", "user evil from 10.0.0.1"),
        ("\u{1b}]0;title\nnext", "0;title\nnext"),
        ("user \u{1b}]evil\u{7}.", "user ‹…›."),
        ("\u{1b}(Bplain\u{1b}#8 \u{1b}cx\u{1b}é", "plain xé"),
        ("\u{1b}", ""),
        ("a\r\nb\rc\n", "a\nb\nc"),
        ("\tat main\n", "    at main"),
        ("invoice\u{202e}fdp.exe", "invoice‹U+202E›fdp.exe"),
        ("bell\u{7} null\0x", "bell‹U+0007› null‹U+0000›x"),
        ("Größe 漢字", "Größe 漢字"),
    ] {
        assert_eq!(text(from), to, "{from:?}");
    }
    let mut log = Log::default();
    let entry = LogEntry::new(LogLevel::Info, "x")
        .time("12:00\n\u{1b}[2J")
        .source("a\nb");
    let number = log.push(&entry);
    let line = log.line(number).unwrap();
    assert_eq!((line.time(), line.source()), ("12:00", "a b"));
}

#[test]
fn log003_the_filter_holds_for_old_and_new_lines() {
    let filters = [
        (LogLevel::Warning, None, "", false, &[3, 4][..], &[][..]),
        (LogLevel::Trace, Some("api"), "", false, &[1, 2, 4], &[]),
        (
            LogLevel::Trace,
            None,
            "CONNECTION",
            false,
            &[1, 2, 3, 4],
            &[2, 4],
        ),
        (
            LogLevel::Trace,
            None,
            " connection ",
            true,
            &[2, 4],
            &[2, 4],
        ),
        (LogLevel::Trace, None, "mail", true, &[3], &[3]),
        (LogLevel::Trace, None, "  ", true, &[1, 2, 3, 4], &[]),
        (LogLevel::Error, Some("mail"), "", false, &[], &[]),
    ];
    for (least, source, query, only_matches, shown, found) in filters {
        let filter = LogFilter {
            least,
            source: source.map(String::from),
            query: query.into(),
            only_matches,
        };
        // Set before the lines arrive, and after.
        let mut before = Log::default();
        before.set_filter(filter.clone());
        let mut after = log(LogLimits::default());
        for line in after.lines() {
            let entry = LogEntry::new(line.level(), line.text()).source(line.source());
            before.push(&entry);
        }
        after.set_filter(filter);
        for log in [&before, &after] {
            assert_eq!(*log.shown(), shown, "{:?}", log.filter());
            assert_eq!(*log.found(), found, "{:?}", log.filter());
        }
    }
}

#[test]
fn log004_places_are_found_whatever_the_case() {
    assert_eq!(matches("Error: no ERROR", "error", 9), [0..5, 10..15]);
    assert_eq!(matches("aaaa", "aa", 9), [0..2, 2..4]);
    assert_eq!(matches("ÄÖÜ äöü", "öü", 9), [2..6, 9..13]);
    assert_eq!(matches("İstanbul", "stan", 9).first(), Some(&(2..6)));
    assert_eq!(matches("aaaa", "a", 2).len(), 2);
    assert!(matches("abc", " ", 9).is_empty());
}

/// Xorshift: the same numbers in every run.
fn next(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    usize::try_from(*seed >> 16).unwrap()
}

#[test]
fn log004_a_search_reads_each_line_once() {
    // Each letter looks like the start of the query, and none is.
    let mut log = Log::default();
    for _ in 0..200 {
        log.push(&LogEntry::new(LogLevel::Info, "a".repeat(16_000)));
    }
    log.set_filter(LogFilter {
        query: "a".repeat(199) + "b",
        ..LogFilter::default()
    });
    assert!(log.found().is_empty());
    assert_eq!(matches("aabaaabaab", "aab", 9), [0..3, 4..7, 7..10]);
    assert_eq!(matches("aaaa", "aa", 9), [0..2, 2..4]);
}

/// The lists that grow and shrink with each line are those that a fresh look gives.
#[test]
fn log003_the_lists_are_right_after_any_history() {
    let parts = [
        "a", "B", "\u{1b}", "[", "]", "3m", "\n", "\t", "\u{202e}", "é", " ",
    ];
    let mut seed = 0x5eed;
    for _ in 0..200 {
        let limits = LogLimits {
            lines: next(&mut seed) % 12 + 1,
            bytes: next(&mut seed) % 200 + 1,
            entry_bytes: next(&mut seed) % 30,
        };
        let mut log = Log::new(limits);
        for _ in 0..40 {
            let count = next(&mut seed) % 12;
            let text: String = (0..count)
                .map(|_| parts[next(&mut seed) % parts.len()])
                .collect();
            let level = LogLevel::ALL[next(&mut seed) % 5];
            log.push(&LogEntry::new(level, text).source(parts[next(&mut seed) % 2]));
            if next(&mut seed).is_multiple_of(9) {
                log.set_filter(LogFilter {
                    least: LogLevel::ALL[next(&mut seed) % 5],
                    source: None,
                    query: parts[next(&mut seed) % 2].into(),
                    only_matches: next(&mut seed).is_multiple_of(2),
                });
            }
            let mut fresh = log.clone();
            fresh.set_filter(LogFilter {
                source: Some("none".into()),
                ..LogFilter::default()
            });
            fresh.set_filter(log.filter().clone());
            assert_eq!((fresh.shown(), fresh.found()), (log.shown(), log.found()));
            assert!(log.lines().len() <= limits.lines);
            let bytes: usize = log.lines().map(LogLine::bytes).sum();
            assert!(bytes == log.bytes && (bytes <= limits.bytes || log.lines().len() == 1));
            assert!(
                log.lines()
                    .all(|l| !l.text().contains(['\u{1b}', '\t', '\u{202e}']))
            );
        }
    }
}

#[test]
fn log050_the_debug_output_holds_no_text() {
    let mut log = Log::default();
    let entry = LogEntry::new(LogLevel::Info, "secret").source("secret");
    log.push(&entry);
    let said = format!("{entry:?} {log:?}");
    assert!(!said.contains("secret"), "{said}");
}
