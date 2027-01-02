//! Pictures of a component at a size and sharpness of its own, whatever the window shows.

use std::cell::RefCell;
use std::rc::Rc;

use rune::{El, SubtreeCaptureOptions, Tx, col};
use rune_kit::Kit;

use crate::model::base::{Applied, ModelError, RequestId};
use crate::model::export::{Drawing, Picture};
use crate::view::render::{Places, Still, plain};

/// The longest side of a picture in points.
const MOST_SIDE: f32 = 10_000.0;
/// The most pixels for a point.
const MOST_SHARP: f32 = 8.0;
/// The most pixels of a picture.
const MOST_PIXELS: f32 = 50_000_000.0;
/// The pixels for a point of what a drawing shows as pixels.
const DRAWING_SHARP: f32 = 3.0;
/// The pixels for a point of the picture of a view.
const VIEW_SHARP: f32 = 2.0;
/// How often a component is laid out before its picture is taken: it may need its size to draw, and
/// a frame to draw with it.
const LAYOUTS: u8 = 3;

/// What became of a picture.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PictureEvent {
    /// The picture is there.
    Ready {
        /// The request it answers.
        request: RequestId,
        /// The picture.
        picture: Picture,
        /// How many pixels stand for a point, as [`Picture::png`] takes it.
        per_point: f32,
    },
    /// The drawing is there.
    Drawn {
        /// The request it answers.
        request: RequestId,
        /// The component as lines, areas and letters.
        drawing: Drawing,
    },
    /// Rune could not draw it, or it holds too much for a drawing.
    Failed {
        /// The request it answers.
        request: RequestId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Job {
    request: RequestId,
    size: [f32; 2],
    per_point: f32,
    /// How often it was laid out.
    laid: u8,
    /// Whether a picture of it was asked of Rune.
    taken: bool,
    /// Whether a drawing is wanted, not pixels.
    lines: bool,
    /// Whether it stands under its last key. A new element tells the places of all its parts, one
    /// that stays only those that changed.
    last: bool,
    /// For a view as it is: how much of the ground stays around what is on it.
    view: Option<f32>,
}

/// The picture that is being made, if any. The host keeps it.
#[derive(Clone, Debug)]
pub struct PictureState {
    key: String,
    requests: u64,
    job: Option<Job>,
    places: Places,
    still: Rc<RefCell<Option<Still>>>,
}

impl PictureState {
    /// No picture yet, under the element key `key`.
    pub fn new(key: impl Into<String>) -> PictureState {
        PictureState {
            key: key.into(),
            requests: 0,
            job: None,
            places: Places::default(),
            still: Rc::default(),
        }
    }

    /// Asks for a picture of `size` points with `per_point` pixels for each. One that is still
    /// being made is given up.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for a side of no length or above 10,000 points, a sharpness
    /// of nothing or above 8, and more than 50 million pixels; then nothing changes.
    pub fn request(&mut self, size: [f32; 2], per_point: f32) -> Result<RequestId, ModelError> {
        self.ask(size, per_point, 0)
    }

    /// Asks for a drawing of `size` points: areas, lines and the outlines of letters, which stay
    /// sharp at every size. What has no outline, as a photo, is in it as pixels. Toolbars are left
    /// out. One that is still being made is given up.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for a side of no length or above 10,000 points; then nothing
    /// changes.
    pub fn request_drawing(&mut self, size: [f32; 2]) -> Result<RequestId, ModelError> {
        let request = self.ask(size, DRAWING_SHARP.min(room(size)), 0)?;
        if let Some(job) = &mut self.job {
            job.lines = true;
        }
        Ok(request)
    }

    /// The same for a view that stands in the window: as a drawing or in pixels, with the sharpness
    /// that its size allows, whole where it scrolls, and with `margin` around what it shows.
    pub(super) fn request_view(
        &mut self,
        size: [f32; 2],
        margin: f32,
        lines: bool,
    ) -> Result<RequestId, ModelError> {
        let sharp = if lines { DRAWING_SHARP } else { VIEW_SHARP };
        let request = self.ask(size, sharp.min(room(size)), LAYOUTS - 2)?;
        if let Some(job) = &mut self.job {
            (job.lines, job.view) = (lines, Some(margin));
        }
        Ok(request)
    }

    /// The same as [`PictureState::request`] for content that looks the same from its first layout
    /// on.
    #[cfg(feature = "print-view")]
    pub(in crate::view) fn request_still(
        &mut self,
        size: [f32; 2],
        per_point: f32,
    ) -> Result<RequestId, ModelError> {
        self.ask(size, per_point, LAYOUTS - 1)
    }

    fn ask(&mut self, size: [f32; 2], per_point: f32, laid: u8) -> Result<RequestId, ModelError> {
        let sides = size.iter().all(|s| (1.0..=MOST_SIDE).contains(s));
        let sharp = per_point > 0.0 && per_point <= MOST_SHARP;
        if !sides || !sharp || size[0] * size[1] * per_point * per_point > MOST_PIXELS {
            return Err(ModelError::LimitExceeded {
                limit: "picture_pixels",
            });
        }
        self.requests += 1;
        let request = RequestId(self.requests);
        self.job = Some(Job {
            request,
            size,
            per_point,
            laid,
            taken: false,
            lines: false,
            last: false,
            view: None,
        });
        Ok(request)
    }

    /// Whether a picture is being made.
    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    /// The request of the picture that is being made.
    pub(super) fn asked(&self) -> Option<RequestId> {
        self.job.map(|job| job.request)
    }

    /// The size in points of the picture that is being made.
    pub fn size(&self) -> Option<[f32; 2]> {
        self.job.map(|job| job.size)
    }

    /// Gives up the picture that is being made; nothing is reported for it.
    pub fn cancel(&mut self) -> Applied {
        match self.job.take() {
            Some(_) => Applied::Accepted,
            None => Applied::Stale,
        }
    }
}

/// The most pixels for a point that a picture of this size may have.
fn room(size: [f32; 2]) -> f32 {
    (MOST_PIXELS / (size[0] * size[1]).max(1.0)).sqrt() * 0.999
}

type Report<S> = Rc<dyn Fn(&mut S, PictureEvent, &mut Tx)>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut PictureState>;

/// Draws a component beside the window until its picture is taken.
#[must_use = "build gives the element"]
pub struct PictureStage<S> {
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
}

impl<S: 'static> PictureStage<S> {
    /// The stage of the state that `get_mut` finds.
    pub fn new(get_mut: impl Fn(&mut S) -> &mut PictureState + 'static) -> PictureStage<S> {
        PictureStage {
            get_mut: Rc::new(get_mut),
            report: None,
        }
    }

    /// Reports the picture, once for each request that is not given up.
    pub fn on_picture(mut self, f: impl Fn(&mut S, PictureEvent, &mut Tx) + 'static) -> Self {
        self.report = Some(Rc::new(f));
        self
    }

    /// The element while a picture is being made, for the layer above the content of the window;
    /// it takes no room and nobody sees it. `content` gives the component, which gets the size of
    /// the picture and stands on the ground of the `Kit`. Its keys must differ from those in the
    /// window.
    pub fn build(
        self,
        state: &PictureState,
        kit: &Kit,
        content: impl FnOnce([f32; 2]) -> El,
    ) -> Option<El> {
        let job = state.job?;
        let [width, height] = job.size;
        let last = if job.last { "/last" } else { "" };
        let shot = format!("{}/{}{last}/{width}", state.key, job.request.0);
        let mut picture = col()
            .key(shot.clone())
            .size(width, height)
            .shrink_by(0.0)
            .fill(kit.c.bg_base)
            .child(content(job.size));
        if job.lines {
            plain(&mut picture);
        }
        if job.last || job.view.is_some() {
            let still = Still::of::<S>(&mut picture, &state.places);
            *state.still.borrow_mut() = Some(still);
        }
        let (get_mut, report) = (self.get_mut, self.report);
        let taken = shot.clone();
        let step = Rc::new(move |s: &mut S, tx: &mut Tx| {
            let state = get_mut(s);
            let Some(job) = state.job.as_mut().filter(|now| now.request == job.request) else {
                return;
            };
            if job.taken {
                return;
            }
            job.taken = true;
            job.laid += 1;
            take(*job, taken.clone(), Rc::clone(&get_mut), report.clone(), tx);
        });
        // Beyond the left and upper edge, so that it neither shows nor lets the window scroll.
        Some(
            col()
                // Rune tells a layout only of what moved or is new.
                .key(format!("{shot}/stage"))
                .absolute(-width - 1.0, -height - 1.0)
                .size(width, height)
                .a11y_hidden()
                .on_layout_tx(move |s: &mut S, _, tx| step(s, tx))
                .child(picture),
        )
    }
}

