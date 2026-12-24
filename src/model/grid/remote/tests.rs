// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;

use super::*;

const SIZE: usize = 50;

fn limits() -> RemoteLimits {
    RemoteLimits {
        block: SIZE,
        blocks: 6,
        pending: 2,
        rows: 10_000,
    }
}

fn table() -> RemoteRows {
    RemoteRows::new(vec![Id::new("v")], Capabilities::ALL, limits())
}

fn rows(first: usize, count: usize) -> Vec<RemoteRow> {
    (first..first + count)
        .map(|at| RemoteRow {
            id: Id::new(format!("{at}")),
            values: vec![CellValue::Integer(i64::try_from(at).unwrap())],
        })
        .collect()
}

/// The answer of a server that has `total` rows.
fn serve(request: &BlockRequest, total: usize) -> Block {
    let count = total.saturating_sub(request.first).min(request.count);
    Block {
        rows: rows(request.first, count),
        total: Some(total),
    }
}

fn answer_all(t: &mut RemoteRows, asked: &RemoteRequests, total: usize) {
    for request in &asked.load {
        let _ = t.answer(request.request_id, serve(request, total)).unwrap();
    }
}

fn firsts(asked: &RemoteRequests) -> Vec<usize> {
    asked.load.iter().map(|r| r.first).collect()
}

fn invariants(t: &RemoteRows) {
    let held = t.held_blocks();
    let spare = t.blocks.keys().filter(|n| !held.contains(n)).count();
    assert!(spare <= t.limits.blocks, "{spare}");
    assert!(t.open.len() <= t.limits.blocks);
    assert!(t.failed.len() <= MOST_FAILURES);
    assert!(t.len() <= t.limits.rows);
    let mut seen = BTreeSet::new();
    for (number, block) in &t.blocks {
        assert!(block.len() <= t.limits.block);
        for (offset, row) in block.iter().enumerate() {
            let Some(row) = row else { continue };
            assert!(seen.insert(&row.id), "{} twice", row.id);
            assert_eq!(t.places.get(&row.id), Some(&(number * SIZE + offset)));
        }
    }
    assert_eq!(seen.len(), t.places.len());
}

#[test]
fn gdp001_and_gdp002_blocks_are_asked_once_with_the_next_one() {
    let mut t = table();
    assert_eq!(t.len(), SIZE, "one block of placeholders");
    let asked = t.need(0, 20);
    assert_eq!(firsts(&asked), [0, 50]);
    assert!(t.need(0, 20).load.is_empty(), "they are on their way");
    answer_all(&mut t, &asked, 120);
    assert_eq!((t.len(), t.loaded_rows()), (120, 100));
    let asked = t.need(100, 20);
    assert_eq!(firsts(&asked), [100], "nothing after the end");
    assert_eq!(asked.load[0].count, 20);
    invariants(&t);
}

#[test]
fn gdp003_answers_in_any_order_count_once() {
    let mut t = table();
    let asked = t.need(0, 150);
    for request in asked.load.iter().rev() {
        let done = t.answer(request.request_id, serve(request, 500)).unwrap();
        assert_eq!(done.applied, Applied::Accepted);
    }
    assert_eq!(
        t.loaded_rows(),
        100,
        "unknown total: one block and the next"
    );
    let first = &asked.load[0];
    let again = t.answer(first.request_id, serve(first, 500)).unwrap();
    assert_eq!(again.applied, Applied::Stale);
    assert_eq!(t.fail(first.request_id, "late"), Applied::Stale);
    assert!(t.failures().is_empty());
}

#[test]
fn gdp004_a_new_query_drops_everything() {
    let mut t = table();
    let asked = t.need(0, 10);
    let mut config = ViewConfig::default();
    assert!(t.arrange(&config).is_empty(), "the same query");
    config.sort = vec![SortSpec {
        column: Id::new("v"),
        descending: true,
    }];
    let cancelled = t.arrange(&config);
    assert_eq!(cancelled.len(), 2);
    let old = &asked.load[0];
    let late = t.answer(old.request_id, serve(old, 100)).unwrap();
    assert_eq!(late.applied, Applied::Stale);
    assert_eq!((t.loaded_rows(), t.total()), (0, None));
    assert_eq!(t.need(0, 10).load[0].query.sort, config.sort);
    // What the server cannot do is not part of the query.
    let mut dumb = RemoteRows::new(vec![Id::new("v")], Capabilities::default(), limits());
    assert!(dumb.arrange(&config).is_empty());
    assert!(dumb.query().sort.is_empty());
}

