//! The toolbar of a 3D scene.

use rune::{El, Tx};
use rune_kit::{Kit, SegmentedControl, Slider, glyphs};

use super::{Link, Tool};
use crate::solid::Direction;
use crate::tools::{Axis, Measuring, Section};
use crate::view::base::messages;
use crate::view::flat::ZOOM;
use crate::view::messages::SceneMessages;
use crate::view::parts;

impl<S: 'static> Link<S> {
    pub(super) fn toolbar(&self, s: &S, kit: &Kit) -> El {
        let texts = messages(kit);
        let state = (self.get)(s);
        let key = &state.shared.key;
        let open = self.get_mut;
        let list = parts::word(
            kit,
            match self.chart {
                Some(_) => &texts.values,
                None => &texts.objects,
            },
            format!("{key}/objects"),
            Some(state.shared.list),
            move |s: &mut S, _| {
                let shared = &mut open(s).shared;
                shared.list = !shared.list;
            },
        );
        let groups = if self.guided {
            // The buttons that move the camera have nothing to do.
            let tools = self.tools.then(|| self.choices(s, &texts, kit));
            let list = parts::group(kit, vec![list]);
            [Some(list), tools].into_iter().flatten().collect()
        } else {
            vec![
                self.zooming(key, &texts, kit).child(list),
                self.sides(key, &texts, kit),
                self.choices(s, &texts, kit),
            ]
        };
        parts::toolbar(key, &texts.tools, kit, groups)
    }

    fn zooming(&self, key: &str, texts: &SceneMessages, kit: &Kit) -> El {
        let zoom = |factor: f32| {
            let link = self.clone();
            move |s: &mut S, tx: &mut Tx| {
                link.change_camera(s, tx, |camera, _| camera.zoom(factor));
            }
        };
        let whole = self.get_mut;
        let buttons = vec![
            parts::sign(
                kit,
                &glyphs::MINUS,
                &texts.zoom_out,
                format!("{key}/out"),
                zoom(1.0 / ZOOM),
            ),
            parts::sign(
                kit,
                &glyphs::PLUS,
                &texts.zoom_in,
                format!("{key}/in"),
                zoom(ZOOM),
            ),
            parts::word(
                kit,
                &texts.fit,
                format!("{key}/fit"),
                None,
                move |s: &mut S, _| whole(s).fit(),
            ),
        ];
        parts::group(kit, buttons)
    }

    /// The sides from which to look.
    fn sides(&self, key: &str, texts: &SceneMessages, kit: &Kit) -> El {
        let sides = [
            (Direction::Corner, &texts.corner, "corner"),
            (Direction::Front, &texts.front, "front"),
            (Direction::Right, &texts.right, "right"),
            (Direction::Top, &texts.top, "top"),
        ];
        let buttons = sides.map(|(side, name, part)| {
            let link = self.clone();
            let press = move |s: &mut S, tx: &mut Tx| link.turn_to(s, side, tx);
            parts::word(kit, name, format!("{key}/{part}"), None, press)
                .label(format!("{} {}", texts.look_from, name))
        });
        parts::group(kit, buttons.into())
            .role("group")
            .label(texts.look_from.clone())
    }

    /// What a press on the canvas does, and the section plane.
    fn choices(&self, s: &S, texts: &SceneMessages, kit: &Kit) -> El {
        let state = (self.get)(s);
        let key = &state.shared.key;
        let mut tools = Vec::new();
        if !self.guided {
            tools.push((Tool::Turn, &texts.turn, "turn"));
            tools.push((Tool::Pan, &texts.pan, "pan"));
            if self.flies {
                tools.push((Tool::Fly, &texts.fly, "fly"));
            }
        }
        if self.tools {
            tools.push((Tool::Move, &texts.move_tool, "move"));
            tools.push((Tool::Measure, &texts.measure, "measure"));
        }
        let mut buttons: Vec<El> = tools
            .into_iter()
            .map(|(tool, name, part)| {
                let (get_mut, guided) = (self.get_mut, self.guided);
                let press = move |s: &mut S, _: &mut Tx| {
                    let state = get_mut(s);
                    // Without the tools for the camera, a second press puts a tool away.
                    let away = guided && state.tool == tool;
                    state.set_tool(if away { Tool::Turn } else { tool });
                    state.measuring = Measuring::Empty;
                };
                let on = Some(state.tool == tool);
                parts::word(kit, name, format!("{key}/{part}"), on, press)
            })
            .collect();
        if self.tools {
            let link = self.clone();
            let cut = move |s: &mut S, _: &mut Tx| {
                let middle = link.range(s, Axis::X);
                let state = (link.get_mut)(s);
                state.section = match state.section {
                    Some(_) => None,
                    None => Some(Section::new(Axis::X, (middle[0] + middle[1]) / 2.0)),
                };
            };
            let on = Some(state.section.is_some());
            let name = &texts.section;
            buttons.push(parts::word(kit, name, format!("{key}/section"), on, cut));
        }
        parts::group(kit, buttons)
            .role("group")
            .label(texts.dragging.clone())
    }

    /// From where to where the scene reaches along an axis.
    fn range(&self, s: &S, axis: Axis) -> [f32; 2] {
        let [low, high] = (self.scene)(s).bounds().unwrap_or([[0.0; 3], [1.0; 3]]);
        [low[axis.index()], high[axis.index()]]
    }

    /// The controls of the section plane, while there is one.
    pub(super) fn section_bar(&self, s: &S, kit: &Kit) -> Option<El> {
        let state = (self.get)(s);
        let section = state.section?;
        let texts = messages(kit);
        let key = &state.shared.key;
        let layout = parts::measures(kit);
        let link = self.clone();
        let axes = SegmentedControl::new(&Axis::ALL.map(Axis::letter), Some(section.axis.index()))
            .key(format!("{key}/axis"))
            .label(texts.section_axis.clone())
            .segment_size(layout.row * 1.2, layout.row)
            .on_pick(move |s: &mut S, at: usize, _: &mut Tx| {
                if let Some(axis) = Axis::ALL.get(at).copied() {
                    let [low, high] = link.range(s, axis);
                    let section = Section::new(axis, (low + high) / 2.0);
                    (link.get_mut)(s).section = Some(section);
                }
            })
            .build(kit);
        let [low, high] = self.range(s, section.axis);
        let get_mut = self.get_mut;
        let place = Slider::new(format!("{key}/place"), section.at)
            .range(low..=high.max(low + 1e-3))
            .label(texts.section_place.clone())
            .hide_label()
            .width(layout.row * 5.0)
            .value_text((self.lengths)(section.at))
            .on_change(move |s: &mut S, at: f32, _: bool| {
                if let Some(section) = &mut get_mut(s).section {
                    section.at = at;
                }
            })
            .build(kit);
        let turned = parts::word(
            kit,
            &texts.section_turn,
            format!("{key}/turned"),
            Some(section.turned),
            move |s: &mut S, _| {
                if let Some(section) = &mut get_mut(s).section {
                    section.turned = !section.turned;
                }
            },
        );
        let bar = parts::group(kit, vec![axes, place, turned])
            .gap(layout.space.related)
            .role("group")
            .label(texts.section);
        Some(bar)
    }
}
