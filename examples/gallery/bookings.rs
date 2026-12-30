//! The page `bookings`: rooms, people and a van booked by the hour (`resource-scheduler`). The
//! gallery is the host: it takes each free booking over and can undo it.

use rune::{El, Tx};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::schedule::{
    Appointment, Bookable, Repeat, Repeats, Rule, Schedule, When,
};
use rune_kit_extended::model::time::{Weekday, Zone};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::schedule::{
    BookingEvent, BookingState, BookingView, ScheduleProposal,
};

use super::appointments::{at, office, time};
use super::patterns::button;
use super::{Gallery, export, layout};

/// The state of the page.
pub struct Rooms {
    state: BookingState,
    before: Vec<Schedule>,
    made: usize,
    said: String,
}

fn resources() -> Vec<Bookable> {
    let room =
        |id: &str, name: &str, seats: &str| Bookable::new(id, name).detail(seats).hours(office());
    let person =
        |id: &str, name: &str, work: &str| Bookable::new(id, name).detail(work).hours(office());
    vec![
        room("elbe", "Room Elbe", "12 seats"),
        room("alster", "Room Alster", "4 seats"),
        room("studio", "Studio", "Camera and light"),
        person("mira", "Mira Vale", "Design"),
        person("noor", "Noor Hale", "Development"),
        person("theo", "Theo Brandt", "Purchasing"),
        Bookable::new("van", "Van").detail("Three seats"),
    ]
}

fn bookings() -> Vec<Appointment> {
    let zone = Zone::new("Europe/Berlin").unwrap_or_else(|_| Zone::utc());
    let days = vec![Weekday::Monday, Weekday::Wednesday];
    let course = Repeat::new(Rule::new(Repeats::Weekly(days)), zone);
    let all = [
        at("review", "Design review", 0, 600, 690).map(|a| a.resources(["elbe", "mira", "noor"])),
        at("interview", "Interview", 0, 660, 720)
            .map(|a| a.color(4).note("Booked twice").resources(["elbe"])),
        at("supplier", "Supplier talk", 0, 540, 600)
            .map(|a| a.color(1).resources(["alster", "theo"])),
        at("course", "Online course", 0, 840, 930)
            .map(|a| a.color(2).resources(["alster"]).repeating(course)),
        at("photos", "Product photos", 0, 780, 960)
            .map(|a| a.color(3).resources(["studio", "mira"])),
        at("fair", "Drive to the fair", 0, 420, 780).map(|a| a.color(1).resources(["van"])),
        at("code", "Work on the export", 0, 780, 1020).map(|a| a.resources(["noor"])),
        at("budget", "Budget", 1, 600, 720).map(|a| a.color(2).resources(["elbe", "theo"])),
        at("film", "Short film", 2, 540, 900).map(|a| a.color(3).resources(["studio", "noor"])),
    ];
    all.into_iter().flatten().collect()
}

impl Rooms {
    pub fn new() -> Rooms {
        let zone = Zone::new("Europe/Berlin").unwrap_or_else(|_| Zone::utc());
        // The identities are fixed and distinct, so the schedule is never refused.
        let schedule = Schedule::new(bookings()).unwrap_or_default();
        Rooms {
            state: BookingState::new("rooms", schedule, resources(), zone),
            before: Vec::new(),
            made: 0,
            said: "Drag a booking to another time or row.".into(),
        }
    }

    fn title(&self, id: &Id) -> String {
        let found = self.state.schedule().appointment(id);
        found.map(|a| a.title().to_owned()).unwrap_or_default()
    }

    fn take(&mut self, schedule: Schedule) {
        self.before.push(self.state.schedule().clone());
        if self.before.len() > 50 {
            self.before.remove(0);
        }
        self.state.set_schedule(schedule);
    }

    fn undo(&mut self) {
        if let Some(schedule) = self.before.pop() {
            self.state.set_schedule(schedule);
            self.said = "Undone".into();
        }
    }

    fn decide(&mut self, proposal: &ScheduleProposal) {
        let title = self.title(&proposal.change.occurrence.appointment);
        if let Ok(schedule) = self.state.schedule().applied(&proposal.change) {
            self.take(schedule);
            let _ = self.state.accept(proposal.number);
            self.said = format!("Booked: {title}");
        } else {
            let _ = self
                .state
                .reject(proposal.number, "The bookings have changed");
            self.said = format!("Refused: {title}");
        }
    }

    fn add(&mut self, resource: &Id, when: When) {
        self.made += 1;
        let id = format!("new-{}", self.made);
        let mut all = self.state.schedule().appointments().to_vec();
        all.push(Appointment::new(id, "New booking", when).resources([resource.to_string()]));
        if let Ok(schedule) = Schedule::new(all) {
            self.take(schedule);
            self.said = "Added: New booking".into();
        }
    }

    fn event(&mut self, event: BookingEvent) {
        match event {
            BookingEvent::Selected(Some(id)) => {
                self.said = format!("Selected: {}", self.title(&id.appointment));
            }
            BookingEvent::Activated(id) => {
                self.said = format!("Opened: {}", self.title(&id.appointment));
            }
            BookingEvent::Requested { resource, when } => self.add(&resource, when),
            BookingEvent::Proposed(proposal) => self.decide(&proposal),
            // Where the user goes and what is not chosen any more needs no word.
            _ => {}
        }
    }
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let rooms = &state.rooms;
    let mut view = BookingView::new(
        "Rooms and people",
        |g: &Gallery| &g.rooms.state,
        |g| &mut g.rooms.state,
    )
    .editable(true)
    .on_event(|g: &mut Gallery, event, _: &mut Tx| g.rooms.event(event));
    if let Some(now) = time(0, 10 * 60 + 40) {
        view = view.now(now);
    }
    let mut items = Vec::new();
    if !rooms.before.is_empty() {
        items.push(button(k, "rooms/undo", "Undo last change", |g| {
            g.rooms.undo()
        }));
    }
    let said = layout::status(k, "rooms/said", &rooms.said);
    let view = export::on(
        state,
        k,
        "bookings",
        |g| &g.rooms.state,
        view.build(state, k),
    );
    layout::told(
        k,
        Some(layout::controls(k, items)),
        said,
        layout::panel(k, view),
        None,
    )
}
