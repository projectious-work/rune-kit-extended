//! `LogView`: a log with its controls, its lines and the whole text of the selected one.

use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, col, row};
use rune_kit::{Checkbox, Kit, SegmentedControl, SegmentedMetrics, glyphs};

use super::details::details;
use super::lines::{Rows, list};
use super::log_state::{LEAST, LogEvent, LogState, scroll_key};
use super::parts::{quiet, search, sign_button, word_button};
use crate::model::log::LogFilter;
use crate::view::messages::{OperationsMessages, fill};
use crate::view::patterns::StatePanel;
use crate::view::tokens::measures;

type Handler<S> = Rc<dyn Fn(&mut S, LogEvent, &mut Tx)>;

/// Finds the state in the host and tells the host what the user changed.
pub(super) struct Link<S> {
    pub(super) get: fn(&S) -> &LogState,
    pub(super) get_mut: fn(&mut S) -> &mut LogState,
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    pub(super) fn tell(&self, s: &mut S, event: LogEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Changes a part of the filter and tells the host, if it is another filter then.
    pub(super) fn filter(&self, s: &mut S, tx: &mut Tx, change: impl FnOnce(&mut LogFilter)) {
        let state = (self.get_mut)(s);
        let filter = state.changed(change);
        if filter == *state.log().filter() {
            return;
        }
        let before = state.selected;
        state.set_filter(filter.clone());
        let now = state.selected;
        state.show_selected(tx);
        self.tell(s, LogEvent::Filtered(filter), tx);
        if now != before {
            self.tell(s, LogEvent::Selected(now), tx);
        }
    }

    fn go(&self, s: &mut S, forward: bool, tx: &mut Tx) {
        if let Some(number) = (self.get)(s).next_match(forward) {
            self.select(s, Some(number), tx);
        }
    }
}

/// The lines of a log as they arrive. The user follows the newest, looks back, filters, searches and
/// reads a line whole. It fills the room that its parent gives it.
///
/// ```
/// # use rune_kit_extended::model::log::{LogEntry, LogLevel, LogLimits};
/// # use rune_kit_extended::view::operations::{LogState, LogView};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     log: LogState,
/// }
/// let mut app = App { log: LogState::new("log", LogLimits::default()) };
/// // The host reads the lines from wherever they come and passes them on.
/// app.log.push(&LogEntry::new(LogLevel::Info, "Started").time("09:14:02").source("api"));
/// let element = LogView::new(|app: &App| &app.log, |app: &mut App| &mut app.log)
///     .build(&app, &Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct LogView<S> {
    link: Link<S>,
    compact: bool,
    still: bool,
}

