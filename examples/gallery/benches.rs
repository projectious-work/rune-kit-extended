//! The page `workbench`: the choice between the workbenches, and the gallery as the host of the
//! three of `workbench-examples@v1`. The workbenches themselves are each in one file of their own.

use rune::{El, KeyEvent, Tx, col, row};
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit, SegmentedControl};
use rune_kit_extended::view::patterns::{
    Command, CommandPalette, CommandPaletteEvent, CommandPaletteState, StatePanel,
};

use super::bench_analytics::{self, Analytics};
use super::bench_project::{self, Project};
use super::bench_report::{self, Report};
use super::{Gallery, Page, patterns, space, workbench};

/// A workbench of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bench {
    /// The linked workbench (`linked-workbench@v1`).
    Customers,
    /// A grid with two charts.
    Analytics,
    /// A plan, the work of people and the properties of a task.
    Project,
    /// A document made from two assumptions.
    Report,
}

const BENCHES: [(Bench, &str, &str); 4] = [
    (Bench::Customers, "customers", "Customers"),
    (Bench::Analytics, "analytics", "Analytics"),
    (Bench::Project, "project", "Project"),
    (Bench::Report, "report", "Report"),
];

/// The state of the three workbenches and of the choice.
pub struct Benches {
    pub(super) shown: Bench,
    pub(super) analytics: Option<Analytics>,
    pub(super) project: Option<Project>,
    pub(super) report: Report,
    palette: CommandPaletteState,
    commands: Vec<Command>,
}

impl Benches {
    pub fn new() -> Benches {
        Benches {
            shown: Bench::Customers,
            analytics: Analytics::new(),
            project: Project::new(),
            report: Report::new(),
            palette: CommandPaletteState::new("bench/palette"),
            commands: Vec::new(),
        }
    }

    /// The analytics workbench.
    #[allow(dead_code)] // Used by the tests.
    pub fn analytics(&self) -> Option<&Analytics> {
        self.analytics.as_ref()
    }

    /// The planning workbench.
    #[allow(dead_code)] // Used by the tests.
    pub fn project(&self) -> Option<&Project> {
        self.project.as_ref()
    }

    /// The report workbench.
    #[allow(dead_code)] // Used by the tests.
    pub fn report(&self) -> &Report {
        &self.report
    }
}

// The page builds a workbench only while its state is there.
impl bench_analytics::Host for Gallery {
    fn analytics(&self) -> &Analytics {
        let own = self.benches.analytics.as_ref();
        own.unwrap_or_else(|| unreachable!())
    }

    fn analytics_mut(&mut self) -> &mut Analytics {
        let own = self.benches.analytics.as_mut();
        own.unwrap_or_else(|| unreachable!())
    }
}

impl bench_project::Host for Gallery {
    fn project(&self) -> &Project {
        let own = self.benches.project.as_ref();
        own.unwrap_or_else(|| unreachable!())
    }

    fn project_mut(&mut self) -> &mut Project {
        let own = self.benches.project.as_mut();
        own.unwrap_or_else(|| unreachable!())
    }
}

impl bench_report::Host for Gallery {
    fn report(&self) -> &Report {
        &self.benches.report
    }

    fn report_mut(&mut self) -> &mut Report {
        &mut self.benches.report
    }
}

/// The commands of the palette: those of the shown workbench.
fn commands_of(shown: Bench) -> Vec<Command> {
    let of = |id: &str, title: &str| Command::new(id, title).group("Workbench");
    let mut all = match shown {
        Bench::Customers => vec![
            of("hold", "Hold answers back"),
            of("tools", "Filters and columns"),
        ],
        Bench::Analytics => bench_analytics::commands(),
        Bench::Project => bench_project::commands(),
        Bench::Report => bench_report::commands(),
    };
    for (bench, id, title) in BENCHES {
        if bench != shown {
            all.push(of(&format!("open-{id}"), &format!("Open {title}")));
        }
    }
    all
}