#[test]
fn gdp010_blocks_of_the_wrong_size_are_refused() {
    let cases = [
        (rows(0, 51), None, BlockError::TooManyRows),
        (rows(0, 10), Some(100), BlockError::Malformed { row: 10 }),
        (rows(0, 20), Some(5), BlockError::Malformed { row: 5 }),
        (rows(0, 1), Some(0), BlockError::Malformed { row: 0 }),
    ];
    for (rows, total, expected) in cases {
        let mut t = table();
        let request = t.need(0, 1).load[0].request_id;
        let error = t.answer(request, Block { rows, total }).unwrap_err();
        assert_eq!(error, expected);
        assert!(t.is_failed(0));
        assert_eq!(t.loaded_rows(), 0);
    }
    let mut t = table();
    let request = t.need(0, 1).load[0].request_id;
    let mut wide = rows(0, 50);
    wide[3].values.push(CellValue::Missing);
    let block = Block {
        rows: wide,
        total: None,
    };
    assert_eq!(
        t.answer(request, block),
        Err(BlockError::Malformed { row: 3 })
    );
    let request = t.retry(0).load[0].request_id;
    let mut twice = rows(0, 50);
    twice[1].id = Id::new("0");
    let block = Block {
        rows: twice,
        total: None,
    };
    let error = t.answer(request, block).unwrap_err();
    assert_eq!(error.code(), "duplicate_id");
}

#[test]
fn gdp011_an_unknown_total_ends_with_a_short_block() {
    let mut t = table();
    let asked = t.need(0, 10);
    for request in &asked.load {
        let block = Block {
            rows: rows(request.first, 50),
            total: None,
        };
        let _ = t.answer(request.request_id, block).unwrap();
    }
    assert_eq!((t.len(), t.total()), (150, None));
    let asked = t.need(100, 10);
    assert_eq!(firsts(&asked), [100, 150]);
    let block = Block {
        rows: rows(100, 7),
        total: None,
    };
    let done = t.answer(asked.load[0].request_id, block).unwrap();
    assert_eq!((t.len(), t.total()), (107, Some(107)));
    assert_eq!(done.cancel, [asked.load[1].request_id], "past the end");
    invariants(&t);
}

#[test]
fn gdp012_a_shrinking_total_drops_the_rows_beyond_it() {
    let mut t = table();
    let asked = t.need(0, 200);
    answer_all(&mut t, &asked, 1000);
    let far = t.need(500, 10);
    let done = t
        .answer(far.load[0].request_id, serve(&far.load[0], 60))
        .unwrap();
    assert_eq!(done.cancel, [far.load[1].request_id]);
    assert_eq!((t.len(), t.loaded_rows()), (60, 60));
    invariants(&t);
    // And growing again, the short block is asked for anew.
    let asked = t.need(50, 10);
    assert!(asked.load.is_empty());
    t.total = Some(80);
    assert_eq!(firsts(&t.need(50, 10)), [50]);
}

#[test]
fn gdp013_an_identity_is_at_one_position() {
    let mut t = table();
    let asked = t.need(0, 10);
    answer_all(&mut t, &asked, 500);
    // A row was inserted on the server: the next block starts with a row of the one before.
    let next = t.need(100, 10);
    let block = Block {
        rows: rows(99, 50),
        total: Some(501),
    };
    let _ = t.answer(next.load[0].request_id, block).unwrap();
    invariants(&t);
    assert!(!t.is_loaded(50), "the older block is out of date");
    assert!(t.is_loaded(100));
    // It comes back with a row of the newer block again: broken, not a loop.
    let again = t.need(50, 10);
    let request = again.load.iter().find(|r| r.first == 50).unwrap();
    let mut broken = serve(request, 501);
    broken.rows[49] = rows(99, 1).remove(0);
    let error = t.answer(request.request_id, broken).unwrap_err();
    assert_eq!(error.code(), "duplicate_id");
    assert!(
        t.need(50, 10).load.iter().all(|r| r.first != 50),
        "no new request"
    );
    invariants(&t);
}

