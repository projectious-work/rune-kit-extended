//! The host of the tests of the views of a plan: one for all four, because their contracts ask for
//! the same switches, answers and elements.

use rune_kit_extended::model::base::{Applied, Id, Loadable};
use rune_kit_extended::model::plan::{Plan, PlanChange, WorkChange};
use rune_kit_extended::model::time::{Date, Weekday, WorkCalendar};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Key, Runtime, Tx};
use rune_kit_extended::rune_kit::{Kit, root};
use rune_kit_extended::view::messages::{Locale, Messages, PlanEditMessages, PlanWorkMessages};
use rune_kit_extended::view::planning::{
    CalendarEvent, CalendarState, CalendarView, CapacityEvent, CapacityState, CapacityView,
    PlanProposal, ResourceEvent, ResourceState, ResourceView, RoadmapEvent, RoadmapState,
    RoadmapView, WorkProposal,
};
use rune_kit_extended::view::tokens::{Density, Design, PlanningTokens};

use crate::bench::{day_text, is_seen, marked, middle, name, named, press_at, texts};
use crate::planning_model::{id, office};
use crate::support::{click, focused, press, settle};

/// The state of a view, and how the host builds it.
pub trait Shown: Sized + 'static {
    type Event: Clone + std::fmt::Debug + PartialEq + 'static;
    fn el(desk: &PlanDesk<Self>, kit: &Kit, layer: &mut Vec<El>) -> El;
    fn plan(&self) -> &Plan;
    fn take(&mut self, plan: Plan);
    fn accept(&mut self, number: u64) -> Applied;
    fn reject(&mut self, number: u64, reason: &str) -> Applied;
    /// The proposals that wait for an answer.
    fn open_numbers(&self) -> Vec<u64>;
    fn current(&self) -> Option<&Id>;
    fn go_to(&mut self, task: &Id) -> bool;
    /// All that the events of the view tell about its state.
    fn snapshot(&self) -> String;
}

pub struct PlanDesk<T: Shown> {
    pub state: T,
    pub events: Vec<T::Event>,
    /// The state as it was when the last event arrived.
    pub at_event: String,
    pub work: Vec<WorkProposal>,
    pub editable: bool,
    pub structure: bool,
    pub locked: Vec<Id>,
    pub pending: Vec<Id>,
    pub today: Option<Date>,
    pub data: Loadable<()>,
    pub sunday_first: bool,
    /// The texts without marks, for narrow windows.
    pub plain: bool,
    pub german: bool,
    pub density: Option<Density>,
    /// How often the view asked how a date is written.
    pub dated: std::rc::Rc<std::cell::Cell<usize>>,
}

pub type Window<T> = Runtime<PlanDesk<T>>;

impl<T: Shown> PlanDesk<T> {
    /// A view for reading.
    pub fn new(state: T) -> PlanDesk<T> {
        PlanDesk {
            state,
            events: Vec::new(),
            at_event: String::new(),
            work: Vec::new(),
            editable: false,
            structure: false,
            locked: Vec::new(),
            pending: Vec::new(),
            today: None,
            data: Loadable::Ready(()),
            sunday_first: false,
            plain: false,
            german: false,
            density: None,
            dated: std::rc::Rc::default(),
        }
    }

    pub fn editing(state: T) -> PlanDesk<T> {
        let mut desk = PlanDesk::new(state);
        desk.editable = true;
        desk
    }

    fn hear(&mut self, event: T::Event, _: &mut Tx) {
        self.at_event = self.state.snapshot();
        self.events.push(event);
    }

    fn work(&mut self, proposal: WorkProposal, _: &mut Tx) {
        self.work.push(proposal);
    }

    fn writes_dates(&self) -> impl Fn(Date) -> String + 'static {
        let dated = self.dated.clone();
        move |date| {
            dated.set(dated.get() + 1);
            day_text(date)
        }
    }
}

