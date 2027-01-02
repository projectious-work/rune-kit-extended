//! `grid-data-providers@v1`: the blocks of a remote table, without a window.

use std::cell::Cell;

use rune_kit_extended::model::base::{Applied, Id, ModelError, RequestId};
use rune_kit_extended::model::grid::{
    Block, BlockError, BlockRequest, Capabilities, CellValue, FailureReason, Filter, RemoteLimits,
    RemoteRow, RemoteRows, RowSource, ViewConfig,
};
use rune_kit_extended::view::grid::DataGridState;

use crate::fixture::{change, column, filter, id, ids, int, sort};

const LIMITS: RemoteLimits = RemoteLimits {
    block: 50,
    blocks: 6,
    pending: 2,
    rows: 100_000,
};

fn remote() -> RemoteRows {
    RemoteRows::new(ids(&["n"]), Capabilities::ALL, LIMITS)
}

/// The rows `first..first + count`, as a server with the rows n0, n1 and so on gives them.
fn block(first: usize, count: usize, total: Option<usize>) -> Block {
    let row = |at: usize| RemoteRow {
        id: id(&format!("n{at}")),
        values: vec![int(i64::try_from(at).unwrap())],
    };
    Block {
        rows: (first..first + count).map(row).collect(),
        total,
    }
}

fn firsts(all: &[BlockRequest]) -> Vec<usize> {
    let mut all: Vec<_> = all.iter().map(|one| one.first).collect();
    all.sort_unstable();
    all
}

/// Hands over an answer that has to be accepted.
fn give(rows: &mut RemoteRows, request: RequestId, block: Block) {
    assert_eq!(
        rows.answer(request, block).unwrap().applied,
        Applied::Accepted
    );
}

fn fail(rows: &mut RemoteRows, request: RequestId, reason: &str) {
    assert_eq!(rows.fail(request, reason), Applied::Accepted);
}

/// A table whose length is known and whose first two blocks are there.
fn known(total: usize) -> RemoteRows {
    let mut rows = remote();
    load(&mut rows, 0, Some(total));
    rows
}

/// Asks for these rows and answers all that is asked for.
fn load(rows: &mut RemoteRows, first: usize, total: Option<usize>) {
    for one in rows.need(first, 10).load {
        let count = total.map_or(one.count, |total| one.count.min(total - one.first));
        give(rows, one.request_id, block(one.first, count, total));
    }
}

/// `GDP-001`, `GDP-002`, J1.1: blocks start at multiples of their size, the next one comes too, and
/// nothing is asked for twice.
#[test]
fn gdp001_blocks_are_asked_for_once() {
    let mut rows = known(500);
    let asked = rows.need(160, 10);
    assert_eq!(firsts(&asked.load), [150, 200]);
    assert!(asked.load.iter().all(|one| one.count == 50) && asked.cancel.is_empty());
    assert!(rows.need(160, 10).load.is_empty(), "both are open");
    give(
        &mut rows,
        asked.load[0].request_id,
        block(asked.load[0].first, 50, Some(500)),
    );
    assert!(
        rows.need(160, 10).load.is_empty(),
        "one is complete, one open"
    );
    fail(&mut rows, asked.load[1].request_id, "offline");
    assert!(
        rows.need(160, 10).load.is_empty(),
        "one is complete, one failed"
    );
    assert_eq!(firsts(&rows.need(190, 70).load), [250, 300]);
}

/// `GDP-002`: where the table ends before it, no further block is asked for.
#[test]
fn gdp002_nothing_is_asked_for_after_the_end() {
    let mut rows = remote();
    load(&mut rows, 0, Some(100));
    assert_eq!(rows.total(), Some(100));
    assert!(rows.need(60, 10).load.is_empty());
}

/// `GDP-003`, J1.2: answers come in any order; a second answer and an unknown one are `Stale`.
#[test]
fn gdp003_answers_come_in_any_order() {
    let mut rows = remote();
    let asked = rows.need(0, 10).load;
    for one in asked.iter().rev() {
        let answered = rows
            .answer(one.request_id, block(one.first, 50, Some(500)))
            .unwrap();
        assert_eq!(answered.applied, Applied::Accepted);
    }
    assert_eq!(rows.loaded_rows(), 100);
    assert_eq!(rows.value(70, &id("n")), int(70));
    for stale in [asked[0].request_id, RequestId(999_999)] {
        let mut other = block(0, 50, Some(500));
        other.rows[0].values = vec![int(-1)];
        assert_eq!(rows.answer(stale, other).unwrap().applied, Applied::Stale);
        assert_eq!(rows.fail(stale, "late"), Applied::Stale);
    }
    assert_eq!(rows.value(0, &id("n")), int(0));
    assert!(rows.failures().is_empty());
}

