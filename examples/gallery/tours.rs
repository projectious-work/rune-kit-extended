//! The page `tours` (`guided-tours@v1`): a made-up counter of a bakery with a list of first tasks and
//! a tour that points at its parts. The gallery is the host: it marks the tasks as done.

use rune::{El, ScrollSpec, Side, col, el, row, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::notices::{
    QuickStart, QuickStartEvent, QuickStartTask, Tour, TourEvent, TourState, TourStep,
};

use super::patterns::button;
use super::{Gallery, layout, space};

/// Who ordered what, and the price in cents.
const ORDERS: [(&str, &str, u32); 6] = [
    ("Ada Park", "2 rye breads", 840),
    ("Ben Ortiz", "1 plum cake", 2_650),
    ("Chi Nwosu", "12 rolls", 720),
    ("Dana Roth", "1 rye bread, 4 rolls", 660),
    ("Eli Sato", "3 pretzels", 540),
    ("Noa Levi", "1 birthday cake", 3_900),
];

/// The state of the page.
pub struct Counter {
    tour: TourState,
    tasks: Vec<QuickStartTask>,
    hidden: bool,
    orders: usize,
    said: String,
}

fn tasks() -> Vec<QuickStartTask> {
    let task = QuickStartTask::new;
    vec![
        task(
            "tour",
            "Look around",
            "Five steps show what is where.",
            "Take the tour",
        ),
        task(
            "order",
            "Write down an order",
            "It stands in the list at once.",
            "Add an order",
        ),
        task(
            "close",
            "Close the day",
            "The sum goes to the books.",
            "Close the day",
        ),
    ]
}

fn steps() -> [TourStep; 5] {
    [
        TourStep::new(
            "Welcome to the counter",
            "This short tour shows the parts of the page. You can leave it at any time.",
        ),
        TourStep::new("New orders", "Write down here what a customer wants.").at("tours-new"),
        TourStep::new("First steps", "These tasks help you to set up the counter.")
            .at("tours-start"),
        TourStep::new(
            "Orders of today",
            "The list holds what is still to be collected, the oldest order first.",
        )
        .at("tours-orders")
        .side(Side::Top),
        TourStep::new(
            "The sum",
            "Close the day here when the last order is collected.",
        )
        .at("tours-sum")
        .side(Side::Top),
    ]
}

impl Counter {
    /// The page as it starts.
    pub fn new() -> Counter {
        Counter {
            tour: TourState::default(),
            tasks: tasks(),
            hidden: false,
            orders: 4,
            said: "Take the tour, or begin with a task.".into(),
        }
    }

    fn done(&mut self, id: &str) {
        for task in self.tasks.iter_mut().filter(|t| t.id.as_str() == id) {
            task.done = true;
        }
    }

    fn add(&mut self) {
        self.orders = (self.orders + 1).min(ORDERS.len());
        self.done("order");
        self.said = "An order was added.".into();
    }

    fn close(&mut self) {
        self.orders = 0;
        self.done("close");
        self.said = "The day is closed.".into();
    }

    fn tour_event(&mut self, event: TourEvent) {
        match event {
            TourEvent::StepShown(step) => self.said = format!("Step {} shows.", step + 1),
            TourEvent::Finished => {
                self.done("tour");
                self.said = "You have seen the whole tour.".into();
            }
            TourEvent::Skipped(step) => {
                self.said = format!("You left the tour at step {}.", step + 1)
            }
            // What a later version adds.
            _ => {}
        }
    }

    fn start_event(&mut self, event: &QuickStartEvent) {
        match event {
            QuickStartEvent::Begun(id) => match id.as_str() {
                "tour" => self.tour.start(),
                "order" => self.add(),
                _ => self.close(),
            },
            QuickStartEvent::Hidden => {
                self.hidden = true;
                self.said = "The first steps are hidden.".into();
            }
            _ => {}
        }
    }
}

fn price(cents: u32) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// A line of the list of orders.
fn line(k: &Kit, name: &str, what: &str, cents: u32) -> El {
    let words = |words: String| {
        text(words)
            .font(k.ty.body)
            .color(k.c.text_base)
            .selectable(true)
            .selection_color(k.selection())
    };
    row()
        .w_full()
        .gap(space::of(k).group)
        .py(space::of(k).related)
        .child(
            col()
                .w(0.0)
                .grow(1.0)
                .min_w(0.0)
                .child(words(name.to_owned()))
                .child(layout::status(k, "", what).role("none").wrap()),
        )
        .child(words(price(cents)))
}

/// A part of the counter with a heading.
fn part(k: &Kit, key: &str, title: &str, lines: impl IntoIterator<Item = El>) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .padding(space::of(k).page)
        .gap(space::of(k).related)
        .radius(k.radius.lg)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_muted)
        .child(layout::heading(k, title))
        .children(lines)
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let counter = &state.counter;
    Tour::new("tours-tour", &steps(), |g: &mut Gallery| {
        &mut g.counter.tour
    })
    .on_event(|g: &mut Gallery, event, _| g.counter.tour_event(event))
    .build(&counter.tour, k, &mut state.layers.borrow_mut());
    let start = (!counter.hidden).then(|| {
        QuickStart::new("tours-start", "First steps", &counter.tasks)
            .on_event(|g: &mut Gallery, event, _| g.counter.start_event(&event))
            .build(k)
    });
    let orders = &ORDERS[..counter.orders];
    let lines = orders
        .iter()
        .map(|(name, what, cents)| line(k, name, what, *cents));
    let sum = orders.iter().map(|order| order.2).sum();
    let items = [
        button(k, "tours-new", "New order", |g| g.counter.add()),
        button(k, "tours-tour-start", "Start the tour", |g| {
            g.counter.tour.start()
        }),
        button(k, "tours-reset", "Reset", |g| *g.counter = Counter::new()),
        layout::status(k, "tours/said", &counter.said)
            .wrap()
            .shrink()
            .min_w(0.0),
    ];
    let ring = space::ring(k);
    let main = col()
        .key("tours-parts")
        .self_stretch()
        .grow(1.0)
        .min_h(0.0)
        .padding(ring)
        // The cards keep in line with the title, and the focus rings have room.
        .mx(-ring)
        .gap(space::of(k).section)
        .scroll(ScrollSpec::default())
        .children(start)
        .child(part(k, "tours-orders", "Orders of today", lines))
        .child(part(
            k,
            "tours-sum",
            "Sum",
            [line(k, "All orders", "Without what is already paid", sum)],
        ))
        .child(el());
    layout::work(k, Some(layout::controls(k, items)), main, None)
}
