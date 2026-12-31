//! A host of the views, its made-up appointments and what the tests ask of the window.

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::schedule::{
    Appointment, Bookable, Repeat, Repeats, Rule, Schedule, When,
};
use rune_kit_extended::model::time::{Date, Instant, Weekday, WorkCalendar, WorkInterval, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use serde_json::Value;

/// How a test shows a view.
#[derive(Clone, Copy)]
pub struct Look {
    pub size: (f32, f32),
    pub dark: bool,
    pub touch: bool,
}

pub const WIDE: Look = Look {
    size: (1100.0, 720.0),
    dark: false,
    touch: false,
};
pub const PHONE: Look = Look {
    size: (390.0, 780.0),
    dark: false,
    touch: true,
};

impl Look {
    pub fn kit(self) -> Kit {
        Kit::neutral(self.dark).with_touch_controls(self.touch)
    }

    pub fn dark(self) -> Look {
        Look { dark: true, ..self }
    }
}

pub fn berlin() -> Zone {
    Zone::new("Europe/Berlin").unwrap()
}

pub fn date(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

/// A time of March 2026 in Berlin, such as `(2, 9, 30)` for the 2nd at half past nine.
pub fn at((day, hour, minute): (i8, i64, i64)) -> Instant {
    let wall = date(day).day_number() * 86_400_000 + (hour * 60 + minute) * 60_000;
    berlin().instant_of_wall(wall).unwrap()
}

pub fn times(from: (i8, i64, i64), to: (i8, i64, i64)) -> When {
    When::Times {
        start: at(from),
        end: at(to),
    }
}

pub fn days(first: i8, last: i8) -> When {
    When::Days {
        start: date(first),
        end: date(last + 1),
    }
}

/// Monday the 2nd to Sunday the 8th of March 2026 has them all.
pub fn appointments() -> Vec<Appointment> {
    let daily = Rule::new(Repeats::Weekly(vec![
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
    ]));
    let weekly = Rule::new(Repeats::Weekly(vec![Weekday::Thursday]));
    vec![
        Appointment::new("standup", "Stand-up", times((2, 9, 0), (2, 9, 15)))
            .repeating(Repeat::new(daily, berlin())),
        Appointment::new("review", "Design review", times((2, 10, 0), (2, 11, 30)))
            .note("Room Elbe")
            .resources(["elbe", "mira"]),
        Appointment::new(
            "call",
            "Call with the supplier",
            times((2, 10, 30), (2, 11, 0)),
        )
        .color(1)
        .resources(["theo"]),
        Appointment::new("lunch", "Lunch with Noor", times((3, 12, 0), (3, 13, 0))).color(2),
        Appointment::new("plan", "Planning", times((4, 13, 0), (4, 16, 0)))
            .color(3)
            .note("Bring the roadmap")
            .resources(["elbe", "theo"]),
        Appointment::new("release", "Release night", times((5, 22, 0), (6, 1, 30))).color(4),
        Appointment::new(
            "onlinecourse",
            "Online course",
            times((5, 14, 0), (5, 15, 0)),
        )
        .color(2)
        .resources(["alster"])
        .repeating(Repeat::new(weekly, berlin())),
        Appointment::new("fair", "Trade fair", days(4, 6)).color(1),
        Appointment::new("holiday", "Holiday of Mira", days(2, 2)).color(2),
    ]
}

pub fn schedule() -> Schedule {
    Schedule::new(appointments()).unwrap()
}

pub fn office() -> WorkCalendar {
    WorkCalendar::default()
        .hours(&[WorkInterval::new(8 * 60, 18 * 60)])
        .unwrap()
}

pub fn bookables() -> Vec<Bookable> {
    vec![
        Bookable::new("elbe", "Room Elbe")
            .detail("12 seats")
            .hours(office()),
        Bookable::new("alster", "Room Alster")
            .detail("4 seats")
            .hours(office()),
        Bookable::new("mira", "Mira Vale").detail("Design"),
        Bookable::new("theo", "Theo Brandt").detail("Purchasing"),
        Bookable::new("van", "Van").detail("No. 3"),
    ]
}

pub fn id(text: &str) -> Id {
    Id::new(text)
}

pub fn settle<S>(rt: &mut Runtime<S>) {
    // The later frames let the transitions of a changed view finish.
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0] {
        rt.invalidate();
        rt.frame(dt);
    }
}

pub fn press<S>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

pub fn letter<S>(rt: &mut Runtime<S>, letter: &str) {
    press(rt, Key::Text(letter.into()));
}

pub fn click<S>(rt: &mut Runtime<S>, key: &str) {
    assert!(exists(rt, key), "nothing to press at {key}");
    rt.click(key);
    settle(rt);
}

/// The place and size of the element with this key.
pub fn place<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("no element {key}")).rect
}

