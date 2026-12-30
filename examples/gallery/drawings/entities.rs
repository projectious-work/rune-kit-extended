//! The page `entities`: the data of a shop in two notations, and its work as chains of steps
//! (`relations-and-chains@v1`).

use std::cmp::Ordering;

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::drawing::{
    Attribute, Cardinality, Chain, ChainBranch, ChainStep, Course, Entity, EntityDiagram,
    EntityNotation, Relation, StepShape, StepState,
};
use rune_kit_extended::model::graph::Direction;
use rune_kit_extended::view::graph::DrawingState;

use super::{Action, Sample, Shelf};

/// The position of the stages of a sale and of the circle among the samples.
const SALE: usize = 3;
const CIRCLE: usize = 4;

const STAGES: [(&str, &str); 5] = [
    ("request", "Request"),
    ("offer", "Offer"),
    ("contract", "Contract"),
    ("delivery", "Delivery"),
    ("invoice", "Invoice"),
];

struct Shop {
    samples: [Sample; 6],
    /// Where each one leads.
    ways: [Direction; 6],
    /// The stage that is worked on.
    now: usize,
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let right = Direction::Right;
    let now = 2;
    let state = |key: &str| format!("entities-{key}");
    let samples = [
        Sample::new(
            "Tables",
            DrawingState::new(state("tables"), tables(right).ok()?),
        ),
        Sample::new("Chen", DrawingState::new(state("chen"), shop(right).ok()?)),
        Sample::new(
            "Process",
            DrawingState::new(state("process"), process(right).ok()?),
        ),
        Sample::new(
            "Stages",
            DrawingState::new(state("stages"), stages(right, now).ok()?),
        ),
        Sample::new("Circle", DrawingState::new(state("circle"), cycle().ok()?)),
        Sample::new(
            "Arrows",
            DrawingState::new(state("arrows"), report(right).ok()?),
        ),
    ];
    Some(Box::new(Shop {
        samples,
        ways: [right; 6],
        now,
    }))
}

impl Shop {
    /// Draws a sample anew.
    fn draw(&mut self, shown: usize) -> Result<(), ModelError> {
        let way = self.ways[shown];
        let state = &mut self.samples[shown].state;
        match shown {
            0 => state.set_picture(tables(way)?),
            1 => state.set_picture(shop(way)?),
            2 => state.set_picture(process(way)?),
            SALE => state.set_picture(stages(way, self.now)?),
            CIRCLE => state.set_picture(cycle()?),
            _ => state.set_picture(report(way)?),
        }
        Ok(())
    }
}

impl Shelf for Shop {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    fn actions(&self, shown: usize) -> Vec<Action> {
        let action = |id: &str, label: &str, enabled| Action {
            id: id.into(),
            label: label.into(),
            enabled,
        };
        let mut actions = Vec::new();
        if shown == SALE {
            actions.push(action("next", "Finish stage", self.now < STAGES.len()));
            actions.push(action("again", "Start again", self.now > 0));
        }
        // A circle has no direction.
        match self.ways[shown] {
            _ if shown == CIRCLE => {}
            Direction::Right => actions.push(action("turn", "Show downwards", true)),
            Direction::Down => actions.push(action("turn", "Show to the right", true)),
        }
        actions
    }

    fn act(&mut self, shown: usize, id: &str) -> Option<String> {
        let said = match id {
            "next" => {
                let done = STAGES.get(self.now)?.1;
                self.now += 1;
                format!("{done} is done.")
            }
            "again" => {
                self.now = 0;
                "The sale begins.".into()
            }
            _ => {
                let (way, said) = match self.ways[shown] {
                    Direction::Right => (Direction::Down, "Drawn downwards"),
                    Direction::Down => (Direction::Right, "Drawn to the right"),
                };
                self.ways[shown] = way;
                said.into()
            }
        };
        self.draw(shown).ok()?;
        Some(said)
    }
}

fn tables(way: Direction) -> Result<EntityDiagram, ModelError> {
    use Cardinality::{One, OneOrMore, ZeroOrMore, ZeroOrOne};
    let column = |name: &str, kind: &str| Attribute::new(name).of(kind);
    let entities = vec![
        Entity::new("customer", "customer")
            .with(column("id", "uuid").key())
            .with(column("name", "text"))
            .with(column("email", "text"))
            .with(column("created", "date")),
        Entity::new("address", "address")
            .with(column("id", "uuid").key())
            .with(column("customer", "uuid").foreign())
            .with(column("city", "text")),
        Entity::new("order", "order")
            .with(column("id", "uuid").key())
            .with(column("customer", "uuid").foreign())
            .with(column("address", "uuid").foreign())
            .with(column("placed", "timestamp")),
        Entity::new("line", "order_line")
            .weak()
            .with(column("order", "uuid").key().foreign())
            .with(column("position", "int").key())
            .with(column("product", "uuid").foreign())
            .with(column("quantity", "int")),
        Entity::new("product", "product")
            .with(column("id", "uuid").key())
            .with(column("name", "text"))
            .with(column("price", "decimal")),
        Entity::new("category", "category")
            .with(column("id", "uuid").key())
            .with(column("parent", "uuid").foreign()),
        Entity::new("invoice", "invoice")
            .with(column("number", "int").key())
            .with(column("order", "uuid").foreign()),
    ];
    let relation = |id: &str, name: &str, from: (&str, Cardinality), to: (&str, Cardinality)| {
        Relation::new(id, name).end(from.0, from.1).end(to.0, to.1)
    };
    let relations = vec![
        relation("places", "places", ("customer", One), ("order", ZeroOrMore)),
        relation(
            "lives",
            "lives at",
            ("customer", One),
            ("address", OneOrMore),
        ),
        relation(
            "sent",
            "delivered to",
            ("address", One),
            ("order", ZeroOrMore),
        ),
        relation("contains", "contains", ("order", One), ("line", OneOrMore)).identifying(),
        relation(
            "billed",
            "billed by",
            ("order", One),
            ("invoice", ZeroOrOne),
        ),
        relation(
            "ordered",
            "ordered in",
            ("line", ZeroOrMore),
            ("product", One),
        ),
        relation(
            "belongs",
            "belongs to",
            ("product", ZeroOrMore),
            ("category", One),
        ),
        relation(
            "above",
            "above",
            ("category", ZeroOrOne),
            ("category", ZeroOrMore),
        ),
    ];
    Ok(EntityDiagram::new(entities, relations)?.direction(way))
}

