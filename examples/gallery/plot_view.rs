//! The page `plot`: the four scenes in a grid, each with its buttons (`GAL-004`, `GAL-005`).

use super::data::TASKS;
use super::dates::date;
use super::plots::{Move, Scene};
use super::shell::switch;
use super::{Gallery, phone, space};
use rune::{El, Tx, col, row, text};
use rune_kit::{Button, ControlSize, IconButton, IconButtonVariant, Kit, glyphs};
use rune_kit_extended::model::plot::{Axis, PlotInput};
use rune_kit_extended::view::render::PlotSurface;

/// The page scrolls instead of squeezing a plot further. The row with the gantt scene is the
/// taller one: below its height, not every task has room for its name.
const PLOT_MIN_H: f32 = 140.0;
const GANTT_MIN_H: f32 = 306.0;
/// Half the width of a date label; the surface centres a label on its tick and clips it.
const HALF_DATE: f32 = 34.0;
const PANEL_MIN_W: f32 = 380.0;

fn small(k: &Kit, scene: Scene, label: &'static str, on: fn(&mut Gallery)) -> El {
    Button::new(label)
        .control_size(ControlSize::Small)
        .on_press(on)
        .build(k)
        .key(format!("control/{}/{label}", scene.id()))
}

/// A sign that says its name to a pointer that rests on it and to a screen reader, as in a chart.
fn step_button(k: &Kit, scene: Scene, step: Move) -> El {
    let glyph = match step {
        Move::ZoomIn => &glyphs::PLUS,
        Move::ZoomOut => &glyphs::MINUS,
        Move::Earlier => &glyphs::CHEVRON_LEFT,
        Move::Later => &glyphs::CHEVRON_RIGHT,
        Move::Reset => &glyphs::FIT,
    };
    IconButton::new(glyph)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .help(step.label())
        .press_on_return(true)
        .on_press(move |s: &mut Gallery, _: &mut Tx| s.plot_button(scene, step))
        .build(k)
        .label(step.label())
        .key(format!("control/{}/{}", scene.id(), step.label()))
}

/// The task that the buttons move, and the buttons.
fn gantt_controls(state: &Gallery, k: &Kit) -> El {
    let scene = Scene::Gantt;
    row()
        .flex_wrap()
        .gap(space::of(k).related)
        .center_y()
        .child(
            text(format!("Task: {}", state.plots().selected_task()))
                .font(k.ty.ui)
                .color(k.c.text_muted)
                .single_line()
                .selectable(true)
                .selection_color(k.selection()),
        )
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
                .grow(1.0)
                .selectable(true)
                .selection_color(k.selection());
        }
    };
    let mut surface = PlotSurface::new(format!("plot/{}", scene.id()), scene.title(), &plot.state)
        .on_input(move |s: &mut Gallery, input: PlotInput, _| s.plot_input(scene, input));
    let (width, _) = plot.state.scene().size();
    let x = plot.state.viewport().x;
    surface = surface.tick_format(move |value, step, axis| match axis {
        Axis::Band => TASKS
            .get(value.floor() as usize)
            .map_or_else(String::new, |&name| name.to_owned()),
        Axis::Time => {
            let at = ((value - x.start()) / (x.end() - x.start())) as f32 * width;
            // An empty label is left out.
            if at < HALF_DATE || at > width - HALF_DATE {
                String::new()
            } else {
                date(value as i64)
            }
        }
        // The default text of the surface.
        Axis::Linear | Axis::Log => {
            let decimals = (-step.log10().floor()).clamp(0.0, 30.0) as usize;
            format!("{value:.decimals$}")
        }
    });
    surface.build(k)
}

/// The title of a panel and, at the end of its line, the buttons of the plot.
fn head(k: &Kit, scene: Scene) -> El {
    let title = text(scene.title())
        .font(k.ty.ui_medium)
        .color(k.c.text_base)
        .single_line()
        .grow(1.0)
        .selectable(true)
        .selection_color(k.selection());
    let steps = row()
        .gap(space::of(k).related)
        .children(Move::ALL.map(|step| step_button(k, scene, step)));
    row()
        .w_full()
        .flex_wrap()
        .gap(space::of(k).related)
        .center_y()
        .child(title)
        .child(steps)
}

fn plot_height(scene: Scene) -> f32 {
    match scene {
        Scene::Mixed | Scene::Large => PLOT_MIN_H,
        Scene::Candles | Scene::Gantt => GANTT_MIN_H,
    }
}

fn panel(state: &Gallery, k: &Kit, scene: Scene) -> El {
    let mut panel = col()
        .grow(1.0)
        .min_w(if phone::compact(k).on {
            0.0
        } else {
            PANEL_MIN_W
        })
        .padding(space::of(k).panel)
        .gap(space::of(k).related)
        .radius(k.radius.lg)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_muted)
        .child(head(k, scene))
        .child(
            row()
                .grow(1.0)
                .min_h(plot_height(scene))
                .child(surface(state, k, scene)),
        );
    if scene == Scene::Gantt {
        panel = panel.child(gantt_controls(state, k));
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
            .wrap()
            .w_full()
            .role("status")
            .selectable(true)
            .selection_color(k.selection())
    };
    row()
        .gap(space::of(k).group)
        .center_y()
        .child(
            switch(k, plots.accepts)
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
    let pair = if phone::compact(k).on {
        col()
    } else {
        row().flex_wrap()
    };
    pair.w_full()
        .grow(1.0)
        .gap(space::of(k).group)
        .items_stretch()
        .children(scenes.map(|scene| panel(state, k, scene)))
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .grow(1.0)
        .gap(space::of(k).group)
        .child(status(state, k))
        .child(pair(state, k, [Scene::Mixed, Scene::Large]))
        .child(pair(state, k, [Scene::Candles, Scene::Gantt]))
}
