//! The page `services`: the made-up resources of a made-up shop with their state and use
//! (`resource-catalog@v1`).

use rune::El;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::operations::{
    Resource, ResourceCatalog, ResourceEvent, ResourceState, ResourceStatus, Usage,
};

use super::patterns::button;
use super::{Gallery, layout};

/// The state of the page.
pub struct Services {
    state: ResourceState,
    broken: bool,
    said: String,
}

fn resources(broken: bool) -> Vec<Resource> {
    let of = |name: &str, kind: &str, place: &str, status| {
        Resource::new(name, name, kind, status).place(place)
    };
    let (service, database, machine) = ("Service", "Database", "Machine");
    let (main, second) = ("Frankfurt", "Dublin");
    let fine = ResourceStatus::Healthy;
    let mail = if broken {
        of("mail", service, second, ResourceStatus::Failed)
            .note("No answer since 09:14")
            .usage(Usage::unknown("CPU"))
            .usage(Usage::unknown("Memory"))
    } else {
        of("mail", service, second, fine)
            .usage(Usage::new("CPU", 0.12, "12 %"))
            .usage(Usage::new("Memory", 0.31, "0.6 of 2 GB"))
    };
    let mut all = vec![
        of("shop-web", service, main, fine)
            .usage(Usage::new("CPU", 0.34, "34 %"))
            .usage(Usage::new("Memory", 0.61, "2.4 of 4 GB")),
        of("shop-api", service, main, ResourceStatus::Changing)
            .note("Version 4.2 starts, 2 of 5 ready")
            .usage(Usage::new("CPU", 0.78, "78 %"))
            .usage(Usage::new("Memory", 0.55, "2.2 of 4 GB")),
        of("orders", database, main, ResourceStatus::Degraded)
            .note("The copy is 40 s behind")
            .usage(Usage::new("Storage", 0.93, "465 of 500 GB"))
            .usage(Usage::new("Connections", 0.42, "84 of 200")),
        mail,
        of("payment", service, main, fine)
            .usage(Usage::new("CPU", 0.22, "22 %"))
            .usage(Usage::new("Memory", 0.47, "0.9 of 2 GB")),
        of("archive", database, second, fine).usage(Usage::new("Storage", 0.18, "1.8 of 10 TB")),
        of("shop-test", service, second, ResourceStatus::Stopped),
    ];
    all.extend((1..=5_u32).map(|number| {
        let share = f64::from(number * 17 % 70) / 100.0;
        of(&format!("node-{number}"), machine, main, fine)
            .usage(Usage::new("CPU", share, format!("{:.0} %", share * 100.0)))
            .usage(Usage::new("Memory", 0.5, "32 of 64 GB"))
    }));
    all
}

impl Services {
    pub fn new() -> Services {
        let mut services = Services {
            state: ResourceState::new("services"),
            broken: true,
            said: "Press a card twice, or Enter, to open it.".into(),
        };
        services.show();
        services
    }

    fn show(&mut self) {
        // The names are fixed and each occurs once.
        let _ = self.state.set_resources(resources(self.broken));
    }

    fn event(&mut self, event: ResourceEvent) {
        if let ResourceEvent::Opened(id) = event {
            self.said = format!("The host would open the page of \u{201c}{id}\u{201d}.");
        }
    }
}

/// The body of the page. `narrow` is a window without room for columns.
pub(super) fn page(state: &Gallery, k: &Kit, narrow: bool) -> El {
    let services = &state.services;
    let label = if services.broken {
        "Repair the mail service"
    } else {
        "Break the mail service"
    };
    let repair = button(k, "services-mail", label, |s| {
        s.services.broken = !s.services.broken;
        s.services.show();
    });
    let note = layout::status(k, "services-note", &services.said);
    let controls = layout::controls(k, [repair, note]);
    let main = ResourceCatalog::new(
        |s: &Gallery| &s.services.state,
        |s: &mut Gallery| &mut s.services.state,
    )
    .on_event(|s, event, _| s.services.event(event))
    .compact(narrow)
    .build(state, k);
    layout::work(k, Some(controls), main, None)
}