#[test]
fn gdp005_and_gdp021_memory_stays_within_the_limits() {
    let mut t = table();
    let mut open = BTreeSet::new();
    for step in 0..100 {
        let asked = t.need(step * 97 % 9000, 10);
        open.extend(asked.load.iter().map(|r| r.request_id));
        for id in &asked.cancel {
            assert!(open.remove(id));
        }
        invariants(&t);
        if step % 2 == 0 {
            answer_all(&mut t, &asked, 9000);
            for request in &asked.load {
                open.remove(&request.request_id);
            }
        }
        assert_eq!(open.len(), t.open.len());
    }
    // Far more than is kept, and more rows than are offered.
    let asked = t.need(0, usize::MAX);
    assert!(asked.load.len() <= 6);
    let _ = t.need(usize::MAX, usize::MAX);
    let request = t.need(8000, 1).load.first().map(|r| r.request_id);
    if let Some(request) = request {
        let block = Block {
            rows: Vec::new(),
            total: Some(usize::MAX),
        };
        assert!(t.answer(request, block).is_err());
    }
    let mut t = table();
    let request = t.need(0, 1).load[0].request_id;
    let block = Block {
        rows: rows(0, 50),
        total: Some(usize::MAX),
    };
    let _ = t.answer(request, block).unwrap();
    assert_eq!((t.len(), t.total()), (10_000, Some(usize::MAX)));
}

#[test]
fn gdp020_limits_outside_their_ranges_become_the_nearest() {
    let none = RemoteLimits {
        block: 0,
        blocks: 0,
        pending: usize::MAX,
        rows: 0,
    };
    let t = RemoteRows::new(Vec::new(), Capabilities::ALL, none);
    let l = t.limits();
    assert_eq!((l.block, l.blocks, l.pending, l.rows), (50, 6, 1000, 1));
    assert_eq!(t.len(), 1);
}

fn change(row: usize, after: i64) -> CellChange {
    CellChange {
        row: Id::new(format!("{row}")),
        column: Id::new("v"),
        before: CellValue::Integer(i64::try_from(row).unwrap()),
        after: CellValue::Integer(after),
    }
}

#[test]
fn gdp022_and_gdp030_held_rows_stay_and_accepted_values_are_written() {
    let mut t = table();
    let asked = t.need(0, 10);
    answer_all(&mut t, &asked, 9000);
    t.hold(&[change(3, -3)]).unwrap();
    t.hold(&[change(3, -4), change(60, -5)]).unwrap();
    let error = t.hold(&[change(7, 0)]).unwrap_err();
    assert_eq!(error.code(), "limit_exceeded");
    assert_eq!(t.pending(), [Id::new("3"), Id::new("60")]);
    for step in 1..20 {
        let asked = t.need(step * 400, 10);
        answer_all(&mut t, &asked, 9000);
    }
    assert!(t.is_loaded(3) && t.is_loaded(60), "held");
    assert!(!t.is_loaded(100));
    invariants(&t);
    let open = t.need(8500, 10);
    let cancelled = t.accept(&[change(3, -3)]);
    assert_eq!(cancelled.len(), open.load.len());
    let late = &open.load[0];
    let late = t.answer(late.request_id, serve(late, 9000)).unwrap();
    assert_eq!(late.applied, Applied::Stale);
    assert_eq!(t.value(3, &Id::new("v")), CellValue::Integer(-3));
    assert_eq!(t.pending().len(), 2, "a second edit of the row is open");
    t.reject(&[change(3, -4), change(60, -5)]);
    assert!(t.pending().is_empty());
    assert_eq!(t.value(60, &Id::new("v")), CellValue::Integer(60));
    invariants(&t);
}

#[test]
fn gdp040_and_gdp041_a_failed_block_is_retried_alone() {
    let mut t = table();
    let asked = t.need(0, 10);
    let _ = t
        .answer(asked.load[0].request_id, serve(&asked.load[0], 8000))
        .unwrap();
    assert_eq!(
        t.fail(asked.load[1].request_id, "x".repeat(999)),
        Applied::Accepted
    );
    let failures = t.failures();
    assert_eq!((failures[0].first, failures[0].count), (50, 50));
    let FailureReason::Host(reason) = &failures[0].reason else {
        panic!("{failures:?}");
    };
    assert_eq!(reason.len(), MOST_REASON);
    assert!(t.is_failed(50) && !t.is_failed(0));
    assert!(t.need(50, 10).load.iter().all(|r| r.first != 50));
    assert!(t.retry(0).load.is_empty(), "that one did not fail");
    assert_eq!(firsts(&t.retry(73)), [50]);
    assert!(t.failures().is_empty() && !t.is_failed(50));
    for step in 0..40 {
        let asked = t.need(step * 100, 1);
        for request in &asked.load {
            let _ = t.fail(request.request_id, "down");
        }
        invariants(&t);
    }
    assert_eq!(t.failures().len(), MOST_FAILURES);
}

/// Numbers from a seed, so that a failing order can be found again.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n.max(1)).unwrap()).unwrap()
    }
}