macro_rules! shown {
    ($state:ty, $view:ident, |$desk:ident, $start:ident| $more:expr $(, $layer:tt)?) => {
        fn el(desk: &PlanDesk<$state>, kit: &Kit, layer: &mut Vec<El>) -> El {
            let $desk = desk;
            let $start = $view::new("Work", |d: &PlanDesk<$state>| &d.state, |d| &mut d.state)
                .editable(desk.editable)
                .locked(desk.locked.clone())
                .data(desk.data.clone())
                .format_date(desk.writes_dates())
                .on_event(PlanDesk::hear);
            let mut view = $more;
            if let Some(today) = desk.today {
                view = view.today(today);
            }
            shown!(@build view, desk, kit, layer $(, $layer)?)
        }
        fn accept(&mut self, number: u64) -> Applied {
            <$state>::accept(self, number)
        }
        fn reject(&mut self, number: u64, reason: &str) -> Applied {
            <$state>::reject(self, number, reason)
        }
        fn open_numbers(&self) -> Vec<u64> {
            self.proposals().iter().map(|p| p.number).collect()
        }
        fn plan(&self) -> &Plan {
            <$state>::plan(self)
        }
        fn current(&self) -> Option<&Id> {
            <$state>::current(self)
        }
        fn go_to(&mut self, task: &Id) -> bool {
            <$state>::go_to(self, task)
        }
    };
    (@build $view:ident, $desk:ident, $kit:ident, $layer:ident) => {{
        let _ = $layer;
        $view.build($desk, $kit)
    }};
    (@build $view:ident, $desk:ident, $kit:ident, $layer:ident, layered) => {
        $view.build_in($desk, $kit, $layer)
    };
}

impl Shown for ResourceState {
    type Event = ResourceEvent;
    shown!(ResourceState, ResourceView, |desk, view| view
        .pending(desk.pending.clone())
        .on_proposal(PlanDesk::work));
    fn snapshot(&self) -> String {
        format!("{:?}", (self.cursor(), self.bucket(), self.current()))
    }
    fn take(&mut self, plan: Plan) {
        self.set_plan(plan);
    }
}

impl Shown for CalendarState {
    type Event = CalendarEvent;
    shown!(CalendarState, CalendarView, |desk, view| view
        .pending(desk.pending.clone()));
    fn snapshot(&self) -> String {
        format!("{:?}", (self.day(), self.mode(), self.current()))
    }
    fn take(&mut self, plan: Plan) {
        self.set_plan(plan);
    }
}

impl Shown for RoadmapState {
    type Event = RoadmapEvent;
    shown!(RoadmapState, RoadmapView, |desk, view| view
        .pending(desk.pending.clone())
        .structure(desk.structure));
    fn snapshot(&self) -> String {
        format!("{:?}", (self.level(), self.lanes().len(), self.current()))
    }
    fn take(&mut self, plan: Plan) {
        self.set_plan(plan);
    }
}

impl Shown for CapacityState {
    type Event = CapacityEvent;
    shown!(
        CapacityState,
        CapacityView,
        |_desk, view| view.on_proposal(PlanDesk::work),
        layered
    );
    fn snapshot(&self) -> String {
        format!(
            "{:?}",
            (
                self.selection(),
                (self.period(), self.mode()),
                self.current()
            )
        )
    }
    fn take(&mut self, plan: Plan) {
        let rules = self.rules().clone();
        self.set_data(plan, rules).unwrap();
    }
}

fn messages() -> Messages {
    marked!(
        Messages::default(),
        plan_and_more plan_close plan_day_list plan_list_next plan_list_previous plan_more plan_next
        plan_no_tasks plan_non_working plan_other_lane plan_over plan_over_days plan_pending_count
        plan_previous plan_today_on plan_week_of plan_without_days plan_year gantt_day gantt_week
        gantt_month gantt_quarter gantt_today gantt_pending gantt_locked gantt_milestone gantt_rejected
        gantt_no_dates gantt_no_dates_to_change gantt_no_locked gantt_no_milestone gantt_no_summary
        gantt_no_waiting capacity_hidden capacity_hidden_cell capacity_next_over capacity_previous_over
        capacity_no_capacity capacity_no_more capacity_none capacity_off capacity_over capacity_over_cell
        capacity_table capacity_table_of capacity_utilization capacity_summary capacity_up_to
        loading empty failed
    )
}

/// The color of what waits for an answer. Nothing else in the window is magenta.
const PENDING: [f32; 3] = [1.0, 0.0, 1.0];

