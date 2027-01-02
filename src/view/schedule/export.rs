//! Appointments and bookings as subjects of an export (`chart-export`).

use rune_kit::Kit;

use super::ScheduleState;
use crate::model::export::{Sheet, SheetCell};
use crate::model::schedule::{Bookable, Schedule, When};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::ExportMessages;

fn text(text: &str) -> SheetCell {
    SheetCell::Text(text.to_owned())
}

/// What takes place on these days, one row for each time, on the clock of the view.
fn appointments(
    name: &str,
    schedule: &Schedule,
    range: [i64; 2],
    zone: &Zone,
    who: &[Bookable],
    words: &ExportMessages,
) -> Sheet {
    let mut out = Sheet::titled(
        name,
        [
            (&words.column_id, 14.0),
            (&words.column_name, 36.0),
            (&words.column_start, 18.0),
            (&words.column_end, 18.0),
            (&words.column_resource, 28.0),
            (&words.column_note, 36.0),
        ],
    );
    for found in schedule.within(range, zone).occurrences {
        let appointment = &schedule.appointments()[found.at];
        let [start, end] = match found.when {
            When::Days { .. } => {
                let [first, after] = found.when.days(zone);
                [first, (after - 1).max(first)].map(SheetCell::Date)
            }
            When::Times { .. } => found.when.wall(zone).map(SheetCell::Time),
        };
        let named = |id: &crate::model::base::Id| {
            let found = who.iter().find(|b| b.id() == id);
            found.map_or(id.as_str(), Bookable::name).to_owned()
        };
        let resources = schedule.resources_of(&found).iter().map(named);
        let resources = resources.collect::<Vec<_>>().join(", ");
        out.rows.push(vec![
            text(appointment.id().as_str()),
            text(appointment.title()),
            start,
            end,
            text(&resources),
            appointment.note_text().map_or(SheetCell::Empty, text),
        ]);
    }
    out
}

impl Exportable for ScheduleState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<ExportMessages>().file_appointments.clone()
    }

    fn export_whole(&self, whole: bool) {
        self.whole.set(whole);
    }

    /// What is on the days shown, in the time zone of the view.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let (name, range) = (&words.file_appointments, self.range());
        Some(appointments(
            name,
            self.schedule(),
            range,
            self.zone(),
            &[],
            &words,
        ))
    }
}

#[cfg(feature = "resource-booking")]
impl Exportable for super::BookingState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<ExportMessages>().file_bookings.clone()
    }

    fn export_whole(&self, whole: bool) {
        self.whole.set(whole);
    }

    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let (name, range, who) = (&words.file_bookings, self.range(), self.bookables());
        Some(appointments(
            name,
            self.schedule(),
            range,
            self.zone(),
            who,
            &words,
        ))
    }
}
