//! The pages of the network and of the capacity show the plan of the Project workbench, and change
//! it: each change goes into the one history of the workbench.

use rune::{El, col};
use rune_kit_extended::model::plan::WorkChange;
use rune_kit_extended::rune_kit::Kit;

use super::patterns::button;
use super::{Gallery, bench_project, layout, phone, space};

/// Makes a change that a page asks for. Whether the plan allows it.
pub fn change(g: &mut Gallery, change: &WorkChange, said: &str) -> bool {
    let project = g.benches.project.as_mut();
    let taken = project.is_some_and(|project| project.change(change, said));
    if taken {
        show(g);
    }
    taken
}

/// Gives both pages the plan as it is now.
pub fn show(g: &mut Gallery) {
    let Some(project) = &g.benches.project else {
        return;
    };
    if let Some(network) = &mut g.network {
        network.show(project.plan());
    }
    if let Some(workload) = &mut g.workload {
        workload.show(project.plan());
    }
}

fn run(g: &mut Gallery, command: &str) {
    if let Some(project) = &mut g.benches.project {
        bench_project::run(project, command);
    }
    show(g);
}

/// A page whose view stands between what happened last and the ways back. On a phone these stand
/// below the view, so that it does not move when they come.
pub fn told(k: &Kit, tools: Vec<El>, said: El, view: El) -> El {
    let tools = (!tools.is_empty()).then(|| layout::controls(k, tools));
    let view = layout::panel(k, view);
    if phone::compact(k).on {
        let below = col().gap(space::of(k).related).child(said).children(tools);
        return layout::told(k, None, below.key("page/said"), view, None);
    }
    layout::told(k, tools, said, view, None)
}

/// The ways back, where there is something to take back.
pub fn tools(g: &Gallery, k: &Kit, [undo, reset]: [&'static str; 2]) -> Vec<El> {
    let Some(project) = &g.benches.project else {
        return Vec::new();
    };
    let mut parts = Vec::new();
    if project.can_undo() {
        parts.push(button(k, undo, "Undo last change", |g| run(g, "undo")));
    }
    if project.is_changed() {
        parts.push(button(k, reset, "Reset", |g| run(g, "reset")));
    }
    parts
}