fn kit<T: Shown>(desk: &PlanDesk<T>) -> Kit {
    let kit = Kit::neutral(false);
    let mut tokens = kit.ext::<PlanningTokens>().into_owned();
    [tokens.pending.r, tokens.pending.g, tokens.pending.b] = PENDING;
    tokens.pending.a = 1.0;
    let first = if desk.sunday_first {
        Weekday::Sunday
    } else {
        Weekday::Monday
    };
    let kit = kit.with_ext(tokens);
    let kit = kit.with_ext(Locale::default().first_day_of_week(first));
    let kit = match desk.density {
        Some(density) => kit
            .ext::<Design>()
            .into_owned()
            .with_density(density)
            .apply(kit),
        None => kit,
    };
    if desk.german {
        let kit = kit
            .with_ext(Messages::german())
            .with_ext(PlanWorkMessages::german());
        return kit.with_ext(PlanEditMessages::german());
    }
    if desk.plain {
        return kit;
    }
    let work =
        marked!(PlanWorkMessages::default(), above already below given joined left no_work takes);
    let edit = marked!(PlanEditMessages::default(), no_place placed_in placed_top placed_before);
    kit.with_ext(messages()).with_ext(work).with_ext(edit)
}

fn view<T: Shown>(desk: &PlanDesk<T>, _: &mut Cx<PlanDesk<T>>) -> El {
    let kit = kit(desk);
    let mut layer = Vec::new();
    let body = T::el(desk, &kit, &mut layer);
    root(body, layer)
}

const WIDE: (f32, f32) = (1500.0, 900.0);

pub fn open<T: Shown>(desk: PlanDesk<T>) -> Window<T> {
    open_at(desk, WIDE)
}