/// `GDP-004`, J2.1: another query drops blocks, failures and the total and cancels what is open; the
/// late answer is `Stale`. Held edits stay. The same query changes nothing.
#[test]
fn gdp004_another_query_starts_anew() {
    let mut rows = remote();
    load(&mut rows, 0, Some(1_000));
    rows.hold(&[change("n3", "n", int(3), int(4))]).unwrap();
    let asked = rows.need(300, 10).load;
    fail(&mut rows, asked[0].request_id, "offline");
    assert!(rows.arrange(&ViewConfig::default()).is_empty());
    assert_eq!((rows.loaded_rows(), rows.failures().len()), (100, 1));
    let sorted = ViewConfig {
        sort: vec![sort("n", true)],
        ..ViewConfig::default()
    };
    assert_eq!(rows.arrange(&sorted), [asked[1].request_id]);
    assert_eq!(
        (rows.loaded_rows(), rows.total(), rows.failures().len()),
        (0, None, 0)
    );
    assert_eq!(rows.query().sort, sorted.sort);
    let late = rows
        .answer(asked[1].request_id, block(350, 50, None))
        .unwrap();
    assert_eq!(late.applied, Applied::Stale);
    assert_eq!(rows.pending(), [id("n3")]);
    let open: Vec<_> = rows
        .need(0, 10)
        .load
        .iter()
        .map(|one| one.request_id)
        .collect();
    let mut cancelled = rows.reset();
    cancelled.sort_by_key(|one| one.0);
    let mut expected = open;
    expected.sort_by_key(|one| one.0);
    assert_eq!(cancelled, expected);
}

/// `GDP-004`: each part of the query counts: sort, filters and search.
#[test]
fn gdp004_each_part_of_the_query_counts() {
    let none = ViewConfig::default;
    for config in [
        ViewConfig {
            sort: vec![sort("n", false)],
            ..none()
        },
        ViewConfig {
            filters: vec![filter("n", Filter::Present)],
            ..none()
        },
        ViewConfig {
            search: "x".into(),
            ..none()
        },
    ] {
        let mut rows = remote();
        load(&mut rows, 0, Some(1_000));
        rows.arrange(&config);
        assert_eq!(rows.loaded_rows(), 0, "{config:?}");
    }
}

/// `GDP-005`, J1.4: at most six requests are open, the farthest ones are cancelled.
#[test]
fn gdp005_the_farthest_request_is_cancelled() {
    let mut rows = known(10_000);
    let mut open: Vec<BlockRequest> = Vec::new();
    let mut gone = Vec::new();
    for first in [1_000, 2_000, 3_000, 4_000] {
        let asked = rows.need(first, 10);
        gone.extend(asked.cancel.iter().copied());
        open.retain(|one| !asked.cancel.contains(&one.request_id));
        open.extend(asked.load);
        assert!(open.len() <= 6, "{}", open.len());
    }
    // Eight were asked for; the first two are the farthest from 4,000.
    assert_eq!(firsts(&open), [2_000, 2_050, 3_000, 3_050, 4_000, 4_050]);
    assert_eq!(gone.len(), 2);
    for one in gone {
        let late = rows.answer(one, block(1_000, 50, None)).unwrap();
        assert_eq!(late.applied, Applied::Stale);
    }
}

/// `GDP-005`: a retry keeps to the limit as well.
#[test]
fn gdp005_a_retry_keeps_to_the_limit() {
    let mut rows = known(10_000);
    let failed = rows.need(500, 10).load;
    for one in &failed {
        fail(&mut rows, one.request_id, "offline");
    }
    for first in [1_000, 1_100, 1_200] {
        assert!(rows.need(first, 10).cancel.is_empty());
    }
    let again = rows.retry(500);
    assert!(
        again.load.len() <= again.cancel.len(),
        "six were open before"
    );
}