/// Takes the picture. The first ones only make sure that what the component does with its size is
/// drawn; they are of the lowest sharpness.
fn take<S: 'static>(
    job: Job,
    key: String,
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    tx: &mut Tx,
) {
    let last = job.laid >= LAYOUTS;
    let sharp = if last { job.per_point } else { 0.1 };
    let options = SubtreeCaptureOptions::new().scale(sharp);
    tx.capture_subtree_with(key.clone(), options, move |s: &mut S, pixels, tx| {
        let state = get_mut(s);
        let Some(open) = state.job.as_mut().filter(|now| now.request == job.request) else {
            return;
        };
        if !last && pixels.is_ok() {
            if open.view.is_some() {
                let still = state.still.borrow_mut().take();
                let beyond = still.map_or([0.0; 2], |still| still.beyond(&state.places));
                open.grow(beyond);
            }
            if (open.lines || open.view.is_some()) && open.laid + 1 >= LAYOUTS {
                (open.last, open.taken) = (true, false);
                state.places.clear();
                tx.request_urgent_frame();
                return;
            }
            open.laid += 1;
            let job = *open;
            tx.request_urgent_frame();
            take(job, key, get_mut, report, tx);
            return;
        }
        state.job = None;
        let picture = pixels.ok().and_then(|pixels| pixels.to_rgba());
        let picture = picture.and_then(|(w, h, bytes)| Picture::new(w, h, bytes).ok());
        let still = state.still.borrow_mut().take();
        let event = made(job, picture, still, &state.places, tx.scale());
        if let Some(report) = report {
            report(s, event, tx);
        }
    });
}

