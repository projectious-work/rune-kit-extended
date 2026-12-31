//! 3D bodies with the tools that move, measure and cut, and a 2D floor plan with the same desks.

use std::sync::Arc;

use rune_kit_extended::model::base::{Id, LinkContext};
use rune_kit_extended::rune::{Cx, El};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended_scene::flat::{Figure, Object2, Polygon, Scene2};
use rune_kit_extended_scene::solid::{Mesh, Object3, Scene3, Shape};
use rune_kit_extended_scene::{
    SceneError, SceneEvent, SceneState2, SceneState3, SceneView2, SceneView3, Stage, Tone,
};

use super::App;

/// Name, middle on the floor in metres, and whether someone sits there.
const DESKS: [(&str, [f32; 2], bool); 6] = [
    ("Desk 1", [1.5, 1.2], true),
    ("Desk 2", [3.5, 1.2], false),
    ("Desk 3", [5.5, 1.2], true),
    ("Desk 4", [1.5, 3.6], true),
    ("Desk 5", [3.5, 3.6], false),
    ("Desk 6", [5.5, 3.6], true),
];
const DESK: [f32; 2] = [1.4, 0.8];
const ROOM: [f32; 2] = [8.0, 5.0];

/// One room as a 3D scene and as a plan; both show the same desks.
pub struct Office {
    pub solid: Scene3,
    pub solid_state: SceneState3,
    pub flat: Scene2,
    pub flat_state: SceneState2,
    link: LinkContext,
}

fn desk(at: usize) -> Id {
    Id::new(format!("desk-{at}"))
}

fn tone(taken: bool) -> Tone {
    if taken { Tone::Accent } else { Tone::Good }
}

fn words(taken: bool) -> &'static str {
    if taken { "taken" } else { "free" }
}

fn solid() -> Result<Scene3, SceneError> {
    let cube = Arc::new(Mesh::cuboid([1.0; 3])?);
    let form = || Shape::from(Arc::clone(&cube));
    let mut objects = Vec::new();
    for (at, (name, [x, z], taken)) in DESKS.into_iter().enumerate() {
        objects.push(
            Object3::new(desk(at), name, form())
                .at([x, 0.375, z])
                .scale([DESK[0], 0.75, DESK[1]])
                .tone(tone(taken))
                .state(words(taken))
                .movable()
                .labelled(),
        );
    }
    let [wide, deep] = ROOM;
    for (id, at, size) in [
        ("floor", [wide / 2.0, -0.05, deep / 2.0], [wide, 0.1, deep]),
        ("back", [wide / 2.0, 0.6, -0.05], [wide, 1.2, 0.1]),
        ("side", [-0.05, 0.6, deep / 2.0], [0.1, 1.2, deep]),
    ] {
        let wall = Object3::new(Id::new(id), "Wall", form()).at(at).scale(size);
        objects.push(wall.tone(Tone::Quiet).scenery());
    }
    let pillar = Object3::new(Id::new("pillar"), "Pillar", Mesh::cylinder(0.2, 2.0)?);
    objects.push(pillar.at([7.2, 1.0, 1.2]).tone(Tone::Neutral));
    let lamp = Object3::new(Id::new("lamp"), "Lamp", Mesh::ball(0.3)?);
    objects.push(lamp.at([7.2, 0.3, 3.6]).tone(Tone::Warning).movable());
    Scene3::new(objects)
}

fn flat() -> Result<Scene2, SceneError> {
    let [wide, deep] = ROOM;
    let floor = vec![[0.0, 0.0], [wide, 0.0], [wide, deep], [0.0, deep]];
    let floor = Figure::Polygon(Arc::new(Polygon::new(floor)?));
    let mut objects = vec![
        Object2::new(Id::new("floor"), "Floor", floor)
            .tone(Tone::Quiet)
            .scenery(),
    ];
    for (at, (name, place, taken)) in DESKS.into_iter().enumerate() {
        let figure = Figure::Box {
            width: DESK[0],
            height: DESK[1],
            corner: 0.08,
        };
        objects.push(
            Object2::new(desk(at), name, figure)
                .at(place)
                .tone(tone(taken))
                .state(words(taken))
                .movable()
                .labelled(),
        );
    }
    let pillar = Figure::Circle { radius: 0.2 };
    objects.push(Object2::new(Id::new("pillar"), "Pillar", pillar).at([7.2, 1.2]));
    Scene2::new(objects)?.grid(0.5)
}

impl Office {
    pub fn new() -> Result<Office, SceneError> {
        Ok(Office {
            solid: solid()?,
            solid_state: SceneState3::new("office"),
            flat: flat()?,
            flat_state: SceneState2::new("plan"),
            link: LinkContext::default(),
        })
    }

    /// The host allows a move inside the room and applies it to both scenes.
    fn move_desk(&mut self, id: &Id, [x, z]: [f32; 2]) {
        let place = [
            x.clamp(DESK[0] / 2.0, ROOM[0] - DESK[0] / 2.0),
            z.clamp(DESK[1] / 2.0, ROOM[1] - DESK[1] / 2.0),
        ];
        // What only one of the scenes shows is unknown to the other.
        let _ = self.flat.change(id, |object| object.at = place);
        let _ = self.solid.change(id, |object| {
            object.at = [place[0], object.at[1], place[1]];
        });
    }

    fn select(&mut self, source: &str, ids: impl IntoIterator<Item = Id>) {
        let ids: Vec<Id> = ids.into_iter().collect();
        if self.link.select(Id::new(source), ids.clone()).is_some() {
            self.solid_state.select(ids.clone());
            self.flat_state.select(ids);
        }
    }
}

pub fn solid_view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    SceneView3::new(
        "Office",
        stage,
        |a: &App| &a.office.solid,
        |a| &a.office.solid_state,
        |a| &mut a.office.solid_state,
    )
    .tools()
    .format_length(|metres| format!("{metres:.2} m"))
    .on_event(|a: &mut App, event, _| match event {
        SceneEvent::Selected(ids) => a.office.select("solid", ids),
        SceneEvent::Moved { id, to, .. } => a.office.move_desk(&id, [to[0], to[2]]),
        _ => {}
    })
    .build(app, cx, kit)
}

pub fn flat_view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    SceneView2::new(
        "Floor plan",
        stage,
        |a: &App| &a.office.flat,
        |a| &a.office.flat_state,
        |a| &mut a.office.flat_state,
    )
    .on_event(|a: &mut App, event, _| match event {
        SceneEvent::Selected(ids) => a.office.select("flat", ids),
        SceneEvent::Moved { id, to, .. } => a.office.move_desk(&id, to),
        _ => {}
    })
    .build(app, cx, kit)
}
