//! The page `plot`: the four scenes in a grid, each with its buttons (`GAL-004`, `GAL-005`).

use super::data::TASKS;
use super::dates::date;
use super::plots::{Move, Scene};
use super::{Gallery, space};
use rune::{El, col, el, row, text};
use rune_kit::{Button, ControlSize, Kit, Switch};
use rune_kit_extended::model::plot::{Axis, PlotInput};
use rune_kit_extended::view::render::PlotSurface;

/// The height below which the page scrolls instead of squeezing a plot further.
const PANEL_MIN_H: f32 = 300.0;
const PANEL_MIN_W: f32 = 380.0;

fn small(k: &Kit, scene: Scene, label: &'static str, on: fn(&mut Gallery)) -> El {
    Button::new(label)
        .control_size(ControlSize::Small)
        .on_press(on)
        .build(k)
        .key(format!("control/{}/{label}", scene.id()))
}

fn step_button(k: &Kit, scene: Scene, step: Move) -> El {
    Button::new(step.label())
        .control_size(ControlSize::Small)
        .on_press(move |s: &mut Gallery| s.plot_button(scene, step))
        .build(k)
        .key(format!("control/{}/{}", scene.id(), step.label()))
}

fn gantt_controls(k: &Kit) -> El {
    let scene = Scene::Gantt;
    row()
        .flex_wrap()
        .gap(space::XS)
        .center_y()
        .child(small(k, scene, "Previous task", |s| {
            s.task_select("Previous task", -1);
        }))
        .child(small(k, scene, "Next task", |s| {
            s.task_select("Next task", 1);
        }))
        .child(small(k, scene, "Move one day earlier", |s| {
            s.task_move("Move one day earlier", -1);
        }))
        .child(small(k, scene, "Move one day later", |s| {
            s.task_move("Move one day later", 1);
        }))
}

fn surface(state: &Gallery, k: &Kit, scene: Scene) -> El {
    let plot = match state.plots().get(scene) {
        Ok(plot) => plot,
        Err(error) => {
            return text(format!("The data cannot be shown: {error}"))
                .font(k.ty.ui)
                .color(k.c.danger.fg)
                .flex_wrap()
                .grow(1.0);
        }
    };
    let mut surface = PlotSurface::new(format!("plot/{}", scene.id()), scene.title(), &plot.state)
        .on_input(move |s: &mut Gallery, input: PlotInput, _| s.plot_input(scene, input));
    if scene == Scene::Gantt {
        surface = surface.tick_format(|value, _, axis| match axis {
            Axis::Band => TASKS
                .get(value.floor() as usize)
                .map_or_else(String::new, |&name| name.to_owned()),
            _ => date(value as i64),
        });
    }
    surface.build(k)
}

/// The title of a panel; for the gantt scene also the task that the buttons move.
fn title(state: &Gallery, k: &Kit, scene: Scene) -> El {
    let title = row().gap(space::S).child(
        text(scene.title())
            .font(k.ty.ui_medium)
            .color(k.c.text_base)
            .single_line(),
    );
    if scene != Scene::Gantt {
        return title;
    }
    title.child(el().grow(1.0)).child(
        text(format!("Task: {}", state.plots().selected_task()))
            .font(k.ty.ui)
            .color(k.c.text_muted)
            .single_line(),
    )
}

fn panel(state: &Gallery, k: &Kit, scene: Scene) -> El {
    let mut panel = col()
        .grow(1.0)
        .min_w(PANEL_MIN_W)
        .min_h(PANEL_MIN_H)
        .padding(space::M)
        .gap(space::S)
        .radius(k.radius.lg)
        .border(1.0, k.c.border_muted)
        .child(title(state, k, scene))
        .child(row().grow(1.0).min_h(0.0).child(surface(state, k, scene)))
        .child(
            row()
                .flex_wrap()
                .gap(space::XS)
                .children(Move::ALL.map(|step| step_button(k, scene, step))),
        );
    if scene == Scene::Gantt {
        panel = panel.child(gantt_controls(k));
    }
    panel
}

/// The switch of the host and what the pointer and the last proposal say.
fn status(state: &Gallery, k: &Kit) -> El {
    let plots = state.plots();
    let decision = plots
        .decision
        .clone()
        .unwrap_or_else(|| "No change proposed yet".to_owned());
    let line = |key: &'static str, content: String| {
        text(content)
            .key(key)
            .font(k.ty.ui)
            .color(k.c.text_base)
            .truncate()
            .w_full()
            .role("status")
    };
    row()
        .gap(space::XL)
        .center_y()
        .child(
            Switch::new(plots.accepts)
                .label("Host accepts changes")
                .key("gantt-switch")
                .on_toggle(|s: &mut Gallery| s.toggle_accepts())
                .build(k),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .child(line("decision-text", decision))
                .child(line("hover-text", plots.hover_text()).color(k.c.text_muted)),
        )
}

fn pair(state: &Gallery, k: &Kit, scenes: [Scene; 2]) -> El {
    row()
        .w_full()
        .grow(1.0)
        .gap(space::M)
        .flex_wrap()
        .items_stretch()
        .children(scenes.map(|scene| panel(state, k, scene)))
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .grow(1.0)
        .gap(space::M)
        .child(status(state, k))
        .child(pair(state, k, [Scene::Mixed, Scene::Large]))
        .child(pair(state, k, [Scene::Candles, Scene::Gantt]))
}
