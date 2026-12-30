//! The page `exchange`: a plan as a file of Microsoft Project and back (`project-exchange@v1`). The
//! library reads and writes the text; the gallery touches the files and names what was lost.

use rune::{El, Tx, col};
use rune_kit_extended::model::exchange::{
    ExchangeLimits, Loss, LossKind, WriteProject, read_project, write_project,
};
use rune_kit_extended::model::time::{WorkCalendar, Zone};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::planning::{GanttState, GanttView};

use super::patterns::{button, words};
use super::{Gallery, export, files, layout, space};

/// A file as Project writes it, with things that a plan of this library does not hold.
const SAMPLE: &str = include_str!("assets/hall.xml");

/// The state of the page.
pub struct Exchange {
    name: String,
    gantt: GanttState,
    calendar: WorkCalendar,
    zone: Zone,
    /// What the last file did not take over.
    losses: Vec<Loss>,
    said: String,
}

impl Exchange {
    /// The page as it is first shown. `None` would be a mistake in the sample.
    pub fn new() -> Option<Exchange> {
        let zone = Zone::utc();
        let read = read_project(SAMPLE, &zone, ExchangeLimits::default()).ok()?;
        let mut gantt = GanttState::new("exchange-plan", read.plan, zone.clone());
        gantt.set_calendar(Some(read.calendar.clone()));
        Some(Exchange {
            name: read.name,
            gantt,
            calendar: read.calendar,
            zone,
            losses: read.losses,
            said: "Read from the sample file".into(),
        })
    }

    fn read(&mut self, bytes: &[u8]) {
        let Ok(text) = std::str::from_utf8(bytes) else {
            self.said = "The file is not in UTF-8, as Project writes it".into();
            return;
        };
        match read_project(text, &self.zone, ExchangeLimits::default()) {
            Ok(read) => {
                self.said = format!("Tasks read: {}", read.plan.tasks().len());
                self.name = read.name;
                self.gantt.set_plan(read.plan);
                self.gantt.set_calendar(Some(read.calendar.clone()));
                self.gantt.set_baseline(read.baseline);
                self.calendar = read.calendar;
                self.losses = read.losses;
            }
            // The plan before it stays.
            Err(error) => self.said = format!("Not read: {error}"),
        }
    }
}

/// The state of the page, which asks only while it is there.
fn own(g: &Gallery) -> &Exchange {
    g.exchange.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Exchange {
    g.exchange.as_mut().unwrap_or_else(|| unreachable!())
}

fn opened(g: &mut Gallery, outcome: Result<Vec<u8>, String>) {
    match outcome {
        Ok(bytes) => own_mut(g).read(&bytes),
        Err(error) => own_mut(g).said = error,
    }
}

fn save(g: &mut Gallery, tx: &mut Tx) {
    let own = own_mut(g);
    let with = WriteProject {
        name: &own.name,
        zone: &own.zone,
        calendar: &own.calendar,
        baseline: own.gantt.baseline(),
    };
    let (text, losses) = write_project(own.gantt.plan(), with);
    own.losses = losses;
    files::save(tx, "project.xml", text.into_bytes(), |g, outcome| {
        own_mut(g).said = match outcome {
            Ok(_) => "Saved. Open the file with Project.".into(),
            Err(error) => error,
        };
    });
}

/// What was lost, for a person.
fn told(loss: &Loss) -> String {
    let what = match loss.kind {
        LossKind::Constraint => "Rules for a date that a plan holds in part or not at all",
        LossKind::Deadline => "The time of day of deadlines; the days are kept",
        LossKind::Cost => "Costs",
        LossKind::Notes => "Notes",
        LossKind::Inactive => "Tasks that are switched off",
        LossKind::Dates => "Tasks whose dates do not fit; they are not scheduled",
        LossKind::LongMilestone => "Milestones that take time; they are ordinary tasks",
        LossKind::Link => "Links to tasks that are not in the file, or in a circle",
        LossKind::WorkingLag => "Delays in working time; they are whole days",
        LossKind::Lag => "Delays in percent; they are zero",
        LossKind::Material => "Material and costs among the resources",
        LossKind::Assignment => "Assignments that do not fit",
        LossKind::CalendarException => "Exceptions of a calendar that do not fit",
        LossKind::Baselines => "Baselines after the first",
        LossKind::AssumedHours => "Working hours were assumed: 8 to 12 and 13 to 17",
        LossKind::WrittenException => "Days of the calendar that the file cannot tell",
        LossKind::WorkAmount => "Amounts of work, which the file holds as shares",
        LossKind::Milliseconds => "Parts of a second",
        LossKind::Years => "Dates outside the years 1984 to 2149",
        LossKind::Pause => "Pauses that one side cannot tell",
        // Also what a later version adds.
        _ => "Other things",
    };
    format!("{what}: {}", loss.count)
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let Some(exchange) = &state.exchange else {
        return col();
    };
    let press = |key: &str, title: &str, press: fn(&mut Gallery, &mut Tx)| {
        Button::new(title.to_owned())
            .press_on_return(true)
            .on_press(press)
            .build(k)
            .key(key.to_owned())
    };
    let controls = [
        press("exchange/open", "Open a file", |_, tx| {
            files::open(tx, "Project XML", &["xml"], opened);
        }),
        press("exchange/save", "Save for Project", save),
        button(k, "exchange/sample", "Read the sample", |g| {
            own_mut(g).read(SAMPLE.as_bytes());
        }),
        layout::status(k, "exchange/said", &exchange.said),
    ];
    let plan = GanttView::new(
        "Plan",
        |g: &Gallery| &own(g).gantt,
        |g: &mut Gallery| &mut own_mut(g).gantt,
    )
    .build(state, k);
    let plan = export::on(state, k, "exchange-plan", |g| &own(g).gantt, plan);
    let lost = if exchange.losses.is_empty() {
        vec![words(k, "Everything was taken over.")]
    } else {
        exchange
            .losses
            .iter()
            .map(|loss| words(k, told(loss)))
            .collect()
    };
    let lost = col()
        .key("exchange/losses")
        .self_stretch()
        .gap(space::of(k).control)
        .children(lost);
    let main = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(space::of(k).section)
        .child(col().w_full().grow(1.0).min_h(0.0).child(plan))
        .child(layout::block(k, "Not taken over", lost));
    layout::work(k, Some(layout::controls(k, controls)), main, None)
}
