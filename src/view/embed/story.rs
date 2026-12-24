//! What the story of the data blocks shows: a drawn chart and a refused block.
//!
//! A story is built from a `Kit` alone, so its document is made here and takes no input.

use rune::{El, col, text};
use rune_kit::Kit;

use super::embed_kinds;
use crate::model::embed::EmbedLimits;
use crate::view::charts::{ChartState, chart_summary, story_block_chart};
use crate::view::document::{
    BlockFace, BlockPlace, BlockViews, DocumentLimits, DocumentState, DocumentView,
};
use crate::view::messages::Messages;

/// The size of the story, and of the chart and its plot within.
const VIEW: [f32; 2] = [388.0, 600.0];
const CHART: f32 = 260.0;
const PLOT: [f32; 2] = [330.0, 160.0];

const SOURCE: &str = r#"```rune-chart
{"schema":"rune-kit-extended/chart","version":1,"title":"Orders per month",
 "x":{"kind":"categories","categories":["Jan","Feb","Mar","Apr"]},"y":{"kind":"linear"},
 "series":[{"id":"n","title":"North","mark":"line","values":[42,48,45,61]}]}
```

```rune-chart
{"schema":"rune-kit-extended/chart","version":1,"url":"https://example.org/data.json"}
```
"#;

fn chart<S>(place: BlockPlace<S, ChartState>, kit: &Kit) -> BlockFace {
    let state = place.content;
    let messages = kit.ext::<Messages>();
    let kit = kit.clone();
    BlockFace {
        caption: state.spec().title().to_owned(),
        summary: chart_summary(&state, &messages),
        focus: None,
        height: Some(CHART),
        body: Box::new(move || story_block_chart(state.as_ref().clone(), PLOT, &kit)),
    }
}

/// A document with its two blocks, for the stories.
pub(in crate::view) fn story_blocks(kit: &Kit) -> El {
    let mut state = DocumentState::new("blocks");
    state.set_kinds(embed_kinds(EmbedLimits::default()));
    if let Err(error) = state.set_source(SOURCE, &DocumentLimits::default()) {
        return text(error.to_string());
    }
    let blocks = BlockViews::<DocumentState>::new(|s| s, |s| s)
        .still()
        .draw("rune-chart", chart);
    let view = DocumentView::new().blocks(blocks).build(&state, kit);
    col().size(VIEW[0], VIEW[1]).child(view).inert()
}