/// `GDP-010`, J3.2: a block that is too long, of another length than its total allows, or with a row
/// of another width is refused, with its code, and counts as failed.
#[test]
fn gdp010_a_wrong_block_is_refused() {
    let mut wide = block(0, 50, Some(500));
    wide.rows[7].values.push(CellValue::Missing);
    let cases = [
        (block(0, 51, Some(500)), "limit_exceeded"),
        (block(0, 49, Some(500)), "invalid_block"),
        (wide, "invalid_block"),
    ];
    for (wrong, code) in cases {
        let mut rows = remote();
        let asked = rows.need(0, 10).load;
        let first = asked.iter().find(|one| one.first == 0).unwrap();
        let error = rows.answer(first.request_id, wrong).unwrap_err();
        assert_eq!(error.code(), code, "{error:?}");
        assert_eq!(rows.loaded_rows(), 0);
        let failures = rows.failures();
        assert_eq!((failures[0].first, failures[0].count), (0, 50));
        assert_eq!(failures[0].reason, FailureReason::Refused(error));
        assert!(rows.is_failed(7) && !rows.is_loaded(7));
    }
}

/// `GDP-011`, J1.3: while the total is unknown, one block that is not loaded follows; a short block
/// ends the table.
#[test]
fn gdp011_a_short_block_ends_a_table_of_unknown_length() {
    let mut rows = remote();
    let asked = rows.need(0, 10).load;
    for one in &asked {
        give(&mut rows, one.request_id, block(one.first, 50, None));
    }
    assert_eq!((rows.total(), rows.len()), (None, 150));
    assert!(rows.is_loaded(99) && !rows.is_loaded(100));
    let asked = rows.need(100, 10).load;
    let next = asked.iter().find(|one| one.first == 100).unwrap();
    give(&mut rows, next.request_id, block(100, 20, None));
    assert_eq!((rows.total(), rows.len()), (Some(120), 120));
}

/// `GDP-012`, J1.3: a smaller total drops rows and requests beyond it.
#[test]
fn gdp012_a_smaller_total_drops_what_is_beyond() {
    let mut rows = known(1_000);
    load(&mut rows, 200, Some(1_000));
    let far = rows.need(400, 10).load;
    let near = rows.need(100, 10).load;
    let answered = rows
        .answer(near[0].request_id, block(near[0].first, 50, Some(210)))
        .unwrap();
    assert_eq!((rows.total(), rows.len()), (Some(210), 210));
    for one in &far {
        assert!(answered.cancel.contains(&one.request_id));
    }
    assert!(rows.loaded_positions().iter().all(|at| *at < 210));
    assert_eq!(rows.loaded_rows(), rows.loaded_positions().len());
}

/// `GDP-013`, J3.2: an identity twice in one block is refused; a newer block replaces an older one
/// that holds the same identity.
#[test]
fn gdp013_an_identity_has_one_place() {
    let mut rows = remote();
    let asked = rows.need(0, 10).load;
    let mut twice = block(asked[0].first, 50, Some(500));
    twice.rows[1].id = twice.rows[0].id.clone();
    let again = twice.rows[0].id.clone();
    let wrong = rows.answer(asked[0].request_id, twice).unwrap_err();
    assert_eq!(wrong, BlockError::Duplicate { id: again });
    assert_eq!(wrong.code(), "duplicate_id");

    let mut rows = remote();
    load(&mut rows, 0, Some(500));
    let asked = rows.need(100, 10).load;
    let mut moved = block(asked[0].first, 50, Some(500));
    moved.rows[0].id = id("n3");
    give(&mut rows, asked[0].request_id, moved);
    let places = rows.loaded_positions();
    let same: Vec<_> = places
        .iter()
        .filter(|at| *rows.id(**at) == id("n3"))
        .collect();
    assert_eq!(same, [&asked[0].first]);
    assert!(
        !rows.is_loaded(3) && !rows.is_loaded(4),
        "the older block is gone"
    );
    // It comes back with the identity of another block: two answers must not replace each other.
    let back = rows.need(0, 10).load;
    let back = back.iter().find(|one| one.first == 0).unwrap();
    let wrong = rows
        .answer(back.request_id, block(0, 50, Some(500)))
        .unwrap_err();
    assert_eq!(wrong, BlockError::Duplicate { id: id("n3") });
}

/// `GDP-013`: of a block with an unanswered edit only the row with the identity is dropped.
#[test]
fn gdp013_a_block_with_an_edit_loses_one_row_only() {
    let mut rows = remote();
    load(&mut rows, 0, Some(500));
    rows.hold(&[change("n5", "n", int(5), int(6))]).unwrap();
    let asked = rows.need(100, 10).load;
    let first = asked.iter().find(|one| one.first == 100).unwrap();
    let mut moved = block(100, 50, Some(500));
    moved.rows[0].id = id("n3");
    give(&mut rows, first.request_id, moved);
    assert!(!rows.is_loaded(3) && rows.is_loaded(4) && rows.is_loaded(5));
}