impl Job {
    /// Makes room for this much more, as far as a picture may be large.
    fn grow(&mut self, beyond: [f32; 2]) {
        let size = [0, 1].map(|i| (self.size[i] + beyond[i].max(0.0).ceil()).min(MOST_SIDE));
        self.size = size;
        self.per_point = self.per_point.min(room(size));
    }
}

/// What the last picture gives.
fn made(
    job: Job,
    picture: Option<Picture>,
    still: Option<Still>,
    places: &Places,
    scale: f32,
) -> PictureEvent {
    let request = job.request;
    let failed = PictureEvent::Failed { request };
    let whole = picture.as_ref().map(|p| [[0; 2], [p.width(), p.height()]]);
    let part = match (job.view, &picture) {
        (Some(margin), Some(picture)) => picture.content().map(|[from, to]| {
            let around = (margin * job.per_point).round() as u32;
            let end = [picture.width(), picture.height()];
            [
                from.map(|v| v.saturating_sub(around)),
                [0, 1].map(|i| (to[i] + around).min(end[i])),
            ]
        }),
        _ => None,
    };
    if job.lines {
        let [from, to] = part.or(whole).unwrap_or_default();
        let [left, top] = from.map(|v| v as f32 / job.per_point);
        let mut size = [0, 1].map(|i| (to[i] - from[i]) as f32 / job.per_point);
        if part.is_none() {
            size = job.size;
        }
        let frame = [left, top, size[0], size[1]];
        let drawing = still.map(|s| s.drawing(places, scale, picture.as_ref(), frame));
        return match drawing {
            Some(Ok(drawing)) => PictureEvent::Drawn { request, drawing },
            _ => failed,
        };
    }
    let picture = match part {
        Some([from, to]) => picture.and_then(|p| p.part(from, to)),
        None => picture,
    };
    picture.map_or(failed, |picture| PictureEvent::Ready {
        request,
        picture,
        per_point: job.per_point,
    })
}
