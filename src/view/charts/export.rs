//! What a chart gives to a file: its data as rows, and a copy of it for a picture
//! (`chart-export`).

use std::rc::Rc;

use rune::{El, Tx, col};
use rune_kit::Kit;

use super::{ChartState, ChartView};
use crate::model::base::{ModelError, RequestId};
use crate::view::export::{PictureEvent, PictureStage, PictureState};
use crate::view::tokens::measures;

/// The picture of a chart that is being made. The host keeps it beside the [`ChartState`].
#[derive(Clone, Debug)]
pub struct ChartPicture {
    /// The chart as it was when the picture was asked for; its handlers need one at all times.
    copy: ChartState,
    stage: PictureState,
}

impl ChartPicture {
    /// No picture yet, under the element key `key`, which must not be that of the chart. A chart
    /// that is asked for later may be another one than `chart`.
    pub fn new(key: impl Into<String>, chart: &ChartState) -> ChartPicture {
        ChartPicture {
            copy: chart.clone(),
            stage: PictureState::new(key),
        }
    }

    /// Asks for a picture of the chart as it is now: with its viewport and shown series, without
    /// buttons, cursor and readout. `size` is in points, `per_point` in pixels.
    ///
    /// # Errors
    ///
    /// As [`PictureState::request`].
    pub fn request(
        &mut self,
        chart: &ChartState,
        size: [f32; 2],
        per_point: f32,
    ) -> Result<RequestId, ModelError> {
        let request = self.stage.request(size, per_point)?;
        let mut copy = chart.clone();
        copy.key = format!("{}/copy", chart.key);
        copy.set_table(false);
        copy.pointer = None;
        copy.current = None;
        copy.dragging = None;
        copy.size = size;
        self.copy = copy;
        Ok(request)
    }

    /// Whether a picture is being made.
    pub fn is_busy(&self) -> bool {
        self.stage.is_busy()
    }
}

impl<S: 'static> ChartView<S> {
    /// The element that makes the picture asked of `picture`, for the layer above the content of
    /// the window; `None` while none is being made. This view says how the chart writes its values
    /// and whether it has a title and a legend.
    pub fn picture(
        self,
        picture: fn(&S) -> &ChartPicture,
        picture_mut: fn(&mut S) -> &mut ChartPicture,
        on_picture: impl Fn(&mut S, PictureEvent, &mut Tx) + 'static,
        s: &S,
        kit: &Kit,
    ) -> Option<El> {
        let state = picture(s);
        let view = self.toolbar(false).tooltip(false).over(
            Rc::new(move |s| &picture(s).copy),
            Rc::new(move |s| &mut picture_mut(s).copy),
        );
        PictureStage::new(move |s: &mut S| &mut picture_mut(s).stage)
            .on_picture(on_picture)
            .build(&state.stage, kit, |_| {
                col()
                    .w_full()
                    .h_full()
                    .padding(measures(kit).space.group)
                    .child(view.build_of(&state.copy, kit))
            })
    }
}