/// `GDP-020`: limits outside their ranges become the nearest ones inside; the defaults are named.
#[test]
fn gdp020_limits_are_brought_inside() {
    let of = |limits| RemoteRows::new(ids(&["n"]), Capabilities::ALL, limits).limits();
    let all = |limits: RemoteLimits| (limits.block, limits.blocks, limits.pending, limits.rows);
    let low = RemoteLimits {
        block: 0,
        blocks: 0,
        pending: 0,
        rows: 0,
    };
    assert_eq!(all(of(low)), (50, 6, 0, 1));
    let max = usize::MAX;
    let high = RemoteLimits {
        block: max,
        blocks: max,
        pending: max,
        rows: max,
    };
    assert_eq!(all(of(high)), (500, 200, 1_000, 1_000_000));
    assert_eq!(all(RemoteLimits::default()), (100, 10, 100, 100_000));
}

/// `GDP-020`: a server that names more rows than the limit does not make the table longer.
#[test]
fn gdp020_no_answer_offers_more_rows_than_allowed() {
    let limits = RemoteLimits {
        rows: 120,
        ..LIMITS
    };
    let mut rows = RemoteRows::new(ids(&["n"]), Capabilities::ALL, limits);
    let asked = rows.need(0, 10).load;
    give(
        &mut rows,
        asked[0].request_id,
        block(asked[0].first, 50, Some(1_000_000)),
    );
    assert!(rows.len() <= 120, "{}", rows.len());
}

/// `GDP-020`, `GDP-021`, J1.4: six blocks stay, the ones nearest to the rows in view.
#[test]
fn gdp021_the_farthest_block_is_dropped() {
    let mut rows = remote();
    for first in [0, 1_000, 2_000, 3_000] {
        load(&mut rows, first, Some(10_000));
        assert!(rows.loaded_rows() <= 300);
    }
    assert_eq!(rows.loaded_rows(), 300);
    assert!(!rows.is_loaded(0) && !rows.is_loaded(60));
    assert!(rows.is_loaded(1_000) && rows.is_loaded(2_000) && rows.is_loaded(3_050));
}

/// `GDP-022`, J4.1: a block with an unanswered edit stays and does not count; one edit above the
/// limit is refused, and nothing of it is held.
#[test]
fn gdp022_a_held_block_stays() {
    let mut rows = remote();
    load(&mut rows, 0, Some(10_000));
    rows.hold(&[change("n3", "n", int(3), int(4))]).unwrap();
    for first in [1_000, 2_000, 3_000, 4_000] {
        load(&mut rows, first, Some(10_000));
    }
    assert!(rows.is_loaded(3) && !rows.is_loaded(60));
    assert_eq!(rows.loaded_rows(), 350, "six blocks and the held one");
    let two = [
        change("n4000", "n", int(4_000), int(1)),
        change("n4001", "n", int(4_001), int(1)),
    ];
    let wrong = rows.hold(&two).unwrap_err();
    assert!(
        matches!(wrong, ModelError::LimitExceeded { .. }),
        "{wrong:?}"
    );
    assert_eq!(rows.pending(), [id("n3")]);
    rows.hold(&two[..1]).unwrap();
    assert_eq!(rows.pending().len(), 2);
}

/// `GDP-023`: the row of an open editor holds its block as well.
#[test]
fn gdp023_the_row_of_an_editor_is_held() {
    let mut rows = remote();
    load(&mut rows, 0, Some(10_000));
    rows.keep(Some(&id("n3")));
    for first in [1_000, 2_000, 3_000, 4_000] {
        load(&mut rows, first, Some(10_000));
    }
    assert!(rows.is_loaded(3));
}

