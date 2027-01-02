//! `LoadFailures`: the blocks of a provider that could not be loaded, each with a retry
//! (`grid-data-providers`).

use std::rc::Rc;

use rune::{El, Tx, TxHandler, col, row, text};
use rune_kit::{Button, Kit};

use super::words::Words;
#[cfg(feature = "stories")]
use crate::model::grid::BlockError;
use crate::model::grid::{FailureReason, LoadFailure};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures};

/// The most blocks that are listed; the others follow as these are retried.
const SHOWN: usize = 3;

type Retry = Rc<dyn Fn(Option<usize>) -> TxHandler>;

/// The rows that could not be loaded, shown beside a grid. The host passes
/// [`RemoteRows::failures`](crate::model::grid::RemoteRows::failures) and carries out the retry.
#[must_use = "build gives the element"]
pub struct LoadFailures {
    grid: String,
    failures: Vec<LoadFailure>,
    retry: Retry,
}

impl LoadFailures {
    /// The failures of the grid whose state has the key `grid`.
    pub fn new(grid: impl Into<String>, failures: Vec<LoadFailure>) -> LoadFailures {
        LoadFailures {
            grid: grid.into(),
            failures,
            retry: Rc::new(|_| TxHandler::any(|_| {})),
        }
    }

    /// Reports a wish to load the block that starts at this row again. The grid gets the focus,
    /// because the button goes away.
    pub fn on_retry<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx) + 'static,
    ) -> LoadFailures {
        let (f, grid) = (Rc::new(f), self.grid.clone());
        self.retry = Rc::new(move |first| {
            let (f, grid) = (Rc::clone(&f), grid.clone());
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                if let Some(first) = first {
                    f(s, first, tx);
                    tx.focus(grid.clone(), true);
                }
            })
        });
        self
    }

    /// The element; `None` without failures.
    pub fn build(self, kit: &Kit) -> Option<El> {
        if self.failures.is_empty() {
            return None;
        }
        let messages = kit.ext::<Messages>();
        let layout = measures(kit);
        let way = Words::of(kit);
        let lines = self.failures.iter().take(SHOWN).map(|failure| {
            let first = way.count(failure.first + 1);
            let last = way.count(failure.first + failure.count);
            let words = match &failure.reason {
                FailureReason::Host(reason) => fill(
                    &messages.grid_rows_failed,
                    &[("first", &first), ("last", &last), ("reason", reason)],
                ),
                FailureReason::Refused(_) => fill(
                    &messages.grid_rows_refused,
                    &[("first", &first), ("last", &last)],
                ),
            };
            let key = format!("{}/failures/{}", self.grid, failure.first);
            // Each button says which rows it loads.
            let name = format!("{}: {words}", messages.retry);
            let button = Button::new(messages.retry.clone())
                .press_on_return(true)
                .on_press((self.retry)(Some(failure.first)))
                .build(kit)
                .key(format!("{key}/retry"))
                .label(name);
            let sentence = text(words)
                .font(caption(kit))
                .color(kit.c.danger.fg)
                .selectable(true)
                .selection_color(kit.selection())
                .wrap()
                .flex_basis(0.0)
                .grow(1.0)
                .min_w(0.0);
            row()
                .key(key)
                .gap(layout.space.related)
                .items_center()
                .child(sentence)
                .child(button)
        });
        Some(
            col()
                .key(format!("{}/failures", self.grid))
                .role("alert")
                .gap(layout.space.related)
                .padding(layout.space.panel)
                .self_stretch()
                .children(lines.collect::<Vec<_>>()),
        )
    }
}

/// The story of the list: one block without an answer and one whose answer was refused.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_failures(kit: &Kit) -> El {
    let failed = |first, reason| LoadFailure {
        first,
        count: 100,
        reason,
    };
    let all = vec![
        failed(100, FailureReason::Host("the server did not answer".into())),
        failed(200, FailureReason::Refused(BlockError::TooManyRows)),
    ];
    col()
        .self_stretch()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .children(LoadFailures::new("orders", all).build(kit))
}
