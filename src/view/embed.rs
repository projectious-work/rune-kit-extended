//! Module `view.embed` (`document-blocks`): draws the chart and plan blocks of a document.
//!
//! The host gives a [`DocumentState`] the kinds of [`embed_kinds`] and its view the drawings of
//! [`embed_views`]:
//!
//! ```
//! use rune_kit_extended::model::embed::EmbedLimits;
//! use rune_kit_extended::rune::{Cx, El};
//! use rune_kit_extended::rune_kit::Kit;
//! use rune_kit_extended::view::document::{DocumentLimits, DocumentState, DocumentView};
//! use rune_kit_extended::view::embed::{embed_kinds, embed_views};
//!
//! struct App {
//!     document: DocumentState,
//! }
//!
//! fn view(app: &App, _: &mut Cx<App>) -> El {
//!     DocumentView::new()
//!         .blocks(embed_views(|a: &App| &a.document, |a: &mut App| &mut a.document))
//!         .build(&app.document, &Kit::neutral(false))
//! }
//!
//! let mut document = DocumentState::new("doc");
//! document.set_kinds(embed_kinds(EmbedLimits::default()));
//! document.set_source("# Report\n\n```rune-chart\n{}\n```\n", &DocumentLimits::default())?;
//! assert_eq!(document.blocks(), 1);
//! assert!(document.refusal(0).is_some());
//! # let _ = view;
//! # Ok::<(), rune_kit_extended::model::base::ModelError>(())
//! ```

#[cfg(feature = "stories")]
mod story;

#[cfg(feature = "stories")]
pub(in crate::view) use story::story_blocks;

use std::rc::Rc;

use rune::{El, Tx};
use rune_kit::Kit;

use crate::model::embed::{BlockError, BlockFault, ChartBlock, EmbedLimits, PlanBlock};
use crate::view::charts::{ChartEvent, ChartState, ChartView, chart_summary};
use crate::view::document::{
    BlockFace, BlockKinds, BlockPlace, BlockViews, DocumentState, Lens, LensMut, embed_height,
};
use crate::view::messages::Messages;
use crate::view::planning::{GanttEvent, GanttState, GanttView, plan_summary};

/// The state of a plan block: its caption and the Gantt view's state.
#[derive(Clone, Debug)]
pub struct PlanEmbed {
    /// The title of the plan.
    pub title: String,
    /// Where the user is in it.
    pub gantt: GanttState,
}

/// The kinds `rune-chart`, whose state is a [`ChartState`], and `rune-plan`, whose state is a
/// [`PlanEmbed`].
pub fn embed_kinds(limits: EmbedLimits) -> BlockKinds {
    BlockKinds::new(limits.embeds_per_document)
        .kind("rune-chart", move |source, key| {
            let block = ChartBlock::read(source, &limits)?;
            // Only data too far apart for one window is left to refuse here.
            ChartState::new(key, block.spec)
                .map_err(|_| BlockError::new(BlockFault::BadValue, "", 0))
        })
        .kind("rune-plan", move |source, key| {
            let block = PlanBlock::read(source, &limits)?;
            Ok(PlanEmbed {
                title: block.title,
                gantt: GanttState::new(key, block.plan, block.zone),
            })
        })
}

/// The drawings of the two kinds, for the document whose state `get` and `get_mut` find.
pub fn embed_views<S: 'static>(
    get: fn(&S) -> &DocumentState,
    get_mut: fn(&mut S) -> &mut DocumentState,
) -> BlockViews<S> {
    BlockViews::new(get, get_mut)
        .draw("rune-chart", chart)
        .draw("rune-plan", plan)
}

fn chart<S: 'static>(place: BlockPlace<S, ChartState>, kit: &Kit) -> BlockFace {
    let messages = kit.ext::<Messages>();
    let state = place.content;
    let caption = state.spec().title().to_owned();
    let height = embed_height(kit);
    let summary = chart_summary(&state, &messages);
    let (get, get_mut, changed) = (place.get, place.get_mut, place.changed);
    let kit = kit.clone();
    let body = move || -> El {
        ChartView::found(get, get_mut)
            .title(false)
            .on_event(move |s: &mut S, event: ChartEvent, tx: &mut Tx| {
                // Choosing a value changes nothing that the chart keeps.
                if !matches!(event, ChartEvent::Activated { .. }) {
                    changed(s, tx);
                }
            })
            .build_of(&state, &kit)
    };
    BlockFace {
        caption,
        summary,
        focus: Some("plot"),
        height: Some(height),
        body: Box::new(body),
    }
}

fn gantt_of<S: 'static>(get: Lens<S, PlanEmbed>) -> Lens<S, GanttState> {
    Rc::new(move |s: &S| &get(s).gantt)
}

fn gantt_of_mut<S: 'static>(get_mut: LensMut<S, PlanEmbed>) -> LensMut<S, GanttState> {
    Rc::new(move |s: &mut S| &mut get_mut(s).gantt)
}

fn plan<S: 'static>(place: BlockPlace<S, PlanEmbed>, kit: &Kit) -> BlockFace {
    let messages = kit.ext::<Messages>();
    let state = place.content;
    let caption = state.title.clone();
    let summary = plan_summary(&state.gantt, &messages);
    let (get, get_mut, changed) = (place.get, place.get_mut, place.changed);
    let kit = kit.clone();
    let name = caption.clone();
    let most = embed_height(&kit);
    let body = move || -> El {
        GanttView::found(name, gantt_of(get), gantt_of_mut(get_mut))
            .embedded(most)
            .on_event(move |s: &mut S, event: GanttEvent, tx: &mut Tx| {
                if !matches!(event, GanttEvent::Activated(_)) {
                    changed(s, tx);
                }
            })
            .build_of(&state.gantt, &kit)
    };
    BlockFace {
        caption,
        summary,
        focus: Some("grid"),
        height: None,
        body: Box::new(body),
    }
}