/// `GDP-030`, J4.1: an accepted edit is written and open requests are cancelled; a rejected one
/// changes no value.
#[test]
fn gdp030_an_accepted_edit_is_written() {
    let mut rows = remote();
    load(&mut rows, 0, Some(1_000));
    let edit = [change("n3", "n", int(3), int(33))];
    rows.hold(&edit).unwrap();
    assert_eq!(rows.value(3, &id("n")), int(3), "the host has not answered");
    let open = rows.need(500, 10).load;
    let mut cancelled = rows.accept(&edit);
    cancelled.sort_by_key(|one| one.0);
    assert_eq!(
        cancelled,
        open.iter().map(|one| one.request_id).collect::<Vec<_>>()
    );
    assert_eq!(
        (rows.value(3, &id("n")), rows.pending().len()),
        (int(33), 0)
    );
    let edit = [change("n4", "n", int(4), int(44))];
    rows.hold(&edit).unwrap();
    rows.reject(&edit);
    assert_eq!((rows.value(4, &id("n")), rows.pending().len()), (int(4), 0));
}

/// `GDP-040`: at most 16 failures are listed, the nearest to the rows in view first; the reason of
/// the host has at most 200 characters; loading ends the entry.
#[test]
fn gdp040_failures_are_listed() {
    let limits = RemoteLimits {
        blocks: 200,
        ..LIMITS
    };
    let mut rows = RemoteRows::new(ids(&["n"]), Capabilities::ALL, limits);
    load(&mut rows, 0, Some(10_000));
    for first in (1_000..2_000).step_by(100) {
        for one in rows.need(first, 10).load {
            fail(&mut rows, one.request_id, &"é".repeat(300));
        }
    }
    let all = rows.failures();
    assert_eq!(all.len(), 16);
    // The last need was 1,900 to 1,909.
    assert_eq!(all[0].first, 1_900);
    let FailureReason::Host(reason) = &all[0].reason else {
        panic!("a reason of the host");
    };
    assert!(reason.chars().count() <= 201 && reason.starts_with(&"é".repeat(199)));
    let again = rows.retry(1_900).load;
    assert_eq!(
        rows.failures()
            .iter()
            .filter(|one| one.first == 1_900)
            .count(),
        0
    );
    give(
        &mut rows,
        again[0].request_id,
        block(1_900, 50, Some(10_000)),
    );
    assert!(rows.is_loaded(1_900) && !rows.is_failed(1_900));
}

/// `GDP-041`, J3.1: a retry asks for its block alone.
#[test]
fn gdp041_a_retry_asks_for_one_block() {
    let mut rows = remote();
    for one in rows.need(0, 10).load {
        fail(&mut rows, one.request_id, "offline");
    }
    let again = rows.retry(50).load;
    assert_eq!((again.len(), again[0].first, again[0].count), (1, 50, 50));
    assert_eq!(rows.failures().len(), 1);
}

/// `GDP-053`: the loaded positions are those of the blocks, however long the table is.
#[test]
fn gdp053_only_loaded_positions_are_named() {
    let mut rows = known(100_000);
    load(&mut rows, 50_000, Some(100_000));
    let mut places = rows.loaded_positions();
    places.sort_unstable();
    assert_eq!(places, (0..100).chain(50_000..50_100).collect::<Vec<_>>());
    assert_eq!(rows.len(), 100_000);
}

/// A table of 100,000 rows of which the first 100 are loaded. It counts what is read.
struct Large {
    ids: Vec<Id>,
    reads: Cell<usize>,
}

impl Large {
    fn read(&self) {
        self.reads.set(self.reads.get() + 1);
    }
}

impl RowSource for Large {
    fn len(&self) -> usize {
        self.ids.len()
    }
    fn id(&self, row: usize) -> &Id {
        self.read();
        &self.ids[row]
    }
    fn value(&self, row: usize, _: &Id) -> CellValue {
        self.read();
        assert!(row < 100, "row {row} is not loaded");
        int(1)
    }
    fn is_loaded(&self, row: usize) -> bool {
        self.read();
        row < 100
    }
    fn loaded_positions(&self) -> Vec<usize> {
        (0..100).collect()
    }
}

/// `GDP-053`: taking over an answer reads the rows that are loaded, not the whole table.
#[test]
fn gdp053_an_answer_does_not_read_the_whole_table() {
    let source = Large {
        ids: (0..100_000).map(|at| id(&format!("n{at}"))).collect(),
        reads: Cell::new(0),
    };
    let columns = vec![column("n", "Number", 100.0, None)];
    let mut state = DataGridState::new("grid", columns).provided_with(Capabilities::ALL);
    for _ in 0..3 {
        state.reload(&source).unwrap();
    }
    let reads = source.reads.get();
    // Three times 100 rows, each asked for a handful of things.
    assert!(reads < 10_000, "{reads}");
}