pub fn open_at<T: Shown>(desk: PlanDesk<T>, size: (f32, f32)) -> Window<T> {
    let mut rt = Runtime::new(desk, view::<T>, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// A phone: 390 points wide, for fingers.
pub fn open_phone<T: Shown>(mut desk: PlanDesk<T>) -> Window<T> {
    desk.plain = true;
    let mut rt = Runtime::new(desk, view::<T>, (390.0, 800.0), Env::new(false, 1.0));
    rt.set_touch_controls(true);
    settle(&mut rt);
    rt
}

/// Forgets what was reported and said.
pub fn forget<T: Shown>(rt: &mut Window<T>) {
    rt.state.events.clear();
    rt.state.work.clear();
    rt.take_announcements();
}

fn is_button(part: &ElementInfo) -> bool {
    let controls = [
        "button", "radio", "tab", "switch", "checkbox", "toggle", "combo",
    ];
    controls.iter().any(|c| part.role.contains(c))
}

/// Goes by Tab to the content of the view, which is the one stop that is no button (`PLV-053`).
pub fn enter<T: Shown>(rt: &mut Window<T>) {
    let here = |rt: &Window<T>| rt.elements().into_iter().find(|e| e.focused);
    if here(rt).is_some_and(|e| !is_button(&e)) {
        return;
    }
    for _ in 0..40 {
        press(rt, Key::Tab);
        if here(rt).is_some_and(|e| !is_button(&e)) {
            forget(rt);
            return;
        }
    }
    panic!("no stop but buttons, the last is {}", focused(rt));
}

/// Makes a task current as a host does, and goes to the content.
pub fn stand<T: Shown>(rt: &mut Window<T>, task: &str) {
    assert!(rt.state.state.go_to(&id(task)), "{task} is in the plan");
    settle(rt);
    enter(rt);
    assert_eq!(rt.state.state.current(), Some(&id(task)));
    forget(rt);
}

fn with_key<T: Shown>(rt: &Window<T>, key: &str) -> Option<ElementInfo> {
    let all = rt.elements().into_iter();
    all.filter(|e| !e.exiting)
        .find(|e| e.key.as_deref() == Some(key))
}

/// The part of the action with this name, `plan/edit/<name>` or in the menu of what has no room.
pub fn tool<T: Shown>(rt: &mut Window<T>, name: &str) -> Option<ElementInfo> {
    let key = format!("plan/edit/{name}");
    if let Some(found) = with_key(rt, &key).filter(is_seen) {
        return Some(found);
    }
    with_key(rt, "plan/edit/tools/more").filter(is_seen)?;
    let folded = format!("plan/edit/tools/menu/{name}");
    if with_key(rt, &folded).is_none() {
        click(rt, "plan/edit/tools/more");
    }
    with_key(rt, &folded).filter(is_seen)
}

/// Presses the button of an action.
pub fn use_tool<T: Shown>(rt: &mut Window<T>, name: &str) {
    let found = tool(rt, name);
    let found = found.unwrap_or_else(|| panic!("no button {name} in {:#?}", texts(rt)));
    press_at(rt, middle(found.visible));
}

pub fn has_tool<T: Shown>(rt: &mut Window<T>, name: &str) -> bool {
    tool(rt, name).is_some_and(|e| !e.disabled)
}

/// Every action of `PLV-063`, `PLV-069` and `PLV-075`.
pub const TOOLS: [&str; 7] = ["move", "start", "end", "amount", "join", "leave", "apply"];

/// Every text and name within the element with this key.
fn words_in<T: Shown>(rt: &Window<T>, key: &str) -> Option<String> {
    let whole = with_key(rt, key).filter(is_seen)?;
    let [x, y, w, h] = whole.rect;
    let inside = |e: &ElementInfo| {
        let (left, top) = middle(e.rect);
        left >= x && left <= x + w && top >= y && top <= y + h
    };
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| is_seen(e) && inside(e));
    let words = all.flat_map(|e| [e.text, e.accessible_name]).flatten();
    Some(words.collect::<Vec<_>>().join("\n"))
}

/// The message why something is not possible or was refused.
pub fn notice<T: Shown>(rt: &Window<T>) -> Option<String> {
    words_in(rt, "plan/notice")
}

/// What the view shows while something is held or moved by keys.
pub fn is_previewed<T: Shown>(rt: &Window<T>) -> bool {
    ["plan/preview", "plan/ghost", "plan/goes"]
        .iter()
        .any(|key| with_key(rt, key).is_some())
}

/// What the view says about the change, in the preview and to a screen reader since the last
/// question.
pub fn told<T: Shown>(rt: &mut Window<T>) -> String {
    let shown = words_in(rt, "plan/preview").unwrap_or_default();
    shown + "\n" + &crate::bench::said(rt)
}

/// The boxes of the new place.
pub fn boxes<T: Shown>(rt: &Window<T>) -> Vec<[f32; 4]> {
    let all = rt.elements().into_iter().filter(is_seen);
    let boxed = |e: &ElementInfo| {
        let key = e.key.as_deref().unwrap_or("");
        ["plan/preview", "plan/ghost", "plan/goes"]
            .iter()
            .any(|k| key.starts_with(k))
    };
    all.filter(boxed).map(|e| e.rect).collect()
}

/// Every proposal to change the plan, from any view that reports it as an event.
pub fn plan_proposals<E: HasProposal>(events: &[E]) -> Vec<PlanProposal> {
    events
        .iter()
        .filter_map(HasProposal::proposal)
        .cloned()
        .collect()
}

pub trait HasProposal {
    fn proposal(&self) -> Option<&PlanProposal>;
}

impl HasProposal for RoadmapEvent {
    fn proposal(&self) -> Option<&PlanProposal> {
        match self {
            RoadmapEvent::Proposed(one) => Some(one),
            _ => None,
        }
    }
}

impl HasProposal for CalendarEvent {
    fn proposal(&self) -> Option<&PlanProposal> {
        match self {
            CalendarEvent::Proposed(one) => Some(one),
            _ => None,
        }
    }
}

/// The task and its days after the change, if it changes days.
pub fn new_days(change: &PlanChange) -> Option<(String, String, String)> {
    use rune_kit_extended::model::plan::Timing;
    match change {
        PlanChange::Time {
            task,
            after: Timing::Days { start, end },
            ..
        } => Some((task.as_str().to_owned(), start.to_string(), end.to_string())),
        _ => None,
    }
}

pub fn new_work_days(change: &WorkChange) -> Option<(String, String, String)> {
    match change {
        WorkChange::Plan(change) => new_days(change),
        _ => None,
    }
}

/// The same for what a test expects.
pub fn to_days(task: &str, start: &str, end: &str) -> Option<(String, String, String)> {
    Some((task.to_owned(), start.to_owned(), end.to_owned()))
}

/// The numbers in a text, without those of its dates and marks.
pub fn numbers(words: &str) -> Vec<String> {
    let mut plain = String::new();
    let mut hidden = None;
    for sign in words.chars() {
        match (hidden, sign) {
            (None, '<') => hidden = Some('>'),
            (None, '~') => hidden = Some('~'),
            (None, other) => plain.push(other),
            (Some(end), other) if end == other => hidden = None,
            _ => {}
        }
    }
    let all = plain.split(|c: char| !c.is_ascii_digit());
    all.filter(|n| !n.is_empty()).map(str::to_owned).collect()
}

pub fn has_numbers(words: &str, expected: &[&str]) -> bool {
    let found = numbers(words);
    expected.iter().all(|n| found.iter().any(|f| f == n))
}

/// The smallest part whose name has all these words and that is seen.
pub fn seen_part<T: Shown>(rt: &Window<T>, words: &[&str]) -> ElementInfo {
    let area = |e: &ElementInfo| e.rect[2] * e.rect[3];
    let all = named(rt, words).into_iter().filter(is_seen);
    let found = all.min_by(|a, b| area(a).total_cmp(&area(b)));
    found.unwrap_or_else(|| panic!("nobody sees {words:?}, only {:#?}", texts(rt)))
}

/// The parts of this name that are seen, each once, from top to bottom and left to right.
pub fn seen_parts<T: Shown>(rt: &Window<T>, words: &[&str]) -> Vec<ElementInfo> {
    let mut all: Vec<_> = named(rt, words).into_iter().filter(is_seen).collect();
    all.sort_by(|a, b| {
        a.rect[1]
            .total_cmp(&b.rect[1])
            .then(a.rect[0].total_cmp(&b.rect[0]))
    });
    let mut kept: Vec<ElementInfo> = Vec::new();
    for one in all {
        let (x, y) = middle(one.rect);
        let holds = |k: &ElementInfo| {
            let [left, top, w, h] = k.rect;
            name(k) == name(&one) && x >= left && x <= left + w && y >= top && y <= top + h
        };
        if !kept.iter().any(holds) {
            kept.push(one);
        }
    }
    kept
}

/// The cell of a resource at this day: both are in its name, or it lies in the row of the one and
/// the column of the other.
pub fn cell<T: Shown>(rt: &Window<T>, who: &str, date: &str) -> ElementInfo {
    let date = day_text(crate::bench::day(date));
    let area = |e: &ElementInfo| e.rect[2] * e.rect[3];
    let named = named(rt, &[who, &date]).into_iter().filter(is_seen);
    if let Some(found) = named.min_by(|a, b| area(a).total_cmp(&area(b))) {
        return found;
    }
    let all: Vec<_> = rt.elements().into_iter().filter(is_seen).collect();
    let says = |e: &&ElementInfo, words: &str| {
        name(e).contains(words) || e.text.as_deref().is_some_and(|t| t.contains(words))
    };
    let first = |words: &str| {
        let found = all
            .iter()
            .filter(|e| says(e, words))
            .min_by(|a, b| a.rect[1].total_cmp(&b.rect[1]));
        found.unwrap_or_else(|| panic!("no {words} in {:#?}", texts(rt)))
    };
    let (x, y) = (middle(first(&date).rect).0, middle(first(who).rect).1);
    let at = |e: &&ElementInfo| {
        let [left, top, w, h] = e.rect;
        e.role != "text"
            && !name(e).is_empty()
            && x >= left
            && x <= left + w
            && y >= top
            && y <= top + h
    };
    let found = all
        .iter()
        .filter(at)
        .min_by(|a, b| area(a).total_cmp(&area(b)));
    found
        .unwrap_or_else(|| panic!("no cell of {who} at {date}"))
        .clone()
}

/// The parts that lie within another one.
pub fn within<T: Shown>(rt: &Window<T>, whole: &ElementInfo) -> Vec<ElementInfo> {
    let [x, y, w, h] = whole.rect;
    let inside = |e: &ElementInfo| {
        let (left, top) = middle(e.rect);
        left >= x && left <= x + w && top >= y && top <= y + h && e.rect[2] <= w + 1.0 && !e.exiting
    };
    rt.elements().into_iter().filter(inside).collect()
}

/// Signs that are no letter, number or usual mark of a sentence.
pub fn signs<T: Shown>(rt: &Window<T>, whole: &ElementInfo) -> usize {
    let parts = within(rt, whole);
    let words: String = parts.iter().filter_map(|e| e.text.clone()).collect();
    let usual =
        |c: char| c.is_alphanumeric() || c.is_whitespace() || ".,:;/<>~_-#%()[]".contains(c);
    words.chars().filter(|c| !usual(*c)).count() + parts.iter().filter(|e| e.text.is_none()).count()
}

/// Goes by Tab and Down to the entry of a list with this title.
pub fn reach<T: Shown>(rt: &mut Window<T>, title: &str) {
    let here = |rt: &Window<T>| {
        let found = rt.elements().into_iter().find(|e| e.focused);
        found
            .map(|e| (e.path.clone(), name(&e).to_owned()))
            .unwrap_or_default()
    };
    let mut stops = Vec::new();
    for _ in 0..40 {
        let now = here(rt);
        if now.1.contains(title) && !now.1.contains('%') {
            return;
        }
        let listed = now.1.contains('#') && !now.1.contains('%');
        if listed {
            press(rt, Key::Down);
        }
        if !listed || here(rt) == now {
            press(rt, Key::Tab);
        }
        stops.push(now.1);
    }
    panic!("the keys do not reach {title}, only {stops:#?}");
}

/// Everything that is seen of this place, with its colors.
pub fn look<T: Shown>(rt: &Window<T>, [x, y, w, h]: [f32; 4]) -> Vec<String> {
    let inside = |e: &ElementInfo| {
        let (left, top) = middle(e.rect);
        left >= x && left <= x + w && top >= y && top <= y + h && e.rect[2] <= w + 8.0
    };
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| is_seen(e) && inside(e));
    let one = |e: ElementInfo| {
        let paint = (
            e.effective_fill,
            e.border_color,
            e.text_color,
            e.opacity,
            e.layer_opacity,
        );
        format!(
            "{} {:?} {:?} {paint:?} {:?}",
            e.role, e.text, e.accessible_name, e.item_selected
        )
    };
    all.map(one).collect()
}