impl<S: 'static> LogView<S> {
    /// The view of the log that these functions find in the host's state.
    pub fn new(state: fn(&S) -> &LogState, state_mut: fn(&mut S) -> &mut LogState) -> LogView<S> {
        LogView {
            link: Link {
                get: state,
                get_mut: state_mut,
                emit: None,
            },
            compact: false,
            still: false,
        }
    }

    /// Reports what the user changed. The state holds it already.
    pub fn on_event(mut self, f: impl Fn(&mut S, LogEvent, &mut Tx) + 'static) -> LogView<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Puts time, level and source above the text of a line instead of beside it, for a narrow place.
    pub fn compact(mut self, on: bool) -> LogView<S> {
        self.compact = on;
        self
    }

    /// Builds every row and takes no input, for a story, which has no host.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> LogView<S> {
        self.still = true;
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let messages = kit.ext::<OperationsMessages>();
        let state = (self.link.get)(s);
        let log = state.log();
        let main = if log.shown().is_empty() {
            let key = format!("{}/state", state.key);
            let panel = if log.lines().len() == 0 {
                StatePanel::empty(key).title(messages.log_empty.clone())
            } else {
                let link = self.link.clone();
                StatePanel::no_results(key)
                    .title(messages.log_nothing.clone())
                    .action(messages.log_reset.clone(), move |s: &mut S, tx| {
                        link.filter(s, tx, |filter| *filter = LogFilter::default());
                    })
            };
            col()
                .key(format!("{}/nothing", state.key))
                .grow(1.0)
                .min_h(0.0)
                .self_stretch()
                .child(panel.build(kit))
        } else {
            let rows = Rows {
                kit: kit.clone(),
                messages: messages.clone().into_owned(),
                compact: self.compact,
                query: log.filter().query.clone(),
                still: self.still,
            };
            list(&self.link, s, rows)
        };
        col()
            .key(state.key.clone())
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .gap(measures(kit).space.group)
            .child(self.controls(state, kit, &messages))
            .child(main)
            .child(self.foot(state, kit, &messages))
            .children(details(&self.link, state, kit, &messages))
    }

    /// The search, the least level and the source.
    fn controls(&self, state: &LogState, kit: &Kit, messages: &OperationsMessages) -> El {
        let layout = measures(kit);
        let key = |part: &str| format!("{}/{part}", state.key);
        let filter = state.log().filter();
        let names = [
            &messages.log_from_all,
            &messages.log_from_info,
            &messages.log_from_warning,
            &messages.log_from_error,
        ];
        // A level between two choices belongs to the one below.
        let least = LEAST.iter().rposition(|level| *level <= filter.least);
        let picks = self.link.clone();
        let mut levels = SegmentedControl::new(&names, least)
            .key(key("levels"))
            .label(messages.log_level.clone())
            .fit()
            .on_pick(move |s: &mut S, at, tx| {
                picks.filter(s, tx, |filter| filter.least = LEAST[at]);
            });
        for (at, part) in ["all", "info", "warning", "error"].into_iter().enumerate() {
            levels = levels.segment_key(at, key(&format!("levels/{part}")));
        }
        // The control knows no touch: its height comes from the kit.
        let mut touchable = kit.clone();
        let mut size = touchable
            .metrics
            .segmented
            .unwrap_or_else(|| SegmentedMetrics::kit(kit));
        size.height = size.height.max(layout.target);
        touchable.metrics.segmented = Some(size);
        let mut parts = vec![self.search(state, kit, messages), levels.build(&touchable)];
        if let Some(source) = &filter.source {
            let all = self.link.clone();
            let only = fill(&messages.log_only_source, &[("source", source)]);
            let button = word_button(
                kit,
                key("all-sources"),
                messages.log_all_sources.clone(),
                move |s: &mut S, tx: &mut Tx| all.filter(s, tx, |filter| filter.source = None),
            );
            let chosen = row()
                .items_center()
                .min_w(0.0)
                .gap(layout.space.related)
                .child(quiet(kit, only).single_line().min_w(0.0).shrink())
                .child(button);
            parts.push(chosen);
        }
        row()
            .key(key("controls"))
            .self_stretch()
            .flex_wrap()
            .items_center()
            .gap(layout.space.group)
            .children(parts)
    }

    /// The field and, while something is searched for, the way through the matches.
    fn search(&self, state: &LogState, kit: &Kit, messages: &OperationsMessages) -> El {
        let layout = measures(kit);
        let key = |part: &str| format!("{}/{part}", state.key);
        let (edit, typed, keys) = (self.link.get_mut, self.link.clone(), self.link.clone());
        let field = search(
            kit,
            key("query"),
            (&state.query, self.compact),
            &messages.log_search,
            move |s: &mut S| &mut edit(s).query,
            move |s: &mut S, tx: &mut Tx| {
                let query = (typed.get)(s).query.text.clone();
                typed.filter(s, tx, |filter| filter.query = query);
            },
        )
        .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| {
            let enter = event.key == Key::Enter;
            if enter {
                keys.go(s, !event.mods.shift, tx);
            }
            enter
        });
        let filter = state.log().filter();
        let line = row()
            .role("search")
            .flex_wrap()
            .items_center()
            .gap(layout.space.related)
            // The focus ring of the field needs the room.
            .padding(layout.ring());
        let line = if self.compact { line.w_full() } else { line };
        if filter.query.trim().is_empty() {
            return line.child(field);
        }
        let found = state.log().found().len();
        let place = state.match_place().map_or(0, |at| at + 1).to_string();
        let said = fill(
            &messages.log_matches,
            &[("place", &place), ("count", &found.to_string())],
        );
        let step = |part: &str, glyph, name: &str, forward: bool| {
            let link = self.link.clone();
            let press = move |s: &mut S, tx: &mut Tx| link.go(s, forward, tx);
            sign_button(kit, key(part), glyph, name, found > 0, press)
        };
        let only = self.link.clone();
        let next = !filter.only_matches;
        let only = Checkbox::new(filter.only_matches)
            .label(messages.log_only_matches.clone())
            .on_toggle_tx(move |s: &mut S, tx: &mut Tx| {
                only.filter(s, tx, |filter| filter.only_matches = next);
            })
            .build(kit)
            .min_h(layout.target)
            .key(key("only-matches"));
        line.children([
            field,
            step(
                "previous",
                &glyphs::CHEVRON_UP,
                &messages.log_previous,
                false,
            ),
            step("next", &glyphs::CHEVRON_DOWN, &messages.log_next, true),
            quiet(kit, said).role("status").key(key("place")),
            only,
        ])
    }

    /// How much is shown, and the way back to the newest line.
    fn foot(&self, state: &LogState, kit: &Kit, messages: &OperationsMessages) -> El {
        let layout = measures(kit);
        let log = state.log();
        let count = fill(
            &messages.log_count,
            &[
                ("shown", &log.shown().len().to_string()),
                ("count", &log.lines().len().to_string()),
            ],
        );
        // Not a status: a count that changes with each line would never let a reader finish.
        let mut line = row()
            .key(format!("{}/foot", state.key))
            .self_stretch()
            .items_center()
            .justify_between()
            .min_h(layout.size.row)
            .gap(layout.space.group)
            .child(quiet(kit, count).key(format!("{}/count", state.key)));
        if !state.following && !log.shown().is_empty() {
            let label = match state.unseen() {
                0 => messages.log_newest.clone(),
                new => fill(&messages.log_new, &[("count", &new.to_string())]),
            };
            let scroll = scroll_key(&state.key);
            line = line.child(word_button(
                kit,
                format!("{}/newest", state.key),
                label,
                move |_: &mut S, tx: &mut Tx| tx.scroll_to_bottom(scroll.clone()),
            ));
        }
        line
    }
}