fn shop(way: Direction) -> Result<EntityDiagram, ModelError> {
    use Cardinality::{One, OneOrMore, ZeroOrMore, ZeroOrOne};
    let entities = vec![
        Entity::new("customer", "Customer")
            .with(Attribute::new("number").key())
            .with(Attribute::new("name"))
            .with(Attribute::new("phone").many())
            .with(Attribute::new("age").derived()),
        Entity::new("employee", "Employee").with(Attribute::new("name")),
        Entity::new("order", "Order")
            .with(Attribute::new("number").key())
            .with(Attribute::new("date")),
        Entity::new("product", "Product")
            .with(Attribute::new("code").key())
            .with(Attribute::new("price"))
            .with(Attribute::new("name")),
        Entity::new("parcel", "Parcel")
            .weak()
            .with(Attribute::new("day").key()),
    ];
    let relations = vec![
        Relation::new("places", "places")
            .end("customer", One)
            .end("order", ZeroOrMore),
        Relation::new("leads", "leads")
            .end("employee", ZeroOrOne)
            .role("manager")
            .end("employee", ZeroOrMore)
            .role("team"),
        Relation::new("handles", "handles")
            .end("employee", One)
            .end("order", ZeroOrMore),
        Relation::new("contains", "contains")
            .end("order", ZeroOrMore)
            .end("product", OneOrMore)
            .with(Attribute::new("quantity")),
        Relation::new("sent", "is sent as")
            .end("order", One)
            .end("parcel", OneOrMore)
            .identifying(),
    ];
    let diagram = EntityDiagram::new(entities, relations)?;
    Ok(diagram.notation(EntityNotation::Chen).direction(way))
}

fn process(way: Direction) -> Result<Chain, ModelError> {
    let steps = vec![
        ChainStep::new("start", "Order received").shape(StepShape::Round),
        ChainStep::new("stock", "In stock?").shape(StepShape::Diamond),
        ChainStep::new("pack", "Pack goods")
            .detail("Warehouse")
            .via("yes"),
        ChainStep::new("note", "Delivery note").shape(StepShape::Document),
        ChainStep::new("ship", "Ship").detail("Carrier"),
        ChainStep::new("end", "Order closed").shape(StepShape::Round),
    ];
    let supplier = vec![
        ChainStep::new("buy", "Order from supplier")
            .detail("Purchasing")
            .via("no"),
        ChainStep::new("arrive", "Goods arrive").shape(StepShape::Hexagon),
    ];
    let mail = vec![
        ChainStep::new("mail", "Confirm by mail").series(1),
        ChainStep::new("told", "Customer knows")
            .shape(StepShape::Hexagon)
            .series(1),
    ];
    let records = vec![
        ChainStep::new("records", "Stock records")
            .shape(StepShape::Cylinder)
            .series(2),
    ];
    let branches = vec![
        ChainBranch::new("stock", supplier).into("pack"),
        ChainBranch::new("start", mail).other_side(),
        ChainBranch::new("pack", records),
    ];
    Chain::new(Course::Line(way), steps, branches)
}

/// The stages of a sale. Those before `now` are done, and all are once `now` is past the last one.
fn stages(way: Direction, now: usize) -> Result<Chain, ModelError> {
    let steps = STAGES.iter().enumerate().map(|(at, (id, name))| {
        let state = match at.cmp(&now) {
            Ordering::Less => StepState::Done,
            Ordering::Equal => StepState::Current,
            Ordering::Greater => StepState::Ahead,
        };
        let step = ChainStep::new(*id, *name).shape(StepShape::Signal);
        step.state(state)
    });
    Chain::new(Course::Line(way), steps.collect(), Vec::new())
}

fn cycle() -> Result<Chain, ModelError> {
    let steps = [
        ("plan", "Plan", "What shall change"),
        ("do", "Do", "Try it on a small scale"),
        ("check", "Check", "Compare the numbers"),
        ("act", "Act", "Keep it or drop it"),
    ];
    let steps = steps.map(|(id, name, detail)| ChainStep::new(id, name).detail(detail));
    Chain::new(Course::Circle, steps.into(), Vec::new())
}

/// Numbers on their way to a report.
fn report(way: Direction) -> Result<Chain, ModelError> {
    let step = |id: &str, name: &str, shape| ChainStep::new(id, name).shape(shape);
    let steps = vec![
        step("raw", "Raw data", StepShape::Cylinder),
        step("clean", "clean", StepShape::Arrow).series(1),
        step("table", "Table", StepShape::Box),
        step("draw", "draw", StepShape::Arrow).series(1),
        step("report", "Report", StepShape::Document),
    ];
    Chain::new(Course::Line(way), steps, Vec::new())
}