/// The pixels of the window, two for a point.
pub struct Picture {
    width: usize,
    pixels: Vec<u8>,
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn at(points: f32) -> usize {
    (points.max(0.0) * 2.0) as usize
}

pub fn picture<T: Shown>(rt: &mut Window<T>) -> Picture {
    let (width, height) = (at(WIDE.0), at(WIDE.1));
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let size = (
        u32::try_from(width).unwrap(),
        u32::try_from(height).unwrap(),
    );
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
    let mut pixels = vec![0_u8; width * height * 4];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    Picture { width, pixels }
}

impl Picture {
    /// The pixel has the color of what waits; red and blue may be in either order.
    fn waits(&self, x: usize, y: usize) -> bool {
        let start = (y * self.width + x) * 4;
        let pixel = self.pixels.get(start..start + 3);
        x < self.width && pixel.is_some_and(|p| p[0] > 170 && p[1] < 110 && p[2] > 170)
    }

    /// The upper line of this box changes its color again and again, as a dashed line does.
    pub fn is_dashed_box(&self, [x, y, w, _]: [f32; 4]) -> bool {
        let pixel = |column: usize, row: usize| {
            let start = (row * self.width + column) * 4;
            self.pixels.get(start..start + 3)
        };
        let other = |a: Option<&[u8]>, b: Option<&[u8]>| match (a, b) {
            (Some(a), Some(b)) => a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 20),
            _ => false,
        };
        let changes = |row: usize| {
            let columns = at(x + 4.0)..at(x + w - 4.0);
            columns
                .filter(|c| other(pixel(*c, row), pixel(*c + 2, row)))
                .count()
        };
        // Four dashes have eight ends, each seen in two columns.
        (at(y - 1.0)..=at(y + 2.0)).any(|row| changes(row) >= 8)
    }

    /// The most strokes of at least two points of this color in one line of pixels around a place.
    pub fn strokes(&self, [x, y, w, h]: [f32; 4]) -> usize {
        let (left, right) = (at(x - 3.0), at(x + w + 3.0));
        let count = |row: usize| {
            let (mut count, mut length) = (0, 0);
            for column in left..=right {
                if self.waits(column, row) {
                    length += 1;
                    count += usize::from(length == 4);
                } else {
                    length = 0;
                }
            }
            count
        };
        (at(y - 3.0)..=at(y + h + 3.0))
            .map(count)
            .max()
            .unwrap_or(0)
    }
}

/// A dashed line of the color `pending` is around this place.
pub fn assert_dashed(picture: &Picture, place: [f32; 4], what: &str) {
    let strokes = picture.strokes(place);
    assert!(
        strokes >= 3,
        "{what} has {strokes} strokes, a dashed line has more"
    );
}

/// What the view says about an action that is not possible, in its message or aloud.
pub fn reason<T: Shown>(rt: &mut Window<T>) -> String {
    notice(rt).unwrap_or_default() + "\n" + &crate::bench::said(rt)
}

/// The calendar of the office for every state that takes one.
pub fn calendar() -> WorkCalendar {
    office()
}
