//! The gallery as the host of the three workbenches of `workbench-examples@v1`, and the command
//! palette of the four workbench pages. The workbenches themselves are each in one file of their
//! own.

use rune::{El, KeyEvent, Tx};
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit};
use rune_kit_extended::view::patterns::{
    Command, CommandPalette, CommandPaletteEvent, CommandPaletteState, StatePanel,
};

use super::bench_analytics::{self, Analytics};
use super::bench_project::{self, Project};
use super::bench_report::{self, Report};
use super::{Gallery, Page, patterns, phone, shell, workbench};

/// The pages of the workbenches.
const BENCHES: [Page; 4] = [
    Page::Customers,
    Page::Analytics,
    Page::Project,
    Page::Report,
];

/// The state of the three workbenches and of the palette.
pub struct Benches {
    pub(super) analytics: Option<Analytics>,
    pub(super) project: Option<Project>,
    pub(super) report: Report,
    palette: CommandPaletteState,
    commands: Vec<Command>,
}

impl Benches {
    pub fn new() -> Benches {
        Benches {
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

/// The commands of the palette: those of the shown workbench, and the ways to the others.
fn commands_of(shown: Page) -> Vec<Command> {
    let of = |id: &str, title: &str| Command::new(id, title).group("Workbench");
    let mut all = match shown {
        Page::Customers => vec![
            of("hold", "Hold answers back"),
            of("tools", "Filters and columns"),
        ],
        Page::Analytics => bench_analytics::commands(),
        Page::Project => bench_project::commands(),
        Page::Report => bench_report::commands(),
        _ => Vec::new(),
    };
    for page in BENCHES.into_iter().filter(|&p| p != shown) {
        let id = format!("open-{}", page.id());
        all.push(of(&id, &format!("Open {}", page.title())));
    }
    all
}

fn open_palette(state: &mut Gallery) {
    state.benches.commands = commands_of(state.page());
    state.benches.palette.open();
}

fn run(state: &mut Gallery, id: &str, tx: &mut Tx) {
    let open = id.strip_prefix("open-");
    if let Some(page) = BENCHES.into_iter().find(|p| open == Some(p.id())) {
        shell::go(state, tx, page, None);
        return;
    }
    match state.page() {
        Page::Customers => {
            if let Some(customers) = &mut state.workbench {
                customers.command(id);
            }
        }
        Page::Analytics => {
            if let Some(own) = &mut state.benches.analytics {
                bench_analytics::run(own, id);
            }
        }
        Page::Project => {
            if let Some(own) = &mut state.benches.project {
                bench_project::run(own, id);
            }
        }
        Page::Report => bench_report::run(&mut state.benches.report, id, tx),
        _ => {}
    }
}

/// The button that opens the palette, in the head of each workbench page.
pub fn commands_button(k: &Kit) -> El {
    Button::new("Commands")
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .on_press(open_palette)
        .build(k)
        .key("bench/commands")
}

/// The window's keys: *Ctrl*+*K*, or *Cmd*+*K*, opens the palette of the shown workbench; other
/// pages keep their own keys.
pub fn on_key(state: &mut Gallery, event: &KeyEvent, tx: &mut Tx) -> bool {
    if BENCHES.contains(&state.page()) && event.is_command('k') {
        open_palette(state);
        return true;
    }
    patterns::on_key(state, event, tx)
}

/// Hands a paste of the window to the grid of the shown workbench.
pub fn paste(state: &mut Gallery, text: &str, tx: &mut Tx) {
    match state.page() {
        Page::Customers => workbench::paste(state, text, tx),
        Page::Analytics if state.benches.analytics.is_some() => {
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

/// The workbench of the open page; `width` is that of the window.
pub fn page(state: &Gallery, k: &Kit, width: f32) -> El {
    match state.page() {
        Page::Customers => workbench::page(state, k, width),
        Page::Analytics if state.benches.analytics.is_some() => bench_analytics::view(state, k),
        Page::Project if state.benches.project.is_some() => bench_project::view(state, k),
        Page::Report => bench_report::view(state, k, phone::compact(k).on),
        _ => StatePanel::failed("bench/broken").build(k),
    }
}