fn open_palette(state: &mut Gallery) {
    state.benches.commands = commands_of(state.benches.shown);
    state.benches.palette.open();
}

fn run(state: &mut Gallery, id: &str, tx: &mut Tx) {
    let open = id.strip_prefix("open-");
    if let Some(&(bench, ..)) = BENCHES.iter().find(|b| open == Some(b.1)) {
        state.benches.shown = bench;
        return;
    }
    match state.benches.shown {
        Bench::Customers => {
            if let Some(customers) = &mut state.workbench {
                customers.command(id);
            }
        }
        Bench::Analytics => {
            if let Some(own) = &mut state.benches.analytics {
                bench_analytics::run(own, id);
            }
        }
        Bench::Project => {
            if let Some(own) = &mut state.benches.project {
                bench_project::run(own, id);
            }
        }
        Bench::Report => bench_report::run(&mut state.benches.report, id, tx),
    }
}

/// The window's keys: *Ctrl*+*K*, or *Cmd*+*K*, opens the palette of the shown workbench; other
/// pages keep their own keys.
pub fn on_key(state: &mut Gallery, event: &KeyEvent, tx: &mut Tx) -> bool {
    if state.page() == Page::Workbench && event.is_command('k') {
        open_palette(state);
        return true;
    }
    patterns::on_key(state, event, tx)
}

/// Hands a paste of the window to the grid of the shown workbench.
pub fn paste(state: &mut Gallery, text: &str, tx: &mut Tx) {
    match state.benches.shown {
        Bench::Customers => workbench::paste(state, text, tx),
        Bench::Analytics if state.benches.analytics.is_some() => {
            bench_analytics::paste(state, text, tx);
        }
        _ => {}
    }
}

/// The palette over the whole window, while it is open.
pub fn palette(state: &Gallery, k: &Kit) -> Vec<El> {
    let mut layer = Vec::new();
    CommandPalette::new(
        |s: &Gallery| &s.benches.palette,
        |s: &mut Gallery| &mut s.benches.palette,
        |s: &Gallery| &s.benches.commands,
    )
    .on_event(|s: &mut Gallery, event, tx| {
        if let CommandPaletteEvent::Run(id) = event {
            run(s, id.as_str(), tx);
        }
    })
    .build(state, k, &mut layer);
    layer
}

fn choice(state: &Gallery, k: &Kit) -> El {
    let titles = BENCHES.map(|b| b.2);
    let selected = BENCHES.iter().position(|b| b.0 == state.benches.shown);
    let mut control = SegmentedControl::new(&titles, selected)
        .label("Workbench")
        .key("bench")
        .width(Some(440.0));
    for (i, (_, id, _)) in BENCHES.iter().enumerate() {
        control = control.segment_key(i, format!("bench/{id}"));
    }
    let control = control
        .on_pick(|s: &mut Gallery, i, _| {
            if let Some(&(bench, ..)) = BENCHES.get(i) {
                s.benches.shown = bench;
            }
        })
        .build(k);
    let commands = Button::new("Commands")
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .on_press(open_palette)
        .build(k)
        .key("bench/commands");
    row()
        .gap(space::S)
        .items_center()
        .self_stretch()
        .children([control, commands])
}

/// The page; `width` is that of the window.
pub fn page(state: &Gallery, k: &Kit, width: f32) -> El {
    let broken = || StatePanel::failed("bench/broken").build(k);
    let shown = match state.benches.shown {
        Bench::Customers => workbench::page(state, k, width),
        Bench::Analytics if state.benches.analytics.is_some() => bench_analytics::view(state, k),
        Bench::Project if state.benches.project.is_some() => bench_project::view(state, k),
        Bench::Report => bench_report::view(state, k),
        _ => broken(),
    };
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space::S)
        .child(choice(state, k))
        .child(shown)
}