pub fn exists<S>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().iter().any(|e| e.key.as_deref() == Some(key))
}

/// Everything that a screen reader finds, as one text.
pub fn spoken<S>(rt: &Runtime<S>) -> String {
    rt.accessibility_json().to_string()
}

/// The names of all elements with this role.
pub fn named<S>(rt: &Runtime<S>, role: &str) -> Vec<String> {
    fn collect(node: &Value, role: &str, out: &mut Vec<String>) {
        match node {
            Value::Object(fields) => {
                if role_of(fields) == role {
                    let name = fields.get("name").or_else(|| fields.get("label"));
                    out.push(name.and_then(Value::as_str).unwrap_or_default().into());
                }
                fields.values().for_each(|v| collect(v, role, out));
            }
            Value::Array(all) => all.iter().for_each(|v| collect(v, role, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    let tree: Value = serde_json::from_str(&spoken(rt)).unwrap();
    collect(&tree, role, &mut out);
    out
}

/// Draws the window into `target/scheduling/<name>.png`.
#[allow(clippy::disallowed_methods)] // The pictures are for people to look at.
pub fn picture<S>(rt: &mut Runtime<S>, size: (f32, f32), name: &str) {
    let scale = 2_u32;
    let size = (size.0 as u32 * scale, size.1 as u32 * scale);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        size,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/scheduling");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

/// The middle of the element with this key.
pub fn middle<S>(rt: &Runtime<S>, key: &str) -> [f32; 2] {
    let [x, y, w, h] = place(rt, key);
    [x + w / 2.0, y + h / 2.0]
}

/// Holds the pointer down on an element and moves it so far, without letting go.
pub fn hold<S>(rt: &mut Runtime<S>, key: &str, by: [f32; 2]) {
    let [x, y] = middle(rt, key);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    settle(rt);
    for part in [0.5, 1.0] {
        rt.pointer_move(x + part * by[0], y + part * by[1]);
        settle(rt);
    }
}

/// Drags an element so far and lets go there.
pub fn drag<S>(rt: &mut Runtime<S>, key: &str, by: [f32; 2]) {
    let [x, y] = middle(rt, key);
    hold(rt, key, by);
    rt.pointer_up(x + by[0], y + by[1]);
    settle(rt);
}

/// What was said to a screen reader since the last call.
pub fn said<S>(rt: &mut Runtime<S>) -> String {
    format!("{:?}", rt.take_announcements())
}

/// Gives the grid of a view the focus, by Tab as a user does.
pub fn focus<S>(rt: &mut Runtime<S>, key: &str) {
    for _ in 0..12 {
        press(rt, Key::Tab);
        let all = rt.elements();
        let mut focused = all.iter().filter(|e| e.focused);
        if focused.any(|e| e.key.as_deref() == Some(key)) {
            return;
        }
    }
    panic!("{key} is no tab stop");
}

/// The role without the hyphens that the names of the platform have.
fn role_of(fields: &serde_json::Map<String, Value>) -> String {
    let role = fields.get("role").and_then(Value::as_str);
    role.unwrap_or_default().replace('-', "")
}