#[test]
fn gdp003_random_orders_of_good_and_bad_answers_never_break_the_cache() {
    for seed in 1..200 {
        let mut dice = Dice(seed);
        let mut t = table();
        let mut waiting: Vec<BlockRequest> = Vec::new();
        let mut current: BTreeSet<RequestId> = BTreeSet::new();
        let mut total = 2_000;
        for _ in 0..200 {
            let mut asked = RemoteRequests::default();
            match dice.below(8) {
                0 | 1 => asked = t.need(dice.below(2_100), 1 + dice.below(120)),
                2 => asked = t.retry(dice.below(2_100)),
                3 => total = dice.below(2_500),
                4 => {
                    let sort = (dice.below(2) == 0).then(|| SortSpec {
                        column: Id::new("v"),
                        descending: true,
                    });
                    let config = ViewConfig {
                        sort: sort.into_iter().collect(),
                        ..ViewConfig::default()
                    };
                    asked.cancel = t.arrange(&config);
                }
                5 if t.loaded_rows() > 0 => {
                    let row = t.places.keys().nth(dice.below(t.loaded_rows())).cloned();
                    let change = change(row.unwrap().as_str().parse().unwrap_or(0), 1);
                    let changes = [change];
                    if t.hold(&changes).is_ok() && dice.below(2) == 0 {
                        asked.cancel = t.accept(&changes);
                    } else {
                        t.reject(&changes);
                    }
                }
                _ if !waiting.is_empty() => {
                    let request = waiting.swap_remove(dice.below(waiting.len()));
                    let open = current.remove(&request.request_id);
                    let mut block = serve(&request, total);
                    if dice.below(3) == 0 {
                        block.total = None;
                    }
                    match dice.below(10) {
                        0 => block.rows.truncate(dice.below(50)),
                        1 => block.rows = rows(request.first + dice.below(60), 50),
                        2 => block.rows.extend(rows(9_000, 1)),
                        _ => {}
                    }
                    match t.answer(request.request_id, block) {
                        Ok(done) => {
                            assert_eq!(done.applied == Applied::Accepted, open, "seed {seed}");
                            asked.cancel = done.cancel;
                        }
                        Err(_) => assert!(open),
                    }
                    // An answer can come twice.
                    if dice.below(5) == 0 {
                        waiting.push(request);
                    }
                }
                _ => {}
            }
            for id in asked.cancel {
                current.remove(&id);
            }
            for request in asked.load {
                current.insert(request.request_id);
                waiting.push(request);
            }
            assert_eq!(current.len(), t.open.len(), "seed {seed}");
            invariants(&t);
        }
    }
}

#[test]
fn gdp005_a_retry_keeps_the_limit_of_open_requests() {
    let mut t = table();
    let asked = t.need(0, 1);
    let _ = t.fail(asked.load[0].request_id, "no answer");
    // The other answer tells the length of the table.
    let answered = t.answer(asked.load[1].request_id, serve(&asked.load[1], 10_000));
    assert!(answered.is_ok());
    // Requests far from the failed block fill the limit.
    let far = t.need(1_000, 250);
    assert_eq!((far.load.len(), t.open.len()), (6, 6));
    let asked = t.retry(0);
    assert_eq!(firsts(&asked), [0]);
    assert_eq!(asked.cancel.len(), 1, "the farthest gives way");
    invariants(&t);
}

#[test]
fn gdp041_a_block_refused_after_rows_moved_can_be_retried() {
    let mut t = table();
    let asked = t.need(0, 60);
    answer_all(&mut t, &asked, 200);
    // The server puts a row at the top: every row moves one place down.
    let moved = |request: &BlockRequest| {
        let new = RemoteRow {
            id: Id::new("new"),
            values: vec![CellValue::Missing],
        };
        let mut all = vec![new];
        all.extend(rows(0, 200));
        Block {
            rows: all[request.first..request.first + request.count].to_vec(),
            total: Some(201),
        }
    };
    let next = t.need(100, 1);
    let request = &next.load[0];
    assert_eq!(request.first, 100);
    let _ = t.answer(request.request_id, moved(request)).unwrap();
    let again = t.need(50, 1);
    let request = again.load.iter().find(|r| r.first == 50).unwrap();
    let refused = t.answer(request.request_id, moved(request));
    assert!(matches!(refused, Err(BlockError::Duplicate { .. })));
    let retried = t.retry(50);
    let request = &retried.load[0];
    let answer = t.answer(request.request_id, moved(request));
    assert_eq!(answer.map(|a| a.applied), Ok(Applied::Accepted));
    assert!(t.failures().is_empty() && !t.is_failed(50));
    invariants(&t);
}
