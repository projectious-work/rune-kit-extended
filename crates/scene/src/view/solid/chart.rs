//! A 3D chart in the 3D view: its marks, its reading and its legend.

use std::rc::Rc;

use rune::{El, Tx, el, row, text};
use rune_kit::Kit;
use rune_kit_extended::model::base::Id;

use super::{Link, SceneView3};
use crate::chart::Chart3;
use crate::solid::Scene3;
use crate::stage::Stage;
use crate::tone::{SceneTokens, Tone};
use crate::view::SceneState3;
use crate::view::base::{Row, messages};
use crate::view::flat::NAMES;
use crate::view::parts;

/// The pieces of the bar that shows the ramp.
const PIECES: u8 = 24;

/// Below this length an axis has no numbers, in points.
const SHORT: f32 = 40.0;

fn index(id: &Id) -> Option<usize> {
    id.as_str().parse().ok()
}

fn series(chart: &Chart3, index: usize) -> Option<&str> {
    chart.series().nth(chart.reading(index)?.series?)
}

impl<S: 'static> SceneView3<S> {
    /// A chart in the view. The objects of its list are its values; [`SceneState3::selection`] has
    /// their indexes as ids, and [`SceneState3::reading`] the last one.
    pub fn chart(
        name: impl Into<String>,
        stage: &Stage,
        chart: fn(&S) -> &Chart3,
        get: fn(&S) -> &SceneState3,
        get_mut: fn(&mut S) -> &mut SceneState3,
    ) -> SceneView3<S> {
        let scene: Rc<dyn Fn(&S) -> &Scene3> = Rc::new(move |s| chart(s).scene());
        let mut view = SceneView3::with(name.into(), stage, scene, get, get_mut);
        let link = &mut view.link;
        link.chart = Some(chart);
        link.base.place = Rc::new(move |s, id| index(id).filter(|at| *at < chart(s).len()));
        link.base.row = Rc::new(move |s, at| {
            let chart = chart(s);
            Some(Row {
                id: Id::new(at.to_string()),
                name: chart.describe(at)?,
                short: chart.short(at),
                state: series(chart, at).unwrap_or_default().to_owned(),
                tone: chart.tone(at),
            })
        });
        view
    }
}

impl<S: 'static> Link<S> {
    /// Chooses the value nearest to a place of the canvas, or none.
    pub(super) fn read(&self, s: &mut S, at: [f32; 2], kit: &Kit, tx: &mut Tx) {
        let chosen = self.chart.and_then(|chart| {
            let hit = self.hit(s, at)?;
            let chart = chart(s);
            let at = chart.nearest(hit.object, hit.part, hit.at)?;
            Some((Id::new(at.to_string()), chart.describe(at)?))
        });
        let mods = tx.mods();
        let more = mods.shift || mods.cmd || mods.ctrl;
        self.base.choose(s, chosen, more, &messages(kit), tx);
    }

    /// The last chosen value in words.
    pub(super) fn reading(&self, s: &S) -> Option<String> {
        let chart = self.chart?(s);
        let at = (self.get)(s).reading()?;
        let words = chart.describe(at)?;
        Some(match series(chart, at) {
            Some(name) => format!("{name}: {words}"),
            None => words,
        })
    }

    /// The numbers and the names of the axes, a fixed way beside them on the screen.
    pub(super) fn scales(&self, s: &S, kit: &Kit) -> Vec<El> {
        let Some(chart) = self.chart else {
            return Vec::new();
        };
        let (camera, size) = self.look(s);
        let marks = chart(s).marks().iter().filter_map(|mark| {
            let view = |place| camera.to_view(place, size);
            let way = |from: [f32; 2], to: [f32; 2]| [to[0] - from[0], to[1] - from[1]];
            // An axis that points at the viewer would stack its numbers.
            let [dx, dy] = way(view(mark.axis[0])?, view(mark.axis[1])?);
            if dx.hypot(dy) < SHORT {
                return None;
            }
            let at = view(mark.at)?;
            let beyond = std::array::from_fn(|i| mark.at[i] + mark.out[i] * 0.05);
            let [dx, dy] = way(at, view(beyond)?);
            let long = dx.hypot(dy).max(1e-3);
            let (dx, dy) = (dx / long, dy / long);
            let height = parts::measures(kit).caption.line_height;
            // Words are wider than high.
            let half = mark.text.chars().count() as f32 * height * 0.2;
            let far = height * mark.lines;
            let at = [at[0] + dx * (far + half), at[1] + dy * far];
            Some(parts::note_at(kit, kit.c.text_muted, &mark.text, at))
        });
        marks.collect()
    }

    /// Rings around the chosen values.
    pub(super) fn markers(&self, s: &S, kit: &Kit, tokens: &SceneTokens) -> Vec<El> {
        let Some(chart) = self.chart else {
            return Vec::new();
        };
        let (chart, (camera, size)) = (chart(s), self.look(s));
        let layout = parts::measures(kit);
        let side = layout.caption.size;
        let chosen = (self.get)(s).shared.selection.iter().filter_map(index);
        let marks = chosen.filter_map(|at| {
            let [x, y] = camera.to_view(chart.place(at)?, size)?;
            let [_, color] = tokens.colors(chart.tone(at));
            let ring = el()
                .size(side, side)
                .radius(side / 2.0)
                .fill(color)
                .border(layout.line * 2.0, tokens.label)
                .absolute(x - side / 2.0, y - side / 2.0);
            Some(ring.a11y_hidden())
        });
        marks.take(NAMES).collect()
    }

    /// What the colors of the chart mean.
    pub(super) fn legend(&self, s: &S, kit: &Kit) -> Option<El> {
        let chart = self.chart?(s);
        let (layout, tokens) = (parts::measures(kit), kit.ext::<SceneTokens>());
        let words = |words: &str| {
            let words = text(words.to_owned()).font(layout.caption);
            words.color(kit.c.text_muted).single_line()
        };
        let side = layout.caption.size * 0.8;
        let height = &chart.axes()[1].name;
        let entries: Vec<El> = if let Some([low, high]) = chart.ramp() {
            let pieces = (0..PIECES).map(|at| {
                let part = f32::from(at) / f32::from(PIECES - 1);
                el().grow(1.0).h_full().fill(tokens.value(part))
            });
            let bar = row()
                .w(layout.row * 4.0)
                .h(side)
                .clip_rounded(layout.line * 2.0)
                .children(pieces)
                .a11y_hidden();
            vec![words(height), words(&low), bar, words(&high)]
        } else {
            let named = (0_u8..=u8::MAX).zip(chart.series());
            let entry = |(at, name): (u8, &str)| {
                let [_, color] = tokens.colors(Tone::Series(at % 5));
                let sign = el().size(side, side).radius(side / 2.0).fill(color);
                row()
                    .items_center()
                    .gap(layout.space.control)
                    .child(sign.a11y_hidden())
                    .child(words(name))
            };
            named.map(entry).collect()
        };
        let legend = row()
            .key(format!("{}/legend", (self.get)(s).shared.key))
            .role("group")
            .label(messages(kit).legend)
            .flex_wrap()
            .items_center()
            .gap(layout.space.related)
            .children(entries);
        Some(legend)
    }
}
